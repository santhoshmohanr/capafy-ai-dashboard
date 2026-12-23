use rig::tool::Tool;

use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::orchestrator::tracker::ExecutionTracker;
use crate::{memory::store::MemoryStore, models::task::Task, tools::ToolResponse};

#[derive(Debug, Deserialize)]
pub struct TaskArgs {
    pub action: String,
    pub id: Option<String>,
    pub title: Option<String>,
    pub day: Option<String>,
}

#[derive(Clone)]
pub struct TasksTool {
    memory: MemoryStore,
    tracker: ExecutionTracker,
}

impl TasksTool {
    pub fn new(memory: MemoryStore) -> Self {
        Self {
            memory,
            tracker: ExecutionTracker::new(),
        }
    }

    pub fn with_tracker(mut self, tracker: ExecutionTracker) -> Self {
        self.tracker = tracker;
        self
    }

    async fn add(&self, title: Option<String>, day: Option<String>) -> ToolResponse {
        let title = match title {
            Some(title) if !title.trim().is_empty() => title.trim().to_string(),

            _ => return ToolResponse::failure("Task title is required"),
        };

        if let Some(ref date) = day {
            if NaiveDate::parse_from_str(date, "%Y-%m-%d").is_err() {
                return ToolResponse::failure("Date must be YYYY-MM-DD");
            }
        }

        let task = Task {
            id: Uuid::new_v4().to_string(),
            title,
            day,
            done: false,
        };

        let result = self
            .memory
            .update_state(|state| {
                state.tasks.push(task.clone());
                Ok(())
            })
            .await;

        match result {
            Ok(_) => ToolResponse::success("Task created successfully", Some(json!(task))),

            Err(_) => ToolResponse::failure("Failed to save task"),
        }
    }

    async fn list(&self) -> ToolResponse {
        let state = self.memory.get_state().await;

        ToolResponse::success("Tasks retrieved successfully", Some(json!(state.tasks)))
    }

    async fn complete(&self, id: Option<String>) -> ToolResponse {
        let Some(id) = id else {
            return ToolResponse::failure("Task ID is required");
        };

        let result = self
            .memory
            .update_state(|state| {
                let task = state
                    .tasks
                    .iter_mut()
                    .find(|task| task.id == id)
                    .ok_or_else(|| anyhow::anyhow!("Task not found"))?;

                task.done = true;

                Ok(())
            })
            .await;

        match result {
            Ok(_) => ToolResponse::success(
                "Task completed successfully",
                Some(json!({
                    "id": id,
                    "done": true
                })),
            ),

            Err(error) => ToolResponse::failure(error.to_string()),
        }
    }

    async fn delete(&self, id: Option<String>) -> ToolResponse {
        let Some(id) = id else {
            return ToolResponse::failure("Task ID is required");
        };

        let result = self
            .memory
            .update_state(|state| {
                let index = state
                    .tasks
                    .iter()
                    .position(|task| task.id == id)
                    .ok_or_else(|| anyhow::anyhow!("Task not found"))?;

                state.tasks.remove(index);

                Ok(())
            })
            .await;

        match result {
            Ok(_) => ToolResponse::success("Task deleted successfully", Some(json!({ "id": id }))),

            Err(error) => ToolResponse::failure(error.to_string()),
        }
    }
}

impl Tool for TasksTool {
    const NAME: &'static str = "tasks";

    type Error = std::convert::Infallible;
    type Args = TaskArgs;
    type Output = ToolResponse;

    fn description(&self) -> String {
        "Manage user tasks. Add, list, complete \
                 or delete tasks. List tasks to find \
                 their IDs before completing or deleting."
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
                        "complete",
                        "delete"
                    ]
                },
                "id": {
                    "type": "string",
                    "description": "Existing task ID"
                },
                "title": {
                    "type": "string",
                    "description": "Task title"
                },
                "day": {
                    "type": "string",
                    "description": "Date in YYYY-MM-DD format"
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
            "Executing tasks tool"
        );

        let response = match args.action.as_str() {
            "add" => self.add(args.title, args.day).await,
            "list" => self.list().await,
            "complete" => self.complete(args.id).await,
            "delete" => self.delete(args.id).await,

            _ => ToolResponse::failure("Unsupported task action"),
        };

        self.tracker.record_tool(Self::NAME, &response).await;

        Ok(response)
    }
}
