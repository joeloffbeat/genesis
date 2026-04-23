use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub priority: String,
    pub status: String,
    pub assigned_to: Option<String>,
    pub world_x: f64,
    pub world_y: f64,
    pub created_at: String,
    pub completed_at: Option<String>,
}
