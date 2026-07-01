mod app;
mod config;
mod db;
mod error;
mod models;
mod routes;
mod scheduler;
mod utils;

use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let db = Arc::new(db::Database::init().expect("Failed to initialize database"));

    // Start scheduler
    scheduler::start_scheduler(db.clone()).await;

    // Start HTTP server
    let app = app::create_app(db);
    let server_cfg = config::Config::current_server();
    let addr = format!("{}:{}", server_cfg.host, server_cfg.port);
    tracing::info!("🔥 HotSpot API is running on http://{}", addr);
    tracing::info!("📖 API Docs: http://localhost:{}/api/docs", server_cfg.port);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}