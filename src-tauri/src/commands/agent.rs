use crate::db::DbState;
use crate::models::agent::{Agent, AgentPatch};
use rusqlite::params;
use tauri::State;
use uuid::Uuid;
use chrono::Utc;

#[tauri::command]
pub fn spawn_agent(
    db: State<'_, DbState>,
    name: String,
    template_json: String,
    sprite_key: Option<String>,
) -> Result<Agent, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let sprite = sprite_key.unwrap_or_else(|| "agent_default".into());

    conn.execute(
        "INSERT INTO agents (id, name, template_json, sprite_key, created_at, color, personality, bore_interval_secs, tile_x, tile_y, journey_log_path)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![id, name, template_json, sprite, now, "#60a5fa", "", 30, 1, 1, ""],
    )
    .map_err(|e| e.to_string())?;

    Ok(Agent {
        id,
        name,
        template_json,
        sprite_key: sprite,
        sleep_debt: 0.0,
        mood_state: 5,
        void_philosophy: None,
        is_scribe: false,
        world_x: 64.0,
        world_y: 64.0,
        created_at: now,
        last_void_entry: None,
        color: "#60a5fa".into(),
        personality: String::new(),
        bore_interval_secs: 30,
        tile_x: 1,
        tile_y: 1,
        journey_log_path: String::new(),
        last_activity_ts: 0,
    })
}

#[tauri::command]
pub fn get_agents(db: State<'_, DbState>) -> Result<Vec<Agent>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, name, template_json, sprite_key, sleep_debt, mood_state,
                    void_philosophy, is_scribe, world_x, world_y, created_at, last_void_entry,
                    color, personality, bore_interval_secs, tile_x, tile_y, journey_log_path, last_activity_ts
             FROM agents",
        )
        .map_err(|e| e.to_string())?;

    let agents = stmt
        .query_map([], |row| {
            Ok(Agent {
                id: row.get(0)?,
                name: row.get(1)?,
                template_json: row.get(2)?,
                sprite_key: row.get(3)?,
                sleep_debt: row.get(4)?,
                mood_state: row.get(5)?,
                void_philosophy: row.get(6)?,
                is_scribe: row.get::<_, i64>(7)? != 0,
                world_x: row.get(8)?,
                world_y: row.get(9)?,
                created_at: row.get(10)?,
                last_void_entry: row.get(11)?,
                color: row.get(12)?,
                personality: row.get(13)?,
                bore_interval_secs: row.get(14)?,
                tile_x: row.get(15)?,
                tile_y: row.get(16)?,
                journey_log_path: row.get(17)?,
                last_activity_ts: row.get(18)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(agents)
}

#[tauri::command]
pub fn update_agent_state(
    db: State<'_, DbState>,
    id: String,
    patch: AgentPatch,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;

    let exists: bool = conn
        .query_row("SELECT 1 FROM agents WHERE id = ?1", params![id], |_| Ok(true))
        .unwrap_or(false);
    if !exists {
        return Err(format!("agent {id} not found"));
    }

    if let Some(debt) = patch.sleep_debt {
        conn.execute("UPDATE agents SET sleep_debt = ?1 WHERE id = ?2", params![debt, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(mood) = patch.mood_state {
        conn.execute("UPDATE agents SET mood_state = ?1 WHERE id = ?2", params![mood, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(vp) = patch.void_philosophy {
        conn.execute("UPDATE agents SET void_philosophy = ?1 WHERE id = ?2", params![vp, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(x) = patch.world_x {
        conn.execute("UPDATE agents SET world_x = ?1 WHERE id = ?2", params![x, id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(y) = patch.world_y {
        conn.execute("UPDATE agents SET world_y = ?1 WHERE id = ?2", params![y, id])
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use rusqlite::Connection;

    fn test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        db::run_migrations(&conn).unwrap();
        conn
    }

    #[test]
    fn test_agent_roundtrip_with_phase2_fields() {
        let conn = test_db();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO agents (id, name, template_json, sprite_key, created_at, color, personality, bore_interval_secs, tile_x, tile_y, journey_log_path)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![id, "Luke", "{}", "luke", now, "#f59e0b", "Curious", 45, 3, 4, "/tmp/j.log"],
        ).unwrap();

        let (color, tile_x, tile_y, interval): (String, i32, i32, i64) = conn
            .query_row(
                "SELECT color, tile_x, tile_y, bore_interval_secs FROM agents WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap();

        assert_eq!(color, "#f59e0b");
        assert_eq!(tile_x, 3);
        assert_eq!(tile_y, 4);
        assert_eq!(interval, 45);
    }
}
