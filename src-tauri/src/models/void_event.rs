use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoidEvent {
    pub id: String,
    pub entered_at: String,
    pub exited_at: Option<String>,
    pub duration_secs: Option<i64>,
}
