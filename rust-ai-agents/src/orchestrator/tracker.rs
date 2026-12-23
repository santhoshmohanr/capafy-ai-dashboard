use std::sync::Arc;

use serde_json::json;
use tokio::sync::Mutex;

use crate::{
    models::chat::{Step, StepKind},
    tools::ToolResponse,
};

#[derive(Clone, Default)]
pub struct ExecutionTracker {
    steps: Arc<Mutex<Vec<Step>>>,
}

#[allow(unused)]
impl ExecutionTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn record_plan(&self, result: String) {
        self.steps.lock().await.push(Step {
            kind: StepKind::Plan,
            tool: None,
            ok: true,
            result,
        });
    }

    pub async fn record_tool(&self, tool: &str, response: &ToolResponse) {
        self.steps.lock().await.push(Step {
            kind: StepKind::Tool,
            tool: Some(tool.to_string()),
            ok: response.success,
            result: json!(response).to_string(),
        });
    }

    pub async fn record_verification(&self, ok: bool, result: String) {
        self.steps.lock().await.push(Step {
            kind: StepKind::Verify,
            tool: None,
            ok,
            result,
        });
    }

    pub async fn step_count(&self) -> usize {
        self.steps.lock().await.len()
    }

    pub async fn steps_since(&self, index: usize) -> Vec<Step> {
        self.steps
            .lock()
            .await
            .iter()
            .skip(index)
            .cloned()
            .collect()
    }

    pub async fn get_steps(&self) -> Vec<Step> {
        self.steps.lock().await.clone()
    }
}
