use crate::commands::god::BoreWakers;
use crate::db::DbState;
use crate::models::task::Task;
use rusqlite::params;
use tauri::State;
use uuid::Uuid;
use chrono::Utc;

#[tauri::command]
pub fn assign_task(
    db: State<'_, DbState>,
    bore_wakers: State<'_, BoreWakers>,
    title: String,
    description: Option<String>,
    priority: Option<String>,
    assigned_to: Option<String>,
) -> Result<Task, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let desc = description.unwrap_or_default();
    let prio = priority.unwrap_or_else(|| "normal".into());

    conn.execute(
        "INSERT INTO tasks (id, title, description, priority, status, assigned_to, created_at)
         VALUES (?1, ?2, ?3, ?4, 'active', ?5, ?6)",
        params![id, title, desc, prio, assigned_to, now],
    )
    .map_err(|e| e.to_string())?;

    if let Some(ref agent_id) = assigned_to {
        if let Ok(wakers) = bore_wakers.lock() {
            if let Some(tx) = wakers.get(agent_id) {
                let _ = tx.send(());
            }
        }
    }

    Ok(Task {
        id,
        title,
        description: desc,
        priority: prio,
        status: "active".into(),
        assigned_to,
        world_x: 128.0,
        world_y: 128.0,
        created_at: now,
        completed_at: None,
    })
}

#[tauri::command]
pub fn get_tasks(
    db: State<'_, DbState>,
    status: Option<String>,
) -> Result<Vec<Task>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let filter = status.unwrap_or_else(|| "active".into());

    let mut stmt = conn
        .prepare(
            "SELECT id, title, description, priority, status, assigned_to,
                    world_x, world_y, created_at, completed_at
             FROM tasks WHERE status = ?1",
        )
        .map_err(|e| e.to_string())?;

    let tasks = stmt
        .query_map(params![filter], |row| {
            Ok(Task {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                priority: row.get(3)?,
                status: row.get(4)?,
                assigned_to: row.get(5)?,
                world_x: row.get(6)?,
                world_y: row.get(7)?,
                created_at: row.get(8)?,
                completed_at: row.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(tasks)
}

#[tauri::command]
pub fn complete_task(db: State<'_, DbState>, id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let now = Utc::now().to_rfc3339();
    let rows = conn.execute(
        "UPDATE tasks SET status = 'completed', completed_at = ?1 WHERE id = ?2",
        params![now, id],
    )
    .map_err(|e| e.to_string())?;
    if rows == 0 {
        return Err(format!("task {id} not found"));
    }
    Ok(())
}
