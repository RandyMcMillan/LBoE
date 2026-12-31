#[cfg(feature = "terminal")]
fn main() -> Result<(), std::io::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);

    if has("--version") || has("-V") {
        println!("lboe {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if has("--help") || has("-h") {
        println!(
            "lboe {} — TUI reader for The Lost Book of Enki",
            env!("CARGO_PKG_VERSION")
        );
        println!();
        println!("usage: lboe [OPTIONS]");
        println!();
        println!("options:");
        println!("  (no args)                  start the reader");
        println!("  --install                  copy lboe + enki-serve to ~/.local/bin");
        println!("  --with-cuneiform-font      with --install: also install Noto Sans Cuneiform");
        println!("  --uninstall                remove installed binaries");
        println!("  --version                  print version");
        println!("  --help                     print this help");
        return Ok(());
    }
    if has("--install") {
        lboe::install::install()?;
        if has("--with-cuneiform-font") {
            lboe::install::install_cuneiform_font()?;
        }
        return Ok(());
    }
    if has("--uninstall") {
        return lboe::install::uninstall_current();
    }
    lboe::run_app()
}

#[cfg(not(feature = "terminal"))]
fn main() -> Result<(), std::io::Error> {
    lboe::run_app()
}
