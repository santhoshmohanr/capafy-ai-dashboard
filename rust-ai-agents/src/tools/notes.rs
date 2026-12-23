use rig::{tool::Tool};

use chrono::Local;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::orchestrator::tracker::ExecutionTracker;
use crate::{memory::store::MemoryStore, models::note::Note, tools::ToolResponse};

#[derive(Debug, Deserialize)]
pub struct NoteArgs {
    pub action: String,
    pub id: Option<String>,
    pub text: Option<String>,
}

#[derive(Clone)]
pub struct NotesTool {
    memory: MemoryStore,
    chat_id: String,
    tracker: ExecutionTracker,
}

impl NotesTool {
    pub fn new(memory: MemoryStore, chat_id: String) -> Self {
        Self {
            memory,
            chat_id,
            tracker: ExecutionTracker::new(),
        }
    }

    pub fn with_tracker(mut self, tracker: ExecutionTracker) -> Self {
        self.tracker = tracker;
        self
    }

    async fn add(&self, text: Option<String>) -> ToolResponse {
        let text = match text {
            Some(text) if !text.trim().is_empty() => text,

            _ => return ToolResponse::failure("Note text is required"),
        };

        let note = Note {
            id: Uuid::new_v4().to_string(),
            chat_id: self.chat_id.clone(),
            text,
            at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
        };

        let result = self
            .memory
            .update_state(|state| {
                state.notes.push(note.clone());
                Ok(())
            })
            .await;

        match result {
            Ok(_) => ToolResponse::success("Note created successfully", Some(json!(note))),

            Err(_) => ToolResponse::failure("Failed to save note"),
        }
    }

    async fn list(&self) -> ToolResponse {
        let state = self.memory.get_state().await;

        let notes: Vec<Note> = state
            .notes
            .into_iter()
            .filter(|note| note.chat_id == self.chat_id)
            .collect();

        ToolResponse::success("Notes retrieved successfully", Some(json!(notes)))
    }

    async fn update(&self, id: Option<String>, text: Option<String>) -> ToolResponse {
        let Some(id) = id else {
            return ToolResponse::failure("Note ID is required");
        };

        let Some(text) = text else {
            return ToolResponse::failure("Note text is required");
        };

        if text.trim().is_empty() {
            return ToolResponse::failure("Note text cannot be empty");
        }

        let result = self
            .memory
            .update_state(|state| {
                let note = state
                    .notes
                    .iter_mut()
                    .find(|note| note.id == id && note.chat_id == self.chat_id)
                    .ok_or_else(|| anyhow::anyhow!("Note not found"))?;

                note.text = text;

                note.at = Local::now().format("%Y-%m-%d %H:%M").to_string();

                Ok(())
            })
            .await;

        match result {
            Ok(state) => {
                let note = state
                    .notes
                    .iter()
                    .find(|note| note.id == id && note.chat_id == self.chat_id);

                ToolResponse::success("Note updated successfully", Some(json!(note)))
            }

            Err(error) => ToolResponse::failure(error.to_string()),
        }
    }

    async fn delete(&self, id: Option<String>) -> ToolResponse {
        let Some(id) = id else {
            return ToolResponse::failure("Note ID is required");
        };

        let result = self
            .memory
            .update_state(|state| {
                let index = state
                    .notes
                    .iter()
                    .position(|note| note.id == id && note.chat_id == self.chat_id)
                    .ok_or_else(|| anyhow::anyhow!("Note not found"))?;

                state.notes.remove(index);

                Ok(())
            })
            .await;

        match result {
            Ok(_) => ToolResponse::success("Note deleted successfully", Some(json!({ "id": id }))),

            Err(error) => ToolResponse::failure(error.to_string()),
        }
    }
}

impl Tool for NotesTool {
    const NAME: &'static str = "notes";

    type Error = std::convert::Infallible;
    type Args = NoteArgs;
    type Output = ToolResponse;
    
    fn description(&self) -> String {
        "Manage notes belonging to the current \
                 chat. Add, list, update or delete notes. \
                 Update replaces existing note text. \
                 List notes to find their IDs."
            .to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": [
                        "add",
                        "list",
                        "update",
                        "delete"
                    ]
                },
                "id": {
                    "type": "string"
                },
                "text": {
                    "type": "string",
                    "description": "Note content"
                }
            },
            "required": ["action"],
            "additionalProperties": false
        })
    }
    async fn call(
        &self,
        _context: &mut rig_core::tool::ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        tracing::info!(
            action = %args.action,
            "Executing notes tool"
        );

        let response = match args.action.as_str() {
            "add" => self.add(args.text).await,
            "list" => self.list().await,
            "update" => self.update(args.id, args.text).await,
            "delete" => self.delete(args.id).await,

            _ => ToolResponse::failure("Unsupported note action"),
        };

        self.tracker.record_tool(Self::NAME, &response).await;

        Ok(response)
    }
}
