# AGENTS.md — LBoE (Lost Book of Enki)

Guidance for AI coding agents working in this repository. Read this fully before
making changes; the project has several unusual conventions (allowlist gitignore,
compile-time-embedded content, generated CI) that are easy to trip over.

## Project overview

LBoE hosts the full text of Zecharia Sitchin's *The Lost Book of Enki* ("Memoirs
and Prophecies of an Extraterrestrial God") and builds three things from it:

1. **`lboe`** — a terminal (TUI) reader application written in Rust, built with
   ratatui + crossterm. All book content is embedded into the binary at compile
   time via `include_bytes!`; the binary has no runtime file or network
   dependencies.
2. **Audio** — shell scripts and CI that convert the per-page text files into
   spoken-word audio (`.aiff`/`.m4a`) using macOS `say`/`afconvert` or Linux
   `espeak`/`ffmpeg`.
3. **Screenplay adaptation** — a large creative-writing project under
   `screenplay/` (film prequel/main film/sequels), maintained as Markdown with
   its own README and workflow rules.

The repository root is also published as a static/Jekyll site to GitHub Pages
(`index.html` at the root is the site's landing page).

- Cargo package: `lboe`, version 0.7.0, edition 2021, MIT license.
- Repository: https://github.com/RandyMcMillan/LBoE
- Default branch: `master` (also a long-lived creative branch `screenplay`).

## Repository layout

- `src/lib.rs` — the entire TUI application: embedded content statics, the
  `Chapter`/`CHAPTERS` catalogue, `App` state, text wrapping, TOC and reading
  renderers, and the crossterm event loop (`run_app()`). Section markers are
  box-drawing comment banners (`// ── Section ────`).
- `src/bin/lboe.rs` — three-line `main()` that calls `lboe::run_app()`.
- `intro_p0.txt` … `glossary_p246.txt` (repo root, 247 files) — the book text,
  one file per page. Naming convention is load-bearing:
  `{section}_p{global_page_number}.txt`, where the page number runs globally
  and sequentially across the whole book (intro p0–p9, tablet1 p10–p26, …,
  tablet14 p234–p237, glossary p238–p246). The `converttoaiff` script globs
  these names, and `src/lib.rs` includes each file by exact path in static
  arrays (`INTRO`, `TABLET1`…`TABLET14`, `GLOSSARY`). Adding/renaming/deleting
  a page file requires updating the matching array in `src/lib.rs`, and
  `tablet*_p*.txt` name changes affect both.
- `lboe.txt` — the full assembled book text (source the page files were split
  from).
- `converttoaiff` — self-contained bash TTS pipeline (`./converttoaiff convert`
  processes all chapters in parallel).
- `command_example.txt` — one-line example of the underlying `say` invocation.
- `scripts/dist.sh` — local cargo-dist helper (see Release process).
- `.githooks/pre-push` — pre-push hook that runs `scripts/dist.sh`.
- `.github/workflows/` — CI (see CI section). `release.yml` is **generated**.
- `index.html`, `index.css` — GitHub Pages site (auto-generated file listing).
- `screenplay/` — creative adaptation, see Screenplay section. Not code; do not
  restructure without being asked.
- Generated media (`*.aiff`, `*.m4a`, `*.mp4`) exists locally at the root
  (~40 MB per chapter) but is gitignored and never committed.

## Build, run, test

Standard Cargo commands from the repo root:

```
cargo build
cargo build --release
cargo run
cargo test --all-targets
cargo fmt -- --check
```

Install (cross-platform, per-user, no sudo — copies `lboe` and its sibling
`enki-serve` into `~/.local/bin`; release archives also ship cargo-dist
shell/PowerShell installers):

```
lboe --install
lboe --install --with-cuneiform-font
lboe --uninstall
```

`--with-cuneiform-font` installs Noto Sans Cuneiform (OFL, hash-pinned
download) per-user so terminals with system font fallback can render
original cuneiform (U+12000–U+1254F).

Web (WASM) build — the same reader in the browser via ratzilla, deployed
to GitHub Pages by `.github/workflows/web.yml`:

```
rustup target add wasm32-unknown-unknown
trunk build --release     # outputs dist/; serve locally with: trunk serve
```

The wasm build is `--no-default-features` (native-only modules — agent,
install, the candle server — are gated behind the default `terminal`
feature). The agent panel and enki-serve are native-only; `legacy.html`
preserves the former Pages landing inside the web bundle.

Clippy is invoked in CI with this exact lint configuration — run the same before
committing Rust changes:

```
cargo clippy --all-targets -- -D clippy::correctness -D clippy::suspicious -W clippy::perf -A clippy::style -A clippy::complexity -A clippy::pedantic
```

There is currently **no test suite** (`cargo test --all-targets` runs 0 tests).
If you add tests, put unit tests in `src/lib.rs` (or a `tests/` directory) and
they will be picked up by CI automatically.

TUI keybindings (for manual verification): TOC view — `↑/↓` or `j/k` navigate,
`Enter`/`l` open a chapter, `q` quit. Reading view — `↑/↓`/`j/k` scroll,
`←/→`/`p`/`n`/`PgUp`/`PgDn` change pages, `a` open the Enki agent panel
(needs `enki-serve` running; address via `LBOE_AGENT_ADDR`, key via
`LBOE_AGENT_API_KEY`), `Esc`/`h` back to TOC, `q` quit.

The app runs in raw mode on the alternate screen; `cargo run` needs a real
terminal. Verify builds headlessly with `cargo build`/`cargo clippy` instead.

## Code style

- Rust 2021 edition. No `rustfmt.toml` or `clippy.toml` — default `cargo fmt`
  formatting; clippy lint levels live only in the CI invocation above and must
  be kept in sync if changed.
- `src/lib.rs` is organized with box-drawing comment banners and keeps content
  statics, state, and rendering in distinct sections — follow that layout when
  extending it.
- Page text is decoded with `String::from_utf8_lossy` and line-wrapped by the
  custom `wrap_text` (which strips `\r` and U+FFFC); preserve that behavior for
  new content paths.
- Commit-message style in this repo: short imperative subjects, frequently
  prefixed with a topic area (`art/images: …`, `test: …`) or an action verb
  (`Add …`, `Sync …`, `Assemble …`). Match it.

## Critical gitignore gotcha

`.gitignore` is an **allowlist**: it ignores everything (`*`) and then un-ignores
only known patterns (`*.txt`, `*.md`, `*.htm*`, `*.css`, `Cargo.*`, `src/`,
`.github/workflows/*.yml`, `scripts/*.sh`, `.githooks/pre-push`, etc.).

Consequence: **any new file of an unlisted type at the root is silently ignored
by git** and will not show up in `git status`. After creating new files, run
`git status` and `git check-ignore -v <file>`; if ignored, add an explicit `!`
exception to `.gitignore`.

## Release and distribution (cargo-dist)

Releases are built with [cargo-dist](https://axodotdev.github.io/cargo-dist),
pinned at 0.30.4 in `[workspace.metadata.dist]` in `Cargo.toml`. Configured
targets: aarch64/x86_64 Apple Darwin, x86_64 Linux (gnu and musl), x86_64
Windows MSVC; shell and PowerShell installers; `pr-run-mode = "plan"`.

`scripts/dist.sh` is the supported local interface:

```
./scripts/dist.sh
./scripts/dist.sh plan
./scripts/dist.sh build
./scripts/dist.sh generate
./scripts/dist.sh check
./scripts/dist.sh install
./scripts/dist.sh tag
```

- Running it with no argument temporarily strips `allow-dirty` from
  `Cargo.toml`, runs `dist generate` purely to show the CI-manifest diff, then
  restores the tree, then runs `dist generate --check`, `dist plan`, and
  `dist build`. Artifacts land in `target/distrib/`.
- `.github/workflows/release.yml` is autogenerated by dist. **Never hand-edit
  it** — regenerate with `./scripts/dist.sh generate` and commit the result.
- Releases trigger by pushing an annotated tag matching the Cargo version:

```
./scripts/dist.sh tag
git push origin v0.7.0
```

- `.githooks/pre-push` runs the full `scripts/dist.sh` (including a dist build)
  before every push. It is only active if hooks are wired up:

```
git config core.hooksPath .githooks
```

  Be aware every `git push` then performs a multi-step release-plan/build
  locally; a slow or failing dist build blocks the push.

## CI workflows (.github/workflows/)

- `rust.yml` — on pushes to `master`/`claude/**` and PRs touching `src/`,
  `Cargo.toml`, `Cargo.lock`: matrix build on ubuntu-latest + macos-latest;
  `cargo fmt --check` (non-blocking — warns, then auto-formats and shows the
  diff); the clippy invocation above (blocking); debug + release builds;
  `cargo test --all-targets`; uploads the release binary as a 7-day artifact.
- `release.yml` — cargo-dist release pipeline (generated; see above).
- `converttoaiff.yml` — on pushes to branches matching `ma*` that touch
  `**/*_p*.txt`, `converttoaiff`, or the workflow itself: installs espeak +
  ffmpeg on Ubuntu, runs `./converttoaiff convert`, uploads the generated
  audio as a 30-day artifact.
- `jekyll-gh-pages.yml`, `jekyll-docker.yml`, `static.yml` — GitHub Pages
  deployments from the repo root on pushes to `master`. Two of these overlap
  (both `jekyll-gh-pages` and `static` deploy Pages); leave as-is unless the
  designer asks otherwise.

## Audio generation

```
./converttoaiff convert
```

macOS uses the built-in `say` + `afconvert`; Linux requires `espeak` and
`ffmpeg` (`sudo apt-get install espeak ffmpeg`). Chapters are converted in
parallel in background jobs; output files (`*.aiff`, `*.m4a`) are gitignored.
Regenerating audio after editing page files is a manual/CI step, not part of
the Rust build.

## Screenplay subproject (`screenplay/`)

A structured screen adaptation (mythic sci-fi feature + prequel + two optional
sequels) in Markdown: `development/` (source map, character guide, continuity,
reviews), `main-film/` and `prequel/` (outline, treatment, eight `sequence-*.md`
files each, assembled first/second drafts), `sequels/` (outlines only),
`parallel-construction/`, and `art/` (generated images plus an `images.md`
index). Its `README.md` is authoritative for targets and story rules.

Workflow constraint, quoted from that README: "develop incrementally and push
to screenplay topic branch incrementally" — each stable stage gets its own
commit on the `screenplay` branch, and existing repository source files remain
unchanged.

## References for agents

- `screenplay/development/references.md` — the reference library: external primary-source corpora (ORACC/AMGG, ETCSL, eBL), in-repo canon docs, page-file citation convention, and the image-generation workflow. Consult it before research or art-direction tasks.
- Character/appearance canon: `screenplay/art/characters/enki.md` (source-text appearance canon) and `screenplay/art/background/nibiru-cultural-traditional-art.md`.
- Image program: prompt cards in `screenplay/art/images/batch-5-prompts.md`; canonical index `screenplay/art/images/images.md`.

## Security considerations

- The app is a self-contained local TUI: no network access, no file I/O at
  runtime, no `unsafe` code, no secrets or credential handling anywhere in the
  repo.
- Do not commit generated media (`*.aiff`, `*.m4a`, `*.mp4` are ignored by
  design) or any `.env`/key material; the allowlist `.gitignore` would hide
  unexpected file types rather than protect them, so review new-root-file
  additions explicitly.
- CI release workflow has `contents: write` via `GITHUB_TOKEN` and only runs on
  version tags; keep tag pushes deliberate.
