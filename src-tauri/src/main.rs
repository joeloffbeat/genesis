#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bore;
mod commands;
mod config;
mod db;
mod mcp;
mod models;
mod notification;
mod world;

use std::sync::Arc;

use db::DbState;
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Load config
            let cfg = config::load();

            // Open database in app data dir
            let data_dir = app.path().app_data_dir().expect("no app data dir");
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("genesis.db");
            let conn = db::open(db_path.to_str().expect("app data path is not valid UTF-8")).expect("failed to open DB");
            db::run_migrations(&conn).expect("migration failed");

            // Seed Luke on first run
            let agent_count: i64 = conn
                .query_row("SELECT COUNT(*) FROM agents", [], |r| r.get(0))
                .unwrap_or(0);

            if agent_count == 0 {
                let luke_json = include_str!("../../assets/luke_template.json");
                let id = uuid::Uuid::new_v4().to_string();
                let now = chrono::Utc::now().to_rfc3339();
                conn.execute(
                    "INSERT INTO agents (id, name, template_json, sprite_key, created_at)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![id, "Luke Skywalker", luke_json, "luke", now],
                ).expect("failed to seed Luke");
            }

            // Close any void event left open by a prior unclean exit
            if let Some(void_event) = commands::void::close_open_void(&conn) {
                eprintln!("[genesis] Resumed from void: {} secs", void_event.duration_secs.unwrap_or(0));
            }

            app.manage(DbState(Arc::new(Mutex::new(conn))));
            app.manage(cfg);

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let state = window.state::<DbState>();
                if let Ok(conn) = state.0.lock() {
                    commands::void::record_void_entry_sync(&conn);
                };
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::agent::spawn_agent,
            commands::agent::get_agents,
            commands::agent::update_agent_state,
            commands::task::assign_task,
            commands::task::get_tasks,
            commands::task::complete_task,
            commands::report::generate_morning_report,
            commands::report::get_reports,
            commands::void::record_void_entry,
            commands::void::record_void_exit,
            commands::void::get_last_void,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run();
}
