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

use serde_json::json;
use std::time::Instant;

use crate::models::chat::{AgentIterationLog, StepKind};

#[derive(Clone)]
pub struct AIOrchestrator {
    pub openai: Arc<OpenAI>,
    pub model: Arc<String>,
    pub max_iterations: usize,
    pub chat_history: Arc<RwLock<HashMap<String, Vec<Message>>>>,
}

impl AIOrchestrator {
    pub fn new_open_ai_client(app_config: &AppConfig) -> Self {
        let openai = Arc::new(OpenAI::new(&app_config.openai_api_key));

        Self {
            openai,
            model: Arc::new(app_config.openai_model.clone()),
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

        // Aggregate native execution log.
        let agent_logs = vec![AgentIterationLog {
            iteration: 0,
            phase: "native_execution".to_string(),
            status: if completed {
                "success".to_string()
            } else {
                "failed".to_string()
            },
            summary: format!(
                "Rig execution finished with {} tool calls",
                tool_calls.len()
            ),
            duration_ms: total_duration_ms,
            tool_calls,
            completed,
        }];

        // Construct final chat response.
        Ok(ChatResponse {
            reply,
            iterations: iterations,
            completed,
            total_duration_ms,
            termination_reason,
            agent_logs,
            steps,
            state: memory.get_state().await,
        })
    }
}
