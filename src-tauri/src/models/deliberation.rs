use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deliberation {
    pub id: String,
    pub task_id: String,
    pub agent_id: String,
    pub content: String,
    pub is_dissent: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliberationResult {
    pub deliberation: Deliberation,
    pub sleep_debt_delta: f64,
    pub mood_delta: i64,
}
