use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub template_json: String,
    pub sprite_key: String,
    pub sleep_debt: f64,
    pub mood_state: i64,
    pub void_philosophy: Option<String>,
    pub is_scribe: bool,
    pub world_x: f64,
    pub world_y: f64,
    pub created_at: String,
    pub last_void_entry: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AgentPatch {
    pub sleep_debt: Option<f64>,
    pub mood_state: Option<i64>,
    pub void_philosophy: Option<String>,
    pub world_x: Option<f64>,
    pub world_y: Option<f64>,
}
