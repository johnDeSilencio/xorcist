use anyhow::Result;
use axum::{
    Router,
    response::Html,
    routing::{get, get_service},
};
use clap::Parser;
use std::path::PathBuf;
use tokio::runtime::LocalRuntime;
use tower_http::services::ServeDir;

const DEFAULT_PUBLIC_DIRECTORY: &str = "./public";
const DEFAULT_POSTS_DIRECTORY: &str = "./posts";

/// My brain dump and personal blog
#[derive(Parser)]
struct Args {
    /// The TCP port that the HTTP server should listen on
    #[arg(short = 'p', long, default_value_t = 8080)]
    http_port: u16,

    /// Path to the public assets directory (where the favicon is located, for instance)
    #[arg(short, long)]
    public_directory: Option<PathBuf>,

    /// Path to the posts directory
    #[arg(short, long)]
    posts_directory: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let http_port = args.http_port;
    let public_directory = args
        .public_directory
        .unwrap_or_else(|| PathBuf::from(DEFAULT_PUBLIC_DIRECTORY));
    let posts_directory = args
        .posts_directory
        .unwrap_or_else(|| PathBuf::from(DEFAULT_POSTS_DIRECTORY));

    let static_route =
        Router::new().nest_service("/public", get_service(ServeDir::new(public_directory)));

    let posts_route =
        Router::new().nest_service("/posts", get_service(ServeDir::new(posts_directory)));

    println!("http_port: {http_port}");

    let app = Router::new()
        .merge(static_route)
        .merge(posts_route)
        .route("/", get(main_page));

    let rt = LocalRuntime::new()?;

    rt.block_on(async {
        let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{http_port}")).await?;

        axum::serve(listener, app).await?;

        Ok(())
    })
}

async fn main_page() -> Html<&'static str> {
    Html("<a href=\"/posts/20261229-whitespace-passwords/index.html\">Whitespace Passwords</a>")
}
