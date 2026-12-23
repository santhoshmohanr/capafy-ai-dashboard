use crate::{
    AppState,
    error::ApiError,
    models::chat::{ChatRequest, ChatResponse},
};
use axum::{Json, extract::State as AxumState};

pub async fn chat_request(
    AxumState(app_state): AxumState<AppState>,
    Json(request): Json<ChatRequest>,
) -> Result<Json<ChatResponse>, ApiError> {
    if request.message.trim().is_empty() {
        return Err(ApiError::bad_request("Message is empty"));
    }

    if request.chat_id.trim().is_empty() {
        return Err(ApiError::bad_request("Chat ID is required"));
    }

    tracing::info!("Chat request received");

    let response = app_state
        .ai_orchestrator_state
        .execute(app_state.memory_store.clone(), request)
        .await
        .map_err(|_| {
            tracing::error!("Agent execution failed");

            ApiError::bad_gateway("AI agent execution failed")
        })?;

    Ok(Json(response))
}
