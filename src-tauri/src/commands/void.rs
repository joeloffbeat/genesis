use crate::db::DbState;
use crate::models::void_event::VoidEvent;
use rusqlite::params;
use tauri::{Emitter, State};
use uuid::Uuid;
use chrono::Utc;

#[tauri::command]
pub fn record_void_entry(app: tauri::AppHandle, db: State<'_, DbState>) -> Result<VoidEvent, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    // All agents enter the Void simultaneously when the app closes.
    conn.execute("UPDATE agents SET last_void_entry = ?1", params![now])
        .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO void_events (id, entered_at) VALUES (?1, ?2)",
        params![id, now],
    )
    .map_err(|e| e.to_string())?;

    let void_event = VoidEvent { id, entered_at: now, exited_at: None, duration_secs: None };
    app.emit("void_entered", &void_event).ok();
    Ok(void_event)
}

#[tauri::command]
pub fn record_void_exit(app: tauri::AppHandle, db: State<'_, DbState>) -> Result<Option<VoidEvent>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let now = Utc::now().to_rfc3339();

    let result: rusqlite::Result<(String, String)> = conn.query_row(
        "SELECT id, entered_at FROM void_events WHERE exited_at IS NULL ORDER BY entered_at DESC LIMIT 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    );

    match result {
        Ok((id, entered_at)) => {
            let entered = chrono::DateTime::parse_from_rfc3339(&entered_at)
                .map_err(|e| e.to_string())?;
            let exited = chrono::DateTime::parse_from_rfc3339(&now)
                .map_err(|e| e.to_string())?;
            let duration_secs = (exited - entered).num_seconds();

            conn.execute(
                "UPDATE void_events SET exited_at = ?1, duration_secs = ?2 WHERE id = ?3",
                params![now, duration_secs, id],
            )
            .map_err(|e| e.to_string())?;

            let event = VoidEvent {
                id,
                entered_at,
                exited_at: Some(now),
                duration_secs: Some(duration_secs),
            };
            app.emit("void_exited", &event).ok();
            Ok(Some(event))
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn get_last_void(db: State<'_, DbState>) -> Result<Option<VoidEvent>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let result: rusqlite::Result<VoidEvent> = conn.query_row(
        "SELECT id, entered_at, exited_at, duration_secs FROM void_events
         ORDER BY entered_at DESC LIMIT 1",
        [],
        |row| Ok(VoidEvent {
            id: row.get(0)?,
            entered_at: row.get(1)?,
            exited_at: row.get(2)?,
            duration_secs: row.get(3)?,
        }),
    );
    Ok(result.ok())
}

/// Called from main.rs setup to close any void event left open by a prior unclean exit.
pub fn close_open_void(conn: &rusqlite::Connection) -> Option<VoidEvent> {
    let now = chrono::Utc::now().to_rfc3339();
    let result: rusqlite::Result<(String, String)> = conn.query_row(
        "SELECT id, entered_at FROM void_events WHERE exited_at IS NULL ORDER BY entered_at DESC LIMIT 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    );
    match result {
        Ok((id, entered_at)) => {
            let entered = chrono::DateTime::parse_from_rfc3339(&entered_at).ok()?;
            let exited = chrono::DateTime::parse_from_rfc3339(&now).ok()?;
            let duration_secs = (exited - entered).num_seconds();
            conn.execute(
                "UPDATE void_events SET exited_at = ?1, duration_secs = ?2 WHERE id = ?3",
                params![now, duration_secs, id],
            ).ok()?;
            Some(VoidEvent { id, entered_at, exited_at: Some(now), duration_secs: Some(duration_secs) })
        }
        Err(_) => None,
    }
}

pub fn record_void_entry_sync(conn: &rusqlite::Connection) {
    let now = chrono::Utc::now().timestamp();
    let _ = conn.execute(
        "UPDATE agents SET last_void_entry = ?1",
        rusqlite::params![now],
    );
    let _ = conn.execute(
        "INSERT INTO void_events (id, entered_at) VALUES (?1, ?2)",
        rusqlite::params![uuid::Uuid::new_v4().to_string(), now],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use rusqlite::Connection;

    fn test_conn() -> Connection {
        let c = Connection::open_in_memory().unwrap();
        db::run_migrations(&c).unwrap();
        c
    }

    #[test]
    fn test_void_duration_computed() {
        let conn = test_conn();
        let id = Uuid::new_v4().to_string();
        let entered = "2026-04-23T00:00:00+00:00";
        conn.execute(
            "INSERT INTO void_events (id, entered_at) VALUES (?1, ?2)",
            params![id, entered],
        ).unwrap();
        let exited = "2026-04-23T08:00:00+00:00";
        let entered_dt = chrono::DateTime::parse_from_rfc3339(entered).unwrap();
        let exited_dt = chrono::DateTime::parse_from_rfc3339(exited).unwrap();
        let duration = (exited_dt - entered_dt).num_seconds();
        assert_eq!(duration, 28800);
    }
}
