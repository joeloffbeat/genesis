// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

pub mod commands;
pub mod config;
pub mod db;
pub mod models;
pub mod notification;
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
            commands::report::generate_morning_report,
            commands::report::get_reports,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
