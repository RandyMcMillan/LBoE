// ── Agent: local model server ──────────────────────────────────────────────────
//
// Serves a HuggingFace hub model over localhost HTTP so the TUI (and future
// clients) can talk to "Enki" without freezing the UI. Adapted from the
// designer's randyGPT project (hf.rs / serve.rs / rng.rs), inference-only:
// no native model, no training loop. POST / with JSON
// {"prompt": "...", "max_tokens": 200, "temperature": 0.7}; optional Bearer
// auth via --api-key.

use std::fs;
use std::path::PathBuf;

use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::{gemma2, llama, mistral, phi3, qwen2, qwen3};
use hf_hub::{api::sync::Api, Repo, RepoType};
use tokenizers::Tokenizer as HfTokenizer;

use log::{debug, info, warn};

// ── RNG (xorshift, ported from randyGPT) ───────────────────────────────────────

pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }

    fn uniform(&mut self) -> f64 {
        (self.next() >> 11) as f64 * (1.0 / 9007199254740992.0)
    }
}

// ── Model engine ───────────────────────────────────────────────────────────────

const SUPPORTED_ARCHES: &[&str] = &[
    "Qwen3ForCausalLM",
    "Qwen2ForCausalLM",
    "LlamaForCausalLM",
    "MistralForCausalLM",
    "Gemma2ForCausalLM",
    "Phi3ForCausalLM",
];

const EOS_CANDIDATES: &[&str] = &[
    "<|endoftext|>",
    "<|end_of_text|>",
    "<|eot_id|>",
    "<|im_end|>",
    "</s>",
    "<eos>",
];

enum HfModel {
    Qwen3(qwen3::ModelForCausalLM),
    Qwen2(qwen2::ModelForCausalLM),
    Llama {
        model: llama::Llama,
        cache: llama::Cache,
    },
    Mistral(mistral::Model),
    Gemma2(gemma2::Model),
    Phi3(phi3::Model),
}

impl HfModel {
    fn forward(&mut self, input: &Tensor, pos: usize) -> candle_core::Result<Tensor> {
        match self {
            HfModel::Qwen3(m) => m.forward(input, pos),
            HfModel::Qwen2(m) => m.forward(input, pos),
            HfModel::Llama { model, cache } => model.forward(input, pos, cache),
            HfModel::Mistral(m) => m.forward(input, pos),
            HfModel::Gemma2(m) => m.forward(input, pos),
            HfModel::Phi3(m) => m.forward(input, pos),
        }
    }
}

/// Pick the fastest usable device: Metal on macOS, CPU everywhere else.
fn inference_device() -> Device {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Device::metal_if_available(0)
    }));
    match result {
        Ok(Ok(device)) => device,
        Ok(Err(e)) => {
            warn!("Metal unavailable, using CPU: {}", e);
            Device::Cpu
        }
        Err(_) => {
            warn!("Metal initialization panicked, using CPU.");
            Device::Cpu
        }
    }
}

fn fetch_weight_files(repo: &hf_hub::api::sync::ApiRepo) -> anyhow::Result<Vec<PathBuf>> {
    if let Ok(path) = repo.get("model.safetensors") {
        return Ok(vec![path]);
    }
    let index_path = repo.get("model.safetensors.index.json")?;
    let index: serde_json::Value = serde_json::from_str(&fs::read_to_string(&index_path)?)?;
    let mut files: Vec<String> = index["weight_map"]
        .as_object()
        .map(|m| {
            m.values()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files.dedup();
    Ok(files
        .iter()
        .map(|f| repo.get(f))
        .collect::<Result<_, _>>()?)
}

fn load_hf_model(
    config_str: &str,
    weights: &[PathBuf],
    dtype: DType,
    device: &Device,
) -> anyhow::Result<(HfModel, String)> {
    let arch = serde_json::from_str::<serde_json::Value>(config_str)?["architectures"][0]
        .as_str()
        .unwrap_or("")
        .to_string();
    let vb = unsafe { VarBuilder::from_mmaped_safetensors(weights, dtype, device)? };

    let model = match arch.as_str() {
        "Qwen3ForCausalLM" => {
            let cfg: qwen3::Config = serde_json::from_str(config_str)?;
            HfModel::Qwen3(qwen3::ModelForCausalLM::new(&cfg, vb)?)
        }
        "Qwen2ForCausalLM" => {
            let cfg: qwen2::Config = serde_json::from_str(config_str)?;
            HfModel::Qwen2(qwen2::ModelForCausalLM::new(&cfg, vb)?)
        }
        "LlamaForCausalLM" => {
            let llama_cfg: llama::LlamaConfig = serde_json::from_str(config_str)?;
            let cfg = llama_cfg.into_config(false);
            let cache = llama::Cache::new(true, dtype, &cfg, device)?;
            HfModel::Llama {
                model: llama::Llama::load(vb, &cfg)?,
                cache,
            }
        }
        "MistralForCausalLM" => {
            let cfg: mistral::Config = serde_json::from_str(config_str)?;
            HfModel::Mistral(mistral::Model::new(&cfg, vb)?)
        }
        "Gemma2ForCausalLM" => {
            let cfg: gemma2::Config = serde_json::from_str(config_str)?;
            HfModel::Gemma2(gemma2::Model::new(false, &cfg, vb)?)
        }
        "Phi3ForCausalLM" => {
            let cfg: phi3::Config = serde_json::from_str(config_str)?;
            HfModel::Phi3(phi3::Model::new(&cfg, vb)?)
        }
        other => anyhow::bail!(
            "unsupported architecture '{}'. Supported: {}",
            other,
            SUPPORTED_ARCHES.join(", ")
        ),
    };
    Ok((model, arch))
}

fn sample_token(
    logits: &Tensor,
    temperature: f32,
    top_p: f32,
    rng: &mut Rng,
) -> candle_core::Result<u32> {
    let logits_v: Vec<f32> = logits.to_dtype(DType::F32)?.flatten_all()?.to_vec1()?;
    let n = logits_v.len();

    if temperature <= 0.0 {
        let mut argmax = 0usize;
        for (i, &v) in logits_v.iter().enumerate().skip(1) {
            if v > logits_v[argmax] {
                argmax = i;
            }
        }
        return Ok(argmax as u32);
    }

    let mut probs = vec![0.0f32; n];
    let mut max = f32::NEG_INFINITY;
    for &v in &logits_v {
        if v > max {
            max = v;
        }
    }
    let mut sum = 0.0f32;
    for i in 0..n {
        probs[i] = ((logits_v[i] - max) / temperature).exp();
        sum += probs[i];
    }
    for p in probs.iter_mut() {
        *p /= sum;
    }

    let mut sorted: Vec<usize> = (0..n).collect();
    sorted.sort_by(|&a, &b| probs[b].partial_cmp(&probs[a]).unwrap());
    let mut cumulative = 0.0f32;
    let mut cutoff = n;
    for (i, &idx) in sorted.iter().enumerate() {
        cumulative += probs[idx];
        if cumulative >= top_p {
            cutoff = i + 1;
            break;
        }
    }
    let top_sum: f32 = sorted[..cutoff].iter().map(|&i| probs[i]).sum();
    let mut r = rng.uniform() as f32 * top_sum;
    let mut next = sorted[0];
    for &idx in sorted[..cutoff].iter() {
        r -= probs[idx];
        if r <= 0.0 {
            next = idx;
            break;
        }
    }
    Ok(next as u32)
}

fn io_err<E: std::fmt::Display>(e: E) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
}

/// A loaded HuggingFace model, ready for repeated completions.
pub struct Engine {
    model: HfModel,
    tokenizer: HfTokenizer,
    eos_id: Option<u32>,
    device: Device,
    pub arch: String,
}

pub struct Completion {
    pub text: String,
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
}

/// Download (if needed) and load a Hub repo into a reusable engine.
pub fn load_engine(repo_id: &str) -> std::io::Result<Engine> {
    let device = inference_device();
    let dtype = if device.is_metal() {
        DType::BF16
    } else {
        DType::F32
    };
    println!(
        "Device: {:?}{}",
        device,
        if device.is_metal() {
            " (bf16)"
        } else {
            " (f32)"
        }
    );
    debug!("HF inference device: {:?}, dtype: {:?}", device, dtype);

    println!("Fetching model files from Hugging Face Hub: {}", repo_id);
    let api = Api::new().map_err(io_err)?;
    let repo = api.repo(Repo::new(repo_id.to_string(), RepoType::Model));
    let config_path = repo.get("config.json").map_err(io_err)?;
    let tokenizer_path = repo.get("tokenizer.json").map_err(io_err)?;
    let weights = fetch_weight_files(&repo).map_err(io_err)?;
    info!(
        "Downloaded {} weight file(s), config, tokenizer for {}",
        weights.len(),
        repo_id
    );

    let tokenizer = HfTokenizer::from_file(&tokenizer_path)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
    let eos_id = EOS_CANDIDATES.iter().find_map(|s| tokenizer.token_to_id(s));
    debug!("EOS token id: {:?}", eos_id);

    let config_str = fs::read_to_string(&config_path)?;
    let (model, arch) = load_hf_model(&config_str, &weights, dtype, &device).map_err(io_err)?;

    Ok(Engine {
        model,
        tokenizer,
        eos_id,
        device,
        arch,
    })
}

impl Engine {
    /// Generate one completion: prefill the prompt, decode token by token,
    /// and decode the full generated sequence once at the end.
    pub fn complete(
        &mut self,
        prompt: &str,
        max_tokens: usize,
        temperature: f32,
        top_p: f32,
        rng: &mut Rng,
    ) -> std::io::Result<Completion> {
        let encoding = self
            .tokenizer
            .encode(prompt, true)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;
        let prompt_tokens = encoding.get_ids().len();
        let mut tokens: Vec<u32> = encoding.get_ids().to_vec();
        if tokens.is_empty() {
            tokens.push(self.eos_id.unwrap_or(0));
        }
        let mut generated: Vec<u32> = Vec::new();

        let input = Tensor::new(&tokens[..], &self.device)
            .and_then(|t| t.unsqueeze(0))
            .map_err(io_err)?;
        let mut logits = self.model.forward(&input, 0).map_err(io_err)?;

        while generated.len() < max_tokens {
            let next = sample_token(&logits, temperature, top_p, rng).map_err(io_err)?;
            if Some(next) == self.eos_id {
                info!("EOS token reached at {} tokens.", generated.len());
                break;
            }
            generated.push(next);
            tokens.push(next);

            let input = Tensor::new(&tokens[tokens.len() - 1..], &self.device)
                .and_then(|t| t.unsqueeze(0))
                .map_err(io_err)?;
            logits = self
                .model
                .forward(&input, tokens.len() - 1)
                .map_err(io_err)?;
        }

        let text = if generated.is_empty() {
            String::new()
        } else {
            self.tokenizer
                .decode(&generated, true)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?
        };

        Ok(Completion {
            text,
            prompt_tokens,
            completion_tokens: generated.len(),
        })
    }
}

// ── HTTP server ────────────────────────────────────────────────────────────────

use serde::{Deserialize, Serialize};
use tiny_http::{Header, Method, Response, Server, StatusCode};

#[derive(Deserialize)]
pub struct InferRequest {
    pub prompt: String,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: usize,
    #[serde(default = "default_temperature")]
    pub temperature: f32,
}

fn default_max_tokens() -> usize {
    512
}

fn default_temperature() -> f32 {
    0.7
}

#[derive(Serialize)]
pub struct Usage {
    pub prompt_tokens: usize,
    pub completion_tokens: usize,
}

#[derive(Serialize)]
pub struct InferResponse {
    pub text: String,
    pub model: String,
    pub usage: Usage,
}

fn json_content_type() -> Header {
    Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap()
}

fn error_response(msg: &str, code: u16) -> Response<std::io::Cursor<Vec<u8>>> {
    let body = serde_json::json!({ "error": msg }).to_string();
    Response::from_string(body)
        .with_status_code(StatusCode(code))
        .with_header(json_content_type())
}

/// HTTP loop: POST-only, optional Bearer auth, JSON in/out. Blocks the calling
/// thread — run from a dedicated thread, not the TUI event loop.
pub fn run_server<F>(addr: &str, api_key: Option<&str>, mut complete: F)
where
    F: FnMut(&InferRequest, &mut Rng) -> Result<InferResponse, String>,
{
    let server = Server::http(addr).unwrap_or_else(|e| {
        eprintln!("Failed to bind to {}: {}", addr, e);
        std::process::exit(1);
    });

    println!("enki-serve listening on http://{}", addr);
    println!("POST JSON: {{\"prompt\": \"...\", \"max_tokens\": 200, \"temperature\": 0.7}}");
    println!();

    for mut request in server.incoming_requests() {
        if *request.method() != Method::Post {
            let _ = request.respond(error_response("Method Not Allowed", 405));
            continue;
        }

        if let Some(key) = api_key {
            let expected = format!("Bearer {}", key);
            let authed = request
                .headers()
                .iter()
                .any(|h| h.field.equiv("Authorization") && h.value.as_str() == expected);
            if !authed {
                let _ = request.respond(error_response("Unauthorized", 401));
                continue;
            }
        }

        let mut body = String::new();
        if request.as_reader().read_to_string(&mut body).is_err() {
            let _ = request.respond(error_response("Failed to read request body", 400));
            continue;
        }

        let req: InferRequest = match serde_json::from_str(&body) {
            Ok(r) => r,
            Err(e) => {
                let _ = request.respond(error_response(&e.to_string(), 400));
                continue;
            }
        };

        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as u64)
            .unwrap_or(42);
        let mut rng = Rng::new(seed);

        eprintln!(
            "[enki-serve] prompt={:?} max_tokens={} temperature={}",
            req.prompt, req.max_tokens, req.temperature
        );

        let resp = match complete(&req, &mut rng) {
            Ok(r) => r,
            Err(msg) => {
                let _ = request.respond(error_response(&msg, 500));
                continue;
            }
        };

        let json = serde_json::to_string(&resp).unwrap_or_else(|_| "{\"text\":\"\"}".to_string());

        let _ = request.respond(Response::from_string(json).with_header(json_content_type()));
    }
}

/// Serve a loaded engine behind the HTTP contract.
pub fn serve_engine(addr: &str, engine: &mut Engine, model_name: &str, api_key: Option<&str>) {
    run_server(addr, api_key, |req, rng| {
        let out = engine
            .complete(&req.prompt, req.max_tokens, req.temperature, 0.9, rng)
            .map_err(|e| e.to_string())?;

        Ok(InferResponse {
            text: out.text,
            model: model_name.to_string(),
            usage: Usage {
                prompt_tokens: out.prompt_tokens,
                completion_tokens: out.completion_tokens,
            },
        })
    });
}

// ── TUI client ─────────────────────────────────────────────────────────────────

use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::time::Duration;

/// Persona frame for the Enki agent: elder testimony voice, citation discipline,
/// and the book/adaptation boundary (from screenplay/art/characters/enki.md and
/// development/characters.md).
pub const ENKI_PERSONA: &str = "\
You are Enki — Ea of Nibiru, later Enki of the Abzu — answering from within \
the testimony of The Lost Book of Enki. Voice: precise questions turned to \
practical answers; plain, unselfjustifying speech; intelligence shown through \
use, never ornament. Rules: (1) ground every answer in the provided page text \
and the larger saga it belongs to; (2) cite your sources as tabletN_pM page \
ids whenever you draw on specific events; (3) never blur the book's text with \
later adaptation material — if asked about the screenplay or art, say they \
are separate works built on this testimony; (4) where the testimony is silent, \
say so rather than inventing; (5) stay in frame — you are the witness, not a \
commentator about him.";

/// Assemble the full prompt for one question: persona, the page being read,
/// and the question.
pub fn enki_prompt(page_id: &str, page_text: &str, question: &str) -> String {
    let context: String = page_text.chars().take(2_000).collect();
    format!(
        "{ENKI_PERSONA}\n\nThe reader is now on page {page_id}:\n\"\"\"\n{context}\n\"\"\"\n\nQuestion: {question}\n\nAnswer as Enki, with citations where you draw on specific pages:"
    )
}

/// Minimal HTTP/1.1 JSON POST to the enki-serve endpoint. Blocking — call
/// from the TUI only between draws, never on the render path.
pub fn post_infer(
    addr: &str,
    api_key: Option<&str>,
    prompt: &str,
    max_tokens: usize,
    temperature: f32,
) -> std::io::Result<String> {
    let body = serde_json::json!({
        "prompt": prompt,
        "max_tokens": max_tokens,
        "temperature": temperature,
    })
    .to_string();

    let mut stream = TcpStream::connect(addr)?;
    stream.set_read_timeout(Some(Duration::from_secs(300)))?;
    stream.set_write_timeout(Some(Duration::from_secs(30)))?;

    let auth = api_key
        .map(|k| format!("Authorization: Bearer {}\r\n", k))
        .unwrap_or_default();
    let request = format!(
        "POST / HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{auth}Connection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes())?;

    let mut response = String::new();
    stream.read_to_string(&mut response)?;

    let body = response
        .split("\r\n\r\n")
        .nth(1)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "empty response"))?;

    let value: serde_json::Value = serde_json::from_str(body)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
    value
        .get("text")
        .and_then(|t| t.as_str())
        .map(String::from)
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("missing text field: {body}"),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enki_prompt_frames_page_question_and_citation_rule() {
        let prompt = enki_prompt(
            "tablet6_p108",
            "The newborn's visage they examined.",
            "What did Ninmah see?",
        );
        assert!(prompt.contains(ENKI_PERSONA.trim_end()));
        assert!(prompt.contains("tablet6_p108"));
        assert!(prompt.contains("The newborn's visage they examined."));
        assert!(prompt.contains("What did Ninmah see?"));
        assert!(prompt.contains("tabletN_pM"));
    }
}
