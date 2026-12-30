fn main() -> Result<(), std::io::Error> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--install") => lboe::install::install(),
        Some("--uninstall") => lboe::install::uninstall_current(),
        Some("--version") | Some("-V") => {
            println!("lboe {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("--help") | Some("-h") => {
            println!(
                "lboe {} — TUI reader for The Lost Book of Enki",
                env!("CARGO_PKG_VERSION")
            );
            println!();
            println!("usage: lboe [OPTIONS]");
            println!();
            println!("options:");
            println!("  (no args)      start the reader");
            println!("  --install      copy lboe + enki-serve to ~/.local/bin");
            println!("  --uninstall    remove them");
            println!("  --version      print version");
            println!("  --help         print this help");
            Ok(())
        }
        _ => lboe::run_app(),
    }
}
