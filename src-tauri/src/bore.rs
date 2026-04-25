use serde_json::{json, Value};
use std::io::Write;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::{watch, Mutex};

use crate::mcp::tools::{dispatch_tool, get_tool_schemas, ToolContext};
use crate::world::WorldState;

const MAX_TOOL_ROUNDS: u32 = 5;

pub struct AgentBoreConfig {
    pub agent_id: String,
    pub name: String,
    pub personality: String,
    pub bore_interval_secs: u64,
    pub journey_log_path: String,
    pub ollama_url: String,
    pub model: String,
}

pub fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn log_event(path: &str, event: Value) {
    if path.is_empty() {
        return;
    }
    if let Some(parent) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}", event);
    }
}

pub fn read_last_n_lines(path: &str, n: usize) -> String {
    let content = std::fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join("\n")
}

pub async fn run_bore_loop(
    config: AgentBoreConfig,
    world: Arc<Mutex<WorldState>>,
    app_handle: tauri::AppHandle,
    db: Arc<std::sync::Mutex<rusqlite::Connection>>,
    wake_rx: watch::Receiver<()>,
    god_rx: watch::Receiver<Option<String>>,
) {
    use tauri::Emitter;

    let (suppress_tx, mut suppress_rx) = watch::channel::<Option<u32>>(None);
    let mut suppress_until: Option<u64> = None;
    let mut wake_rx = wake_rx;
    let mut god_rx = god_rx;

    loop {
        let now = now_ts();

        if suppress_rx.has_changed().unwrap_or(false) {
            if let Some(secs) = *suppress_rx.borrow_and_update() {
                suppress_until = Some(now + secs as u64);
            }
        }
        if let Some(until) = suppress_until {
            if now < until {
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                continue;
            }
            suppress_until = None;
        }

        let god_message = if god_rx.has_changed().unwrap_or(false) {
            god_rx.borrow_and_update().clone()
        } else {
            None
        };

        let reason = if god_message.is_some() { "god" } else { "timer" };

        log_event(&config.journey_log_path, json!({
            "ts": now,
            "event": if god_message.is_some() { "god_command_trigger" } else { "bore_trigger" },
            "reason": reason
        }));

        let _ = app_handle.emit("bore_triggered", json!({
            "id": config.agent_id,
            "reason": reason
        }));

        let (tile_x, tile_y) = {
            let w = world.lock().await;
            w.agents.get(&config.agent_id)
                .map(|a| (a.tile_x, a.tile_y))
                .unwrap_or((1, 1))
        };

        let last_journal = read_last_n_lines(&config.journey_log_path, 20);

        let mut system_prompt = format!(
            "You are {}. {}\nYou are in a world at tile ({}, {}).\n\nRecent memory:\n{}\n\nDecide what to do next. You may explore, socialise with nearby agents, think quietly, or act on your task. Use the available tools.",
            config.name, config.personality, tile_x, tile_y, last_journal
        );

        if let Some(ref msg) = god_message {
            system_prompt.push_str(&format!("\n\nGod says: {}", msg));
            log_event(&config.journey_log_path, json!({
                "ts": now,
                "event": "god_command",
                "message": msg
            }));
        }

        let tool_ctx = ToolContext {
            agent_id: config.agent_id.clone(),
            world: world.clone(),
            app_handle: app_handle.clone(),
            idle_suppress_tx: suppress_tx.clone(),
        };

        let _ = run_ollama_tool_loop(
            &config.ollama_url,
            &config.model,
            &system_prompt,
            &tool_ctx,
            &config.journey_log_path,
        ).await;

        let activity_ts = now_ts() as i64;
        let agent_id = config.agent_id.clone();
        let db_clone = db.clone();
        let _ = tokio::task::spawn_blocking(move || {
            if let Ok(conn) = db_clone.lock() {
                let _ = conn.execute(
                    "UPDATE agents SET last_activity_ts = ?1 WHERE id = ?2",
                    rusqlite::params![activity_ts, agent_id],
                );
            }
        }).await;

        tokio::select! {
            _ = tokio::time::sleep(tokio::time::Duration::from_secs(config.bore_interval_secs)) => {}
            _ = wake_rx.changed() => {}
        }
    }
}

async fn run_ollama_tool_loop(
    ollama_url: &str,
    model: &str,
    system_prompt: &str,
    ctx: &ToolContext,
    log_path: &str,
) -> Result<(), String> {
    let client = reqwest::Client::new();
    let tools = get_tool_schemas();

    let mut messages: Vec<Value> = vec![
        json!({ "role": "system", "content": system_prompt })
    ];

    for _ in 0..MAX_TOOL_ROUNDS {
        let body = json!({
            "model": model,
            "messages": messages,
            "tools": tools,
            "stream": false,
        });

        let resp = client
            .post(format!("{}/api/chat", ollama_url))
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?
            .json::<Value>()
            .await
            .map_err(|e| e.to_string())?;

        let message = resp["message"].clone();
        messages.push(message.clone());

        let tool_calls = match message["tool_calls"].as_array() {
            Some(tc) if !tc.is_empty() => tc.clone(),
            _ => break,
        };

        for call in &tool_calls {
            let name = call["function"]["name"].as_str().unwrap_or("");
            let args = &call["function"]["arguments"];

            log_event(log_path, json!({
                "ts": now_ts(),
                "event": "tool_call",
                "tool": name,
                "args": args,
            }));

            let result = dispatch_tool(name, args, ctx).await
                .unwrap_or_else(|e| json!({ "error": e }));

            messages.push(json!({
                "role": "tool",
                "content": result.to_string(),
            }));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_log_event_creates_file_and_appends() {
        let tmp = NamedTempFile::new().unwrap();
        let path = tmp.path().to_str().unwrap();

        log_event(path, json!({ "event": "test1" }));
        log_event(path, json!({ "event": "test2" }));

        let content = std::fs::read_to_string(path).unwrap();
        assert!(content.contains("test1"));
        assert!(content.contains("test2"));
        assert_eq!(content.lines().count(), 2);
    }

    #[test]
    fn test_read_last_n_lines_empty_file() {
        let tmp = NamedTempFile::new().unwrap();
        let result = read_last_n_lines(tmp.path().to_str().unwrap(), 20);
        assert_eq!(result, "");
    }

    #[test]
    fn test_read_last_n_lines_returns_tail() {
        let tmp = NamedTempFile::new().unwrap();
        let path = tmp.path().to_str().unwrap();

        for i in 0..30 {
            log_event(path, json!({ "i": i }));
        }

        let result = read_last_n_lines(path, 20);
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 20);
    }

    #[test]
    fn test_read_last_n_lines_nonexistent_file() {
        let result = read_last_n_lines("/tmp/does_not_exist_genesis_test.log", 20);
        assert_eq!(result, "");
    }
}
