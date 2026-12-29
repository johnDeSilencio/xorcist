use anyhow::Result;
use axum::{Router, routing::get};
use clap::Parser;
use tokio::runtime::LocalRuntime;

/// My brain dump and personal blog
#[derive(Parser)]
struct Args {
    /// The TCP port that the HTTP server should listen on
    #[arg(short = 'p', long, default_value_t = 8080)]
    http_port: u16,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let http_port = args.http_port;

    println!("http_port: {http_port}");

    let app = Router::new().route("/", get(|| async { "Hello world!" }));

    let rt = LocalRuntime::new()?;

    rt.block_on(async {
        let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{http_port}")).await?;

        axum::serve(listener, app).await?;

        Ok(())
    })
}
