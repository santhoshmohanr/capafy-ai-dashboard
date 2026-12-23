use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct WidgetRequest {
    pub kind: String,
    pub id: String,
    pub action: String,
}
