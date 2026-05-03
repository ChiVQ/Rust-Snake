mod api;
mod app;
mod game;

use axum::Router;
use std::path::PathBuf;
use tower_http::{
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tracing_subscriber::EnvFilter;

use crate::app::{AppState, GameService};

#[tokio::main]
async fn main() {
    init_tracing();

    let state = AppState::new(GameService::default());
    let frontend_dist = PathBuf::from("..")
        .join("frontend")
        .join("src")
        .join("dist");
    let static_files = ServeDir::new(frontend_dist.clone())
        .not_found_service(ServeFile::new(frontend_dist.join("index.html")));

    let app = Router::new()
        .merge(api::router())
        .fallback_service(static_files)
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind to 127.0.0.1:3000");

    tracing::info!("Rust Snake server listening on http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("server terminated unexpectedly");
}

fn init_tracing() {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("rust_snake=debug,tower_http=info"));

    tracing_subscriber::fmt().with_env_filter(env_filter).init();
}
