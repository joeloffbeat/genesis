use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{watch, Mutex};
use tauri::State;

use crate::world::WorldState;

pub type WorldStateHandle = Arc<Mutex<WorldState>>;
pub type BoreWakers = Arc<std::sync::Mutex<HashMap<String, watch::Sender<()>>>>;
pub type GodSenders = Arc<std::sync::Mutex<HashMap<String, watch::Sender<Option<String>>>>>;

#[tauri::command]
pub async fn send_god_command(
    agent_id: Option<String>,
    message: String,
    world: State<'_, WorldStateHandle>,
    bore_wakers: State<'_, BoreWakers>,
    god_senders: State<'_, GodSenders>,
) -> Result<(), String> {
    let ids: Vec<String> = match agent_id {
        Some(id) => vec![id],
        None => {
            let w = world.lock().await;
            w.agents.keys().cloned().collect()
        }
    };

    for id in &ids {
        if let Ok(senders) = god_senders.lock() {
            if let Some(tx) = senders.get(id) {
                let _ = tx.send(Some(message.clone()));
            }
        }
        if let Ok(wakers) = bore_wakers.lock() {
            if let Some(tx) = wakers.get(id) {
                let _ = tx.send(());
            }
        }
    }

    Ok(())
}
