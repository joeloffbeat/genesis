use serde::{Deserialize, Serialize};
use crate::models::deliberation::Deliberation;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MorningReport {
    pub id: String,
    pub generated_at: String,
    pub void_duration_secs: Option<i64>,
    pub summary: ReportSummary,
    pub dissent_log: Vec<DissentEntry>,
    pub mood_summary: std::collections::HashMap<String, i64>,
    pub raw_deliberations: Vec<Deliberation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSummary {
    pub tasks_deliberated: Vec<String>,
    pub decisions_reached: Vec<String>,
    pub options_ranked: Vec<String>,
    pub open_questions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DissentEntry {
    pub agent_name: String,
    pub task_title: String,
    pub dissenting_opinion: String,
}
