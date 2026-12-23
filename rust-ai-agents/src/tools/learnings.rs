use rig::tool::Tool;

use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::orchestrator::tracker::ExecutionTracker;
use crate::{memory::store::MemoryStore, models::learning::Learning, tools::ToolResponse};

#[derive(Debug, Deserialize)]
pub struct LearningArgs {
    pub action: String,
    pub id: Option<String>,
    pub topic: Option<String>,
    pub links: Option<Vec<String>>,
    pub details: Option<Vec<String>>,
}

#[derive(Clone)]
pub struct LearningTool {
    memory: MemoryStore,
    tracker: ExecutionTracker,
}

impl LearningTool {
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

    async fn add(&self, args: LearningArgs) -> ToolResponse {
        let topic = match args.topic {
            Some(topic) if !topic.trim().is_empty() => topic.trim().to_string(),

            _ => return ToolResponse::failure("Learning topic is required"),
        };

        let learning = Learning {
            id: Uuid::new_v4().to_string(),
            topic,
            links: args.links.unwrap_or_default(),
            details: args.details.unwrap_or_default(),
        };

        let result = self
            .memory
            .update_state(|state| {
                state.topics.push(learning.clone());
                Ok(())
            })
            .await;

        match result {
            Ok(_) => {
                ToolResponse::success("Learning topic created successfully", Some(json!(learning)))
            }

            Err(_) => ToolResponse::failure("Failed to save learning topic"),
        }
    }

    async fn list(&self) -> ToolResponse {
        let state = self.memory.get_state().await;

        ToolResponse::success("Learning topics retrieved", Some(json!(state.topics)))
    }

    async fn update(&self, args: LearningArgs) -> ToolResponse {
        let Some(id) = args.id else {
            return ToolResponse::failure("Learning topic ID is required");
        };

        let result = self
            .memory
            .update_state(|state| {
                let learning = state
                    .topics
                    .iter_mut()
                    .find(|item| item.id == id)
                    .ok_or_else(|| anyhow::anyhow!("Learning topic not found"))?;

                if let Some(topic) = args.topic {
                    if topic.trim().is_empty() {
                        anyhow::bail!("Topic cannot be empty");
                    }

                    learning.topic = topic.trim().to_string();
                }

                if let Some(links) = args.links {
                    for link in links {
                        if !learning.links.contains(&link) {
                            learning.links.push(link);
                        }
                    }
                }

                if let Some(details) = args.details {
                    for detail in details {
                        if !learning.details.contains(&detail) {
                            learning.details.push(detail);
                        }
                    }
                }

                Ok(())
            })
            .await;

        match result {
            Ok(state) => {
                let learning = state.topics.iter().find(|item| item.id == id);

                ToolResponse::success("Learning topic updated", Some(json!(learning)))
            }

            Err(error) => ToolResponse::failure(error.to_string()),
        }
    }

    async fn delete(&self, id: Option<String>) -> ToolResponse {
        let Some(id) = id else {
            return ToolResponse::failure("Learning topic ID is required");
        };

        let result = self
            .memory
            .update_state(|state| {
                let index = state
                    .topics
                    .iter()
                    .position(|item| item.id == id)
                    .ok_or_else(|| anyhow::anyhow!("Learning topic not found"))?;

                state.topics.remove(index);

                Ok(())
            })
            .await;

        match result {
            Ok(_) => ToolResponse::success("Learning topic deleted", Some(json!({ "id": id }))),

            Err(error) => ToolResponse::failure(error.to_string()),
        }
    }
}

impl Tool for LearningTool {
    const NAME: &'static str = "learning";

    type Error = std::convert::Infallible;
    type Args = LearningArgs;
    type Output = ToolResponse;

    fn description(&self) -> String {
        "Manage learning topics, resource links \
                 and learning details. Add, list, update \
                 or delete topics. Updates append new \
                 links and details without duplicates. \
                 List topics to find existing IDs."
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
                "topic": {
                    "type": "string"
                },
                "links": {
                    "type": "array",
                    "items": {
                        "type": "string"
                    }
                },
                "details": {
                    "type": "array",
                    "items": {
                        "type": "string"
                    }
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
            "Executing learning tool"
        );

        let response = match args.action.as_str() {
            "add" => self.add(args).await,
            "list" => self.list().await,
            "update" => self.update(args).await,
            "delete" => self.delete(args.id).await,

            _ => ToolResponse::failure("Unsupported learning action"),
        };

        self.tracker.record_tool(Self::NAME, &response).await;

        Ok(response)
    }
}
