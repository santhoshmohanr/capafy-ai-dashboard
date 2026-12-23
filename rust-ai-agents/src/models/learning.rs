use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Learning {
    pub id: String,
    pub topic: String,
    pub links: Vec<String>,
    pub details: Vec<String>,
}
