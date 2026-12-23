pub mod learnings;
pub mod notes;
pub mod tasks;
pub mod top_stories;

use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Serialize)]
pub struct ToolResponse {
    pub success: bool,
    pub message: String,
    pub data: Option<Value>,
}

impl ToolResponse {
    pub fn success(message: impl Into<String>, data: Option<Value>) -> Self {
        Self {
            success: true,
            message: message.into(),
            data,
        }
    }

    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            data: None,
        }
    }
}
