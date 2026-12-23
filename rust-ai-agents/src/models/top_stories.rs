use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TopStories {
    pub id: String,
    pub title: String,
    pub url: String,
}
