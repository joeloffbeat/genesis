#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod db;
mod models;
mod notification;

use db::DbState;
use std::sync::Mutex;
use tauri::{Emitter, Manager};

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
            let conn = db::open(db_path.to_str().unwrap()).expect("failed to open DB");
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

            app.manage(DbState(Mutex::new(conn)));
            app.manage(cfg);

            // Check for open void event on startup (app was closed without clean exit)
            let db_state = app.state::<DbState>();
            let result = commands::void::record_void_exit(db_state);
            if let Ok(Some(void_event)) = result {
                println!("Void exited: {} secs", void_event.duration_secs.unwrap_or(0));
            }

            Ok(())
        })
        .on_window_event(|_window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                // Void entry is handled by JS calling record_void_entry before window closes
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
