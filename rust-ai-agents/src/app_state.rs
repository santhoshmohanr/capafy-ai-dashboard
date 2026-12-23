use serde::{Deserialize, Serialize};

use crate::memory::store::MemoryStore;
use crate::models::{learning::Learning, note::Note, task::Task, top_stories::TopStories};
use crate::orchestrator::agent::AIOrchestrator;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetState {
    pub tasks: Vec<Task>,
    pub topics: Vec<Learning>,
    pub notes: Vec<Note>,
    pub sources: Vec<String>,
    pub stories: Vec<TopStories>,
}

#[derive(Clone)]
pub struct AppState {
    pub memory_store: MemoryStore,
    pub ai_orchestrator_state: AIOrchestrator,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_default_state() {
        let state = WidgetState::default();

        let result = serde_json::to_value(state).unwrap();

        assert_eq!(
            result,
            json!({
                "tasks": [],
                "topics": [],
                "notes": [],
                "sources": [],
                "news": {
                    "items": [],
                    "errors": []
                }
            })
        );
    }
}
