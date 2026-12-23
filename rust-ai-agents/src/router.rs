use axum::{
    Json, Router,
    extract::State as AxumState,
    routing::{get, post},
};

use crate::{
    app_state::{AppState, WidgetState},
    handler::{chat::chat_request, widget::update_widget},
};

async fn health() -> &'static str {
    "ok"
}

async fn get_state(AxumState(app): AxumState<AppState>) -> Json<WidgetState> {
    Json(app.memory_store.get_state().await)
}

//map router with handler method
pub fn create_router(app_state: AppState) -> Router {
    // Initialize API routes.
    Router::new()
        .route("/health", get(health))
        .route("/api/state", get(get_state))
        .route("/api/widget", post(update_widget))
        .route("/api/chat", post(chat_request))
        .with_state(app_state)
}
