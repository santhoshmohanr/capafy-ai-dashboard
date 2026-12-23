use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use crate::{
    app_state::AppState, memory::store::MemoryStore, orchestrator::agent::AIOrchestrator,
    router::create_router,
};

mod app_state;
mod config;
mod error;
mod handler;
mod memory;
mod models;
mod orchestrator;
mod router;
mod tools;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = config::load()?;

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    tracing::info!("Starting the Rust AI Agents Server");

    // Initialize persistent memory.
    let memory_store = match MemoryStore::new(&config.data_dir).await {
        Ok(memory_state) => memory_state,
        Err(err) => {
            tracing::error!("Error while initiazing memory. Error: {}", err);
            return Err(err);
        }
    };

    let ai_orchestrator_state = AIOrchestrator::new_open_ai_client(&config);

    tracing::info!("Memory initialized");

    // Shared application state.
    let app_state = AppState {
        memory_store,
        ai_orchestrator_state,
    };

    // Initialize API routes.
    let app = create_router(app_state);

    let address = format!("{}:{}", config.server_host, config.server_port);

    let listener = TcpListener::bind(&address).await?;

    tracing::info!("Server running on {}", address);

    axum::serve(listener, app).await?;

    Ok(())
}
