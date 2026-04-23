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
        "INSERT INTO agents (id, name, template_json, sprite_key, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, name, template_json, sprite, now],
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
    })
}

#[tauri::command]
pub fn get_agents(db: State<'_, DbState>) -> Result<Vec<Agent>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, name, template_json, sprite_key, sleep_debt, mood_state,
                    void_philosophy, is_scribe, world_x, world_y, created_at, last_void_entry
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
    fn test_agent_roundtrip() {
        let conn = test_db();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO agents (id, name, template_json, sprite_key, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, "Luke", "{}", "luke", now],
        ).unwrap();

        let name: String = conn
            .query_row("SELECT name FROM agents WHERE id = ?1", params![id], |r| r.get(0))
            .unwrap();
        assert_eq!(name, "Luke");
    }
}
