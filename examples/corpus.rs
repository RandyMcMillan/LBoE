use std::path::Path;

fn main() -> std::io::Result<()> {
    let out_dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/corpus".to_string());
    lboe::corpus::run(Path::new(&out_dir))
}
