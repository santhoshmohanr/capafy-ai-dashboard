use std::convert::Infallible;

use rig::tool::Tool;

use serde::Deserialize;
use serde_json::json;
use url::Url;
use uuid::Uuid;

use crate::{
    memory::store::MemoryStore, models::top_stories::TopStories,
    orchestrator::tracker::ExecutionTracker, tools::ToolResponse,
};

#[derive(Debug, Deserialize)]
pub struct TopStoriesArgs {
    pub action: String,
    pub id: Option<String>,
    pub title: Option<String>,
    pub url: Option<String>,
}

#[derive(Clone)]
pub struct TopStoriesTool {
    memory: MemoryStore,
    tracker: ExecutionTracker,
}

impl TopStoriesTool {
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

    async fn add(&self, args: TopStoriesArgs) -> ToolResponse {
        let Some(title) = args.title else {
            return ToolResponse::failure("Title is required");
        };

        let Some(url) = args.url else {
            return ToolResponse::failure("URL is required");
        };

        let title = title.trim().to_string();

        if title.is_empty() {
            return ToolResponse::failure("Title cannot be empty");
        }

        let url = match normalize_url(&url) {
            Ok(url) => url,
            Err(_) => {
                return ToolResponse::failure("Invalid website URL");
            }
        };

        let site = TopStories {
            id: Uuid::new_v4().to_string(),
            title,
            url,
        };

        let result = self
            .memory
            .update_state(|state| {
                if state
                    .stories
                    .iter()
                    .any(|existing| existing.url == site.url)
                {
                    anyhow::bail!("Website already exists");
                }

                state.stories.push(site.clone());

                Ok(())
            })
            .await;

        match result {
            Ok(_) => ToolResponse::success("Website added successfully", Some(json!(site))),

            Err(error) => ToolResponse::failure(error.to_string()),
        }
    }

    async fn list(&self) -> ToolResponse {
        let state = self.memory.get_state().await;

        ToolResponse::success(
            "Top sites retrieved successfully",
            Some(json!(state.stories)),
        )
    }

    async fn update(&self, args: TopStoriesArgs) -> ToolResponse {
        let Some(id) = args.id else {
            return ToolResponse::failure("Website ID is required");
        };

        let title = args.title.map(|value| value.trim().to_string());

        if title.as_ref().is_some_and(|v| v.is_empty()) {
            return ToolResponse::failure("Title cannot be empty");
        }

        let url = match args.url {
            Some(value) => match normalize_url(&value) {
                Ok(url) => Some(url),
                Err(_) => {
                    return ToolResponse::failure("Invalid website URL");
                }
            },
            None => None,
        };

        let result = self
            .memory
            .update_state(|state| {
                if let Some(ref url) = url {
                    if state
                        .stories
                        .iter()
                        .any(|site| site.id != id && site.url == *url)
                    {
                        anyhow::bail!("Website already exists");
                    }
                }

                let site = state
                    .stories
                    .iter_mut()
                    .find(|site| site.id == id)
                    .ok_or_else(|| anyhow::anyhow!("Website not found"))?;

                if let Some(title) = title {
                    site.title = title;
                }

                if let Some(url) = url {
                    site.url = url;
                }

                Ok(())
            })
            .await;

        match result {
            Ok(state) => {
                let site = state.stories.iter().find(|site| site.id == id);

                ToolResponse::success("Website updated successfully", Some(json!(site)))
            }

            Err(error) => ToolResponse::failure(error.to_string()),
        }
    }

    async fn delete(&self, id: Option<String>) -> ToolResponse {
        let Some(id) = id else {
            return ToolResponse::failure("Website ID is required");
        };

        let result = self
            .memory
            .update_state(|state| {
                let position = state
                    .stories
                    .iter()
                    .position(|site| site.id == id)
                    .ok_or_else(|| anyhow::anyhow!("Website not found"))?;

                state.stories.remove(position);

                Ok(())
            })
            .await;

        match result {
            Ok(_) => {
                ToolResponse::success("Website deleted successfully", Some(json!({ "id": id })))
            }

            Err(error) => ToolResponse::failure(error.to_string()),
        }
    }
}

impl Tool for TopStoriesTool {
    const NAME: &'static str = "top_stories";

    type Error = Infallible;
    type Args = TopStoriesArgs;
    type Output = ToolResponse;

    fn description(&self) -> String {
        r#"
Manage the user's Top Sites, Stories, Bookmarks,
saved websites, articles, and useful resource links.

Supported actions:
- add: Save a website, story, or article.
- list: Retrieve existing saved entries.
- update: Modify an existing entry.
- delete: Remove an existing entry.

Prevent duplicate URLs and preserve existing content.
Use only valid HTTP or HTTPS URLs.
"#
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
                    "type": "string",
                    "description": "Existing website ID"
                },
                "title": {
                    "type": "string",
                    "description": "Website display name"
                },
                "url": {
                    "type": "string",
                    "description": "Website URL"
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
            id = ?args.id,
            "Executing top sites tool"
        );

        let response = match args.action.as_str() {
            "add" => self.add(args).await,
            "list" => self.list().await,
            "update" => self.update(args).await,
            "delete" => self.delete(args.id).await,

            _ => ToolResponse::failure("Unsupported top sites action"),
        };

        self.tracker.record_tool(Self::NAME, &response).await;

        Ok(response)
    }
}

fn normalize_url(value: &str) -> anyhow::Result<String> {
    let value = value.trim();

    let url = Url::parse(value)?;

    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        anyhow::bail!("Invalid website URL");
    }

    Ok(url.to_string())
}
