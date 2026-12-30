use lboe::agent;

fn main() -> std::io::Result<()> {
    env_logger::init();

    let mut model: Option<String> = None;
    let mut addr = "127.0.0.1:9000".to_string();
    let mut api_key: Option<String> = None;

    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--model" => {
                i += 1;
                model = args.get(i).cloned();
            }
            "--serve" => {
                if let Some(a) = args.get(i + 1) {
                    if !a.starts_with("--") {
                        addr = a.clone();
                        i += 1;
                    }
                }
            }
            "--api-key" => {
                i += 1;
                api_key = args.get(i).cloned();
            }
            other => eprintln!("ignoring unknown argument '{}'", other),
        }
        i += 1;
    }

    let model = match model {
        Some(m) => m,
        None => {
            eprintln!("usage: enki-serve --model <hub-repo> [--serve ADDR] [--api-key KEY]");
            std::process::exit(2);
        }
    };

    let mut engine = agent::load_engine(&model)?;
    println!("Loaded {} ({})", model, engine.arch);
    agent::serve_engine(&addr, &mut engine, &model, api_key.as_deref());
    Ok(())
}
