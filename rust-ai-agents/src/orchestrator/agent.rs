use chrono::Local;

use rig::{AgentBuilder, message::Message, providers::openai::OpenAI};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use crate::{
    config::AppConfig,
    memory::store::MemoryStore,
    models::chat::{ChatRequest, ChatResponse, Step},
    orchestrator::{prompt::EXECUTOR_PROMPT, tracker::ExecutionTracker},
    tools::{
        learnings::LearningTool, notes::NotesTool, tasks::TasksTool, top_stories::TopStoriesTool,
    },
};

use rig::{
    agent::hook::{ModelTurnAction, ModelTurnFinished},
    message::AssistantContent,
};

use serde_json::json;
use std::time::Instant;
use tokio::sync::Mutex;

use rig::agent::hook::{
    AgentHook, CompletionCallAction, CompletionCallEvent, HookContext, OutcomeAction, OutcomeEvent,
};

use crate::models::chat::ToolCallLog;

use crate::models::chat::{AgentIterationLog, StepKind};

#[derive(Clone)]
pub struct AIOrchestrator {
    pub openai: Arc<OpenAI>,
    pub model: Arc<String>,
    pub max_iterations: usize,
    pub min_iterations: usize,
    pub chat_history: Arc<RwLock<HashMap<String, Vec<Message>>>>,
}

impl AIOrchestrator {
    pub fn new_open_ai_client(app_config: &AppConfig) -> Self {
        let openai = Arc::new(OpenAI::new(&app_config.openai_api_key));

        Self {
            openai,
            model: Arc::new(app_config.openai_model.clone()),
            min_iterations: app_config.agent_min_iterations,
            max_iterations: app_config.agent_max_iterations,
            chat_history: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn execute(
        &self,
        memory: MemoryStore,
        request: ChatRequest,
    ) -> anyhow::Result<ChatResponse> {
        let started_at = Instant::now();
        let tracker = ExecutionTracker::new();

        let current_date = Local::now().format("%Y-%m-%d").to_string();

        let history = {
            let histories = self.chat_history.read().unwrap();

            histories.get(&request.chat_id).cloned().unwrap_or_default()
        };

        let hook = IterationHook::new(self.min_iterations);

        tracing::info!("Conversation History : {:?}", history);
        // Initialize single Rig agent.
        let agent = AgentBuilder::new(self.openai.completion(self.model.to_string()))
            .preamble(EXECUTOR_PROMPT)
            .name("capafy Personalized Dashbaord AI Agents")
            .tool(TasksTool::new(memory.clone()).with_tracker(tracker.clone()))
            .tool(LearningTool::new(memory.clone()).with_tracker(tracker.clone()))
            .tool(
                NotesTool::new(memory.clone(), request.chat_id.clone())
                    .with_tracker(tracker.clone()),
            )
            .tool(TopStoriesTool::new(memory.clone()).with_tracker(tracker.clone()))
            .build();

        let input = json!({
            "current_date": current_date,
            "user_request": request.message
        });

        // Rig native agent loop.
        let result = agent
            .prompt(input.to_string())
            .history(history.clone())
            .max_turns(self.max_iterations)
            .add_hook(hook.clone())
            .await;

        let (reply, iterations, completed, termination_reason) = match result {
            Ok(response) => {
                let iterations = response.completion_calls.len();
                let reply = response.output();

                // Save conversation context.
                {
                    let mut histories = self.chat_history.write().unwrap();

                    let history = histories.entry(request.chat_id.clone()).or_default();

                    history.push(Message::user(request.message.clone()));

                    history.push(Message::assistant(reply.clone()));

                    // Retain the latest 20 messages.
                    if history.len() > 20 {
                        let excess = history.len() - 20;
                        history.drain(..excess);
                    }
                }

                (reply, iterations, true, "completed".to_string())
            }
            Err(err) => {
                tracing::error!("Agent Execution failed, Error is {}", err);

                (
                    "Agent execution failed. Some operations may \
             already have succeeded."
                        .to_string(),
                    0,
                    false,
                    "execution_error".to_string(),
                )
            }
        };

        // Retrieve actual tool execution logs.
        let steps = tracker.get_steps().await;

        let tool_calls: Vec<Step> = steps
            .iter()
            .filter(|step| matches!(&step.kind, StepKind::Tool))
            .cloned()
            .collect();

        let total_duration_ms = started_at.elapsed().as_millis() as u64;

        let agent_logs = hook.finish(completed).await;

        let steps = tracker.get_steps().await;

        Ok(ChatResponse {
            reply,
            iterations,
            completed,
            total_duration_ms,
            termination_reason,
            agent_logs,
            steps,
            state: memory.get_state().await,
        })
    }
}

#[derive(Clone, Default)]
struct IterationHook {
    logs: Arc<Mutex<Vec<(Instant, AgentIterationLog)>>>,
    min_iterations: usize,
}

impl IterationHook {
    fn new(min_iterations: usize) -> Self {
        Self {
            logs: Arc::new(Mutex::new(Vec::new())),
            min_iterations,
        }
    }

    async fn finish(&self, completed: bool) -> Vec<AgentIterationLog> {
        let mut logs = self.logs.lock().await;

        if let Some((started, last)) = logs.last_mut() {
            last.duration_ms = started.elapsed().as_millis() as u64;
        }

        let total = logs.len();

        for (index, (_, log)) in logs.iter_mut().enumerate() {
            let is_last = index + 1 == total;

            let tools_ok = log.tool_calls_logs.iter().all(|tool| tool.ok);

            log.status = if !tools_ok || (is_last && !completed) {
                "failed".to_string()
            } else {
                "success".to_string()
            };

            let tool_summary = log
                .tool_calls_logs
                .iter()
                .map(|tool| {
                    tool.result
                        .get("message")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("Tool execution finished")
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join("; ");

            // Preserve existing verification summaries.
            if !tool_summary.is_empty() {
                log.summary = tool_summary;
            } else if log.summary.is_empty() {
                log.summary = "Model turn finished".to_string();
            }

            if is_last && completed {
                log.phase = "final_response".to_string();

                log.summary = "Generated final response".to_string();

                log.completed = true;
            } else if is_last {
                log.summary = format!("{}; Agent execution terminated", log.summary);
            }
        }

        logs.iter().map(|(_, log)| log.clone()).collect()
    }
}

impl AgentHook for IterationHook {
    async fn on_completion_call(
        &self,
        _ctx: &HookContext,
        event: CompletionCallEvent<'_>,
    ) -> CompletionCallAction {
        let mut logs = self.logs.lock().await;

        // Finish timing the previous iteration.
        if let Some((started, previous)) = logs.last_mut() {
            previous.duration_ms = started.elapsed().as_millis() as u64;
        }

        logs.push((
            Instant::now(),
            AgentIterationLog {
                iteration: event.turn,
                phase: "model_execution".to_string(),
                status: "running".to_string(),
                summary: String::new(),
                duration_ms: 0,
                tool_calls_steps: Vec::new(),
                tool_calls_logs: Vec::new(),
                completed: false,
            },
        ));

        CompletionCallAction::Continue
    }

    async fn on_outcome(&self, _ctx: &HookContext, event: OutcomeEvent<'_>) -> OutcomeAction {
        let Some(tool_name) = event.tool_name() else {
            return OutcomeAction::Proceed;
        };

        let arguments: serde_json::Value =
            serde_json::from_str(event.tool_args().unwrap_or("{}")).unwrap_or_default();

        let action = arguments
            .get("action")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string);

        let (output, ok) = match event.tool_result() {
            Some(result) => {
                let output = result.output();

                let value = output.as_json().cloned().unwrap_or_else(|| {
                    let rendered = output.render();

                    serde_json::from_str(&rendered).unwrap_or_else(|_| json!(rendered))
                });

                let ok = result.is_success()
                    && value
                        .get("success")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(true);

                (value, ok)
            }

            None => (
                json!({
                    "message": "Tool execution failed"
                }),
                false,
            ),
        };

        let mut logs = self.logs.lock().await;

        if let Some((_, log)) = logs
            .iter_mut()
            .rev()
            .find(|(_, log)| log.iteration == event.turn)
        {
            // Store actual tool execution.
            log.tool_calls_logs.push(ToolCallLog {
                tool: tool_name.to_string(),
                action: action.clone(),
                ok,
                result: output.clone(),
            });

            // Store execution step alongside model prediction.
            log.tool_calls_steps.push(Step {
                kind: StepKind::Tool,
                tool: Some(tool_name.to_string()),
                ok,
                result: json!({
                    "event": "tool_execution",
                    "action": action,
                    "arguments": arguments,
                    "output": output
                })
                .to_string(),
            });
        }

        OutcomeAction::Proceed
    }

    async fn on_model_turn_finished(
        &self,
        _ctx: &HookContext,
        event: ModelTurnFinished<'_>,
    ) -> ModelTurnAction {
        let iteration = event.turn;

        // Capture actual tool predictions from the model.
        let predicted_steps: Vec<Step> = event
            .content
            .iter()
            .filter_map(|content| match content {
                AssistantContent::ToolCall(call) => {
                    let tool_name = call.function.name.to_string();

                    let arguments = json!(call.function.arguments);

                    let prediction = json!({
                        "event": "tool_prediction",
                        "call_id": call.id.to_string(),
                        "tool": tool_name,
                        "action": arguments.get("action"),
                        "arguments": arguments,
                        "status": "predicted"
                    });

                    Some(Step {
                        kind: StepKind::Plan,
                        tool: Some(tool_name),
                        ok: true,
                        result: prediction.to_string(),
                    })
                }

                _ => None,
            })
            .collect();

        let has_tool_calls = !predicted_steps.is_empty();

        // Store model predictions in the corresponding iteration.
        {
            let mut logs = self.logs.lock().await;

            if let Some((_, log)) = logs
                .iter_mut()
                .rev()
                .find(|(_, log)| log.iteration == iteration)
            {
                log.tool_calls_steps.extend(predicted_steps);
            }
        }

        // Allow Rig to execute the predicted tools.
        if has_tool_calls {
            return ModelTurnAction::Continue;
        }

        // Enforce minimum model iterations.
        if iteration < self.min_iterations {
            tracing::info!(
                iteration,
                min_iterations = self.min_iterations,
                "Requesting additional model verification"
            );

            {
                let mut logs = self.logs.lock().await;

                if let Some((_, log)) = logs
                    .iter_mut()
                    .rev()
                    .find(|(_, log)| log.iteration == iteration)
                {
                    log.phase = "verification".to_string();

                    log.summary = "Additional verification required".to_string();

                    log.tool_calls_steps.push(Step {
                        kind: StepKind::Verify,
                        tool: None,
                        ok: true,
                        result: json!({
                            "event": "verification_requested",
                            "message": "Minimum iterations not reached"
                        })
                        .to_string(),
                    });
                }
            }

            return ModelTurnAction::retry_with_feedback(
                "Review the previous response against the original \
             user request and actual tool results. Confirm that \
             all requested operations are correct and complete. \
             Use read-only tools if necessary. Never repeat \
             successful mutations or create duplicate records.",
            );
        }

        ModelTurnAction::Continue
    }
}
