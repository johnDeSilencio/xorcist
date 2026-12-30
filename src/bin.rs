use anyhow::Result;
use axum::{
    Router,
    response::Html,
    routing::{get, get_service},
};
use clap::Parser;
use tokio::runtime::LocalRuntime;
use tower_http::services::ServeDir;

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

    let static_route =
        Router::new().nest_service("/public", get_service(ServeDir::new("./public")));

    let posts_route = Router::new().nest_service("/posts", get_service(ServeDir::new("./posts")));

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
