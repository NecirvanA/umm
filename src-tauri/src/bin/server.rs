use cant_say_umm_lib::server::run_standalone_server;
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7777);

    let static_dir = std::env::var("STATIC_DIR")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            let candidates = [PathBuf::from("dist"), PathBuf::from("../dist")];
            candidates
                .into_iter()
                .find(|p| p.join("index.html").exists())
        });

    if let Err(err) = run_standalone_server(port, static_dir).await {
        eprintln!("Fatal server error: {}", err);
        std::process::exit(1);
    }
}
