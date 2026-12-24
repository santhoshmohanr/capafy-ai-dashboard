use crate::app_state::WidgetState;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub chat_id: String,
    pub message: String,
}

#[allow(unused)]
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StepKind {
    Plan,
    Tool,
    Verify,
}

#[derive(Debug, Clone, Serialize)]
pub struct Step {
    pub kind: StepKind,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,

    pub ok: bool,
    pub result: String,
}

#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub reply: String,
    pub iterations: usize,
    pub completed: bool,
    pub total_duration_ms: u64,
    pub termination_reason: String,
    pub agent_logs: Vec<AgentIterationLog>,
    pub steps: Vec<Step>,
    pub state: WidgetState,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolCallLog {
    pub tool: String,
    pub action: Option<String>,
    pub ok: bool,
    pub result: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentIterationLog {
    pub iteration: usize,
    pub phase: String,
    pub status: String,
    pub summary: String,
    pub duration_ms: u64,
    pub tool_calls_logs: Vec<ToolCallLog>,
    pub completed: bool,
    pub tool_calls_steps: Vec<Step>,
}
