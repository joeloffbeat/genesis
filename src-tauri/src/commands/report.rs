use crate::commands::ollama::{build_deliberation_prompt, call_ollama, make_deliberation};
use crate::config::Config;
use crate::db::DbState;
use crate::models::deliberation::Deliberation;
use crate::models::report::{DissentEntry, MorningReport, ReportSummary};
use rusqlite::params;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;
use chrono::Utc;

/// Phase 1: deliberate with all active agents on all active tasks,
/// then synthesize a Morning Report directly (no scribe agent).
#[tauri::command]
pub async fn generate_morning_report(
    db: State<'_, DbState>,
    config: State<'_, Config>,
    app: AppHandle,
) -> Result<MorningReport, String> {
    // 1. Load agents and tasks
    let (agents, tasks) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        let agents = load_agents(&conn)?;
        let tasks = load_active_tasks(&conn)?;
        (agents, tasks)
    };

    let mut all_deliberations: Vec<Deliberation> = Vec::new();
    let mut dissent_entries: Vec<DissentEntry> = Vec::new();
    let mut decisions: Vec<String> = Vec::new();
    let questions: Vec<String> = Vec::new(); // Phase 2: extract open questions from deliberations

    // Track live agent state to avoid stale snapshots across iterations
    let mut agent_state: std::collections::HashMap<String, (f64, i64)> = agents
        .iter()
        .map(|a| (a.id.clone(), (a.sleep_debt, a.mood_state)))
        .collect();

    for task in &tasks {
        for agent in &agents {
            let (current_debt, current_mood) = agent_state
                .get(&agent.id)
                .copied()
                .unwrap_or((agent.sleep_debt, agent.mood_state));

            let prompt = build_deliberation_prompt(
                &agent.template_json,
                &task.title,
                &task.description,
                current_debt,
                current_mood,
            );

            let content = call_ollama(prompt, &config).await?;

            // Emit chunk event so UI can stream the response
            app.emit("deliberation_chunk", serde_json::json!({
                "agent_id": agent.id,
                "agent_name": agent.name,
                "task_id": task.id,
                "chunk": &content,
            }))
            .ok();

            let result = make_deliberation(&task.id, &agent.id, content);

            if result.deliberation.is_dissent {
                dissent_entries.push(DissentEntry {
                    agent_name: agent.name.clone(),
                    task_title: task.title.clone(),
                    dissenting_opinion: result.deliberation.content.clone(),
                });
            }

            // Simple heuristic: first sentence as decision
            let decision = result.deliberation.content.lines().next().unwrap_or("").to_string();
            decisions.push(format!("{} on '{}': {}", agent.name, task.title, decision));

            // Save deliberation to DB
            {
                let conn = db.0.lock().map_err(|e| e.to_string())?;
                save_deliberation(&conn, &result.deliberation)?;
                // Update agent state using live snapshot, not initial snapshot
                let (current_debt, current_mood) = agent_state
                    .get(&agent.id)
                    .copied()
                    .unwrap_or((agent.sleep_debt, agent.mood_state));
                let new_debt = (current_debt + result.sleep_debt_delta).min(1.0);
                let new_mood = (current_mood + result.mood_delta).clamp(1, 10);
                conn.execute(
                    "UPDATE agents SET sleep_debt = ?1, mood_state = ?2 WHERE id = ?3",
                    params![new_debt, new_mood, agent.id],
                ).map_err(|e| e.to_string())?;
                agent_state.insert(agent.id.clone(), (new_debt, new_mood));
            }

            all_deliberations.push(result.deliberation);
        }
    }

    // Get void duration
    let void_duration = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT duration_secs FROM void_events ORDER BY entered_at DESC LIMIT 1",
            [],
            |row| row.get::<_, Option<i64>>(0),
        ).ok().flatten()
    };

    // Build mood summary
    let mood_summary: std::collections::HashMap<String, i64> = agents
        .iter()
        .map(|a| (a.id.clone(), a.mood_state))
        .collect();

    let report = MorningReport {
        id: Uuid::new_v4().to_string(),
        generated_at: Utc::now().to_rfc3339(),
        void_duration_secs: void_duration,
        summary: ReportSummary {
            tasks_deliberated: tasks.iter().map(|t| t.title.clone()).collect(),
            decisions_reached: decisions,
            options_ranked: vec![],
            open_questions: questions,
        },
        dissent_log: dissent_entries,
        mood_summary,
        raw_deliberations: all_deliberations,
    };

    // Save report
    {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        save_report(&conn, &report)?;
    }

    // Notify via NotificationService
    app.emit("morning_report_ready", &report)
        .map_err(|e| e.to_string())?;

    Ok(report)
}

#[tauri::command]
pub fn get_reports(db: State<'_, DbState>) -> Result<Vec<serde_json::Value>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, generated_at, void_duration_secs FROM morning_reports ORDER BY generated_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "generated_at": row.get::<_, String>(1)?,
                "void_duration_secs": row.get::<_, Option<i64>>(2)?,
            }))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

// ── helpers ──────────────────────────────────────────────────────────────────

fn load_agents(conn: &rusqlite::Connection) -> Result<Vec<crate::models::agent::Agent>, String> {
    let mut stmt = conn.prepare(
        "SELECT id, name, template_json, sprite_key, sleep_debt, mood_state,
                void_philosophy, is_scribe, world_x, world_y, created_at, last_void_entry,
                color, personality, bore_interval_secs, tile_x, tile_y, journey_log_path, last_activity_ts
         FROM agents"
    ).map_err(|e| e.to_string())?;
    let agents = stmt.query_map([], |row| Ok(crate::models::agent::Agent {
        id: row.get(0)?, name: row.get(1)?, template_json: row.get(2)?,
        sprite_key: row.get(3)?, sleep_debt: row.get(4)?, mood_state: row.get(5)?,
        void_philosophy: row.get(6)?, is_scribe: row.get::<_, i64>(7)? != 0,
        world_x: row.get(8)?, world_y: row.get(9)?, created_at: row.get(10)?,
        last_void_entry: row.get(11)?,
        color: row.get(12)?, personality: row.get(13)?, bore_interval_secs: row.get(14)?,
        tile_x: row.get(15)?, tile_y: row.get(16)?, journey_log_path: row.get(17)?,
        last_activity_ts: row.get(18)?,
    }))
    .map_err(|e| e.to_string())?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())?;
    Ok(agents)
}

fn load_active_tasks(conn: &rusqlite::Connection) -> Result<Vec<crate::models::task::Task>, String> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, priority, status, assigned_to,
                world_x, world_y, created_at, completed_at
         FROM tasks WHERE status = 'active'"
    ).map_err(|e| e.to_string())?;
    let tasks = stmt.query_map([], |row| Ok(crate::models::task::Task {
        id: row.get(0)?, title: row.get(1)?, description: row.get(2)?,
        priority: row.get(3)?, status: row.get(4)?, assigned_to: row.get(5)?,
        world_x: row.get(6)?, world_y: row.get(7)?, created_at: row.get(8)?,
        completed_at: row.get(9)?,
    }))
    .map_err(|e| e.to_string())?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())?;
    Ok(tasks)
}

fn save_deliberation(conn: &rusqlite::Connection, d: &Deliberation) -> Result<(), String> {
    conn.execute(
        "INSERT INTO deliberations (id, task_id, agent_id, content, is_dissent, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![d.id, d.task_id, d.agent_id, d.content, d.is_dissent as i64, d.created_at],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

fn save_report(conn: &rusqlite::Connection, r: &MorningReport) -> Result<(), String> {
    conn.execute(
        "INSERT INTO morning_reports (id, generated_at, void_duration_secs, summary_json, dissent_log_json, mood_summary_json, raw_deliberations_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            r.id,
            r.generated_at,
            r.void_duration_secs,
            serde_json::to_string(&r.summary).unwrap_or_default(),
            serde_json::to_string(&r.dissent_log).unwrap_or_default(),
            serde_json::to_string(&r.mood_summary).unwrap_or_default(),
            serde_json::to_string(&r.raw_deliberations).unwrap_or_default(),
        ],
    ).map_err(|e| e.to_string())?;
    Ok(())
}
