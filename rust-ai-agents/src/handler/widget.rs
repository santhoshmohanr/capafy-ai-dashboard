use axum::{Json, extract::State as AxumState};

use crate::{AppState, app_state::WidgetState, error::ApiError, models::widget::WidgetRequest};

pub async fn update_widget(
    AxumState(app): AxumState<AppState>,
    Json(request): Json<WidgetRequest>,
) -> Result<Json<WidgetState>, ApiError> {
    // Validate supported widget operations.
    match (request.kind.as_str(), request.action.as_str()) {
        ("task", "toggle") | ("task", "delete") | ("note", "delete") | ("learning", "delete") |  ("stories", "delete") => {}

        _ => {
            return Err(ApiError::bad_request("unknown widget action"));
        }
    }

    let state = app
        .memory_store
        .update_state(|state| {
            match (request.kind.as_str(), request.action.as_str()) {
                ("task", "toggle") => {
                    if let Some(task) = state.tasks.iter_mut().find(|task| task.id == request.id) {
                        task.done = !task.done;
                    }
                }

                ("task", "delete") => {
                    state.tasks.retain(|task| task.id != request.id);
                }

                ("note", "delete") => {
                    state.notes.retain(|note| note.id != request.id);
                }

                ("learning", "delete") => {
                    state.topics.retain(|topic| topic.id != request.id);
                }

                ("stories", "delete") => {
                    state.stories.retain(|topic| topic.id != request.id);
                }

                _ => unreachable!(),
            }

            Ok(())
        })
        .await
        .map_err(|error| {
            tracing::error!("Widget update failed: {}", error);

            ApiError::internal("Failed to update widget")
        })?;

    Ok(Json(state))
}
