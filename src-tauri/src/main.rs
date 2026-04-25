#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bore;
mod commands;
mod config;
mod db;
mod mcp;
mod models;
mod notification;
mod world;

use commands::god::{BoreWakers, GodSenders, WorldStateHandle};
use db::DbState;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tauri::Manager;
use tokio::sync::watch;
use world::{AgentState, WorldState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let cfg = config::load();
            let ollama_url = cfg.ollama_url.clone();
            let model = cfg.ollama_model.clone();

            let data_dir = app.path().app_data_dir().expect("no app data dir");
            std::fs::create_dir_all(&data_dir)?;
            let db_path = data_dir.join("genesis.db");
            let conn = db::open(db_path.to_str().expect("app data path is not valid UTF-8"))
                .expect("failed to open DB");
            db::run_migrations(&conn).expect("migration failed");

            let agent_count: i64 = conn
                .query_row("SELECT COUNT(*) FROM agents", [], |r| r.get(0))
                .unwrap_or(0);

            if agent_count == 0 {
                let luke_json = include_str!("../../assets/luke_template.json");
                let id = uuid::Uuid::new_v4().to_string();
                let now = chrono::Utc::now().to_rfc3339();
                let log_path = data_dir.join("agents").join(&id).join("journey.log");
                let log_path_str = log_path.to_str().unwrap_or("").to_string();
                conn.execute(
                    "INSERT INTO agents (id, name, template_json, sprite_key, created_at, color, personality, bore_interval_secs, tile_x, tile_y, journey_log_path)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    rusqlite::params![
                        id, "Luke Skywalker", luke_json, "luke", now,
                        "#f59e0b", "Curious and introspective. Loves exploring.", 30, 1, 1, log_path_str
                    ],
                ).expect("failed to seed Luke");
            }

            // Fix any agents with empty journey_log_path
            let data_dir_str = data_dir.to_str().unwrap_or("").to_string();
            let agents_needing_log: Vec<(String,)> = conn
                .prepare("SELECT id FROM agents WHERE journey_log_path = ''")
                .unwrap()
                .query_map([], |r| Ok((r.get::<_, String>(0)?,)))
                .unwrap()
                .filter_map(|r| r.ok())
                .collect();
            for (id,) in &agents_needing_log {
                let path = format!("{}/agents/{}/journey.log", data_dir_str, id);
                let _ = conn.execute(
                    "UPDATE agents SET journey_log_path = ?1 WHERE id = ?2",
                    rusqlite::params![path, id],
                );
            }

            if let Some(void_event) = commands::void::close_open_void(&conn) {
                eprintln!("[genesis] Resumed from void: {} secs", void_event.duration_secs.unwrap_or(0));
            }

            let db_arc = Arc::new(Mutex::new(conn));
            let mut ws = WorldState::new();
            {
                let conn = db_arc.lock().unwrap();
                let agents: Vec<AgentState> = conn
                    .prepare("SELECT id, name, tile_x, tile_y FROM agents")
                    .unwrap()
                    .query_map([], |r| Ok(AgentState {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        tile_x: r.get(2)?,
                        tile_y: r.get(3)?,
                        last_say: None,
                    }))
                    .unwrap()
                    .filter_map(|r| r.ok())
                    .collect();
                for a in agents {
                    ws.agents.insert(a.id.clone(), a);
                }
            }

            let world_state: WorldStateHandle = Arc::new(tokio::sync::Mutex::new(ws));
            let bore_wakers: BoreWakers = Arc::new(Mutex::new(HashMap::new()));
            let god_senders: GodSenders = Arc::new(Mutex::new(HashMap::new()));

            {
                let conn = db_arc.lock().unwrap();
                let agents: Vec<(String, String, String, i64, String)> = conn
                    .prepare("SELECT id, name, personality, bore_interval_secs, journey_log_path FROM agents")
                    .unwrap()
                    .query_map([], |r| Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, String>(4)?,
                    )))
                    .unwrap()
                    .filter_map(|r| r.ok())
                    .collect();

                for (id, name, personality, bore_secs, log_path) in agents {
                    let (wake_tx, wake_rx) = watch::channel(());
                    let (god_tx, god_rx) = watch::channel::<Option<String>>(None);

                    bore_wakers.lock().unwrap().insert(id.clone(), wake_tx);
                    god_senders.lock().unwrap().insert(id.clone(), god_tx);

                    let config = bore::AgentBoreConfig {
                        agent_id: id,
                        name,
                        personality,
                        bore_interval_secs: bore_secs as u64,
                        journey_log_path: log_path,
                        ollama_url: ollama_url.clone(),
                        model: model.clone(),
                    };

                    let world_clone = world_state.clone();
                    let db_clone = db_arc.clone();
                    let handle_clone = app.handle().clone();

                    tauri::async_runtime::spawn(async move {
                        bore::run_bore_loop(config, world_clone, handle_clone, db_clone, wake_rx, god_rx).await;
                    });
                }
            }

            app.manage(DbState(db_arc));
            app.manage(world_state);
            app.manage(bore_wakers);
            app.manage(god_senders);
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
            commands::god::send_god_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn main() {
    run();
}
