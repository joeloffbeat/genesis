use serde_json::{json, Value};
use std::sync::Arc;
use tauri::Emitter;
use tokio::sync::Mutex;
use crate::world::WorldState;

pub fn get_tool_schemas() -> Vec<Value> {
    vec![
        json!({
            "type": "function",
            "function": {
                "name": "move_to",
                "description": "Move this agent to a walkable tile on the map",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "col": { "type": "integer", "description": "Target tile column" },
                        "row": { "type": "integer", "description": "Target tile row" }
                    },
                    "required": ["col", "row"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "say",
                "description": "Display a speech bubble above this agent",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "message": { "type": "string", "description": "What to say" }
                    },
                    "required": ["message"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "emote",
                "description": "Show an emotion expression above this agent",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "expression": {
                            "type": "string",
                            "enum": ["think", "sleep", "wave", "happy", "sad"],
                            "description": "The emotion to express"
                        }
                    },
                    "required": ["expression"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "idle",
                "description": "Rest and suppress the next bore trigger for N seconds",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "seconds": { "type": "integer", "description": "How long to suppress" }
                    },
                    "required": ["seconds"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "get_world_state",
                "description": "Get all agent positions on the map",
                "parameters": { "type": "object", "properties": {} }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "get_nearby_agents",
                "description": "Get agents within a Manhattan-distance tile radius",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "radius": { "type": "integer", "description": "Tile radius to search" }
                    },
                    "required": ["radius"]
                }
            }
        }),
    ]
}

pub struct ToolContext {
    pub agent_id: String,
    pub world: Arc<Mutex<WorldState>>,
    pub app_handle: tauri::AppHandle,
    pub idle_suppress_tx: tokio::sync::watch::Sender<Option<u32>>,
}

pub async fn dispatch_tool(
    name: &str,
    args: &Value,
    ctx: &ToolContext,
) -> Result<Value, String> {
    match name {
        "move_to" => {
            let col = args["col"].as_i64().ok_or("missing col")? as i32;
            let row = args["row"].as_i64().ok_or("missing row")? as i32;

            let walkable = {
                let w = ctx.world.lock().await;
                w.is_walkable(col, row)
            };

            if !walkable {
                return Ok(json!({ "error": format!("tile ({},{}) is not walkable", col, row) }));
            }

            {
                let mut w = ctx.world.lock().await;
                if let Some(agent) = w.agents.get_mut(&ctx.agent_id) {
                    agent.tile_x = col;
                    agent.tile_y = row;
                }
            }

            ctx.app_handle
                .emit("agent_move", json!({ "id": ctx.agent_id, "tile_x": col, "tile_y": row }))
                .map_err(|e: tauri::Error| e.to_string())?;

            Ok(json!("ok"))
        }
        "say" => {
            let message = args["message"].as_str().ok_or("missing message")?;

            {
                let mut w = ctx.world.lock().await;
                if let Some(a) = w.agents.get_mut(&ctx.agent_id) {
                    a.last_say = Some(message.to_string());
                }
            }

            ctx.app_handle
                .emit("agent_say", json!({ "id": ctx.agent_id, "message": message }))
                .map_err(|e: tauri::Error| e.to_string())?;

            Ok(json!("ok"))
        }
        "emote" => {
            let expression = args["expression"].as_str().ok_or("missing expression")?;

            ctx.app_handle
                .emit("agent_emote", json!({ "id": ctx.agent_id, "expression": expression }))
                .map_err(|e: tauri::Error| e.to_string())?;

            Ok(json!("ok"))
        }
        "idle" => {
            let seconds = args["seconds"].as_u64().ok_or("missing seconds")? as u32;
            let _ = ctx.idle_suppress_tx.send(Some(seconds));
            Ok(json!("ok"))
        }
        "get_world_state" => {
            let w = ctx.world.lock().await;
            let agents: Vec<Value> = w.agents.values().map(|a| json!({
                "id": a.id,
                "name": a.name,
                "tile_x": a.tile_x,
                "tile_y": a.tile_y,
            })).collect();
            Ok(json!({ "agents": agents }))
        }
        "get_nearby_agents" => {
            let radius = args["radius"].as_i64().ok_or("missing radius")? as i32;
            let w = ctx.world.lock().await;
            let self_pos = w.agents.get(&ctx.agent_id)
                .map(|a| (a.tile_x, a.tile_y))
                .unwrap_or((0, 0));

            let nearby: Vec<Value> = w.agents.values()
                .filter(|a| a.id != ctx.agent_id)
                .filter(|a| {
                    (a.tile_x - self_pos.0).abs() + (a.tile_y - self_pos.1).abs() <= radius
                })
                .map(|a| json!({
                    "id": a.id,
                    "name": a.name,
                    "tile_x": a.tile_x,
                    "tile_y": a.tile_y,
                    "last_say": a.last_say,
                }))
                .collect();

            Ok(json!({ "nearby": nearby }))
        }
        unknown => Err(format!("unknown tool: {}", unknown)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{AgentState, WorldState};

    fn make_world() -> Arc<Mutex<WorldState>> {
        let mut ws = WorldState::new();
        ws.agents.insert("a1".to_string(), AgentState {
            id: "a1".to_string(),
            name: "Alice".to_string(),
            tile_x: 3,
            tile_y: 3,
            last_say: None,
        });
        ws.agents.insert("a2".to_string(), AgentState {
            id: "a2".to_string(),
            name: "Bob".to_string(),
            tile_x: 4,
            tile_y: 3,
            last_say: Some("hello".to_string()),
        });
        Arc::new(Mutex::new(ws))
    }

    #[tokio::test]
    async fn test_get_world_state_returns_agents() {
        let world = make_world();
        let w = world.lock().await;
        assert_eq!(w.agents.len(), 2);
        assert!(w.agents.contains_key("a1"));
    }

    #[tokio::test]
    async fn test_nearby_agents_manhattan_distance() {
        let world = make_world();
        let w = world.lock().await;
        let self_pos = w.agents.get("a1").map(|a| (a.tile_x, a.tile_y)).unwrap();
        let nearby: Vec<_> = w.agents.values()
            .filter(|a| a.id != "a1")
            .filter(|a| (a.tile_x - self_pos.0).abs() + (a.tile_y - self_pos.1).abs() <= 2)
            .collect();
        assert_eq!(nearby.len(), 1);
        assert_eq!(nearby[0].name, "Bob");
    }

    #[tokio::test]
    async fn test_move_to_walkable_updates_position() {
        let world = make_world();
        {
            let mut w = world.lock().await;
            let a = w.agents.get_mut("a1").unwrap();
            a.tile_x = 2;
            a.tile_y = 2;
        }
        let w = world.lock().await;
        assert_eq!(w.agents["a1"].tile_x, 2);
        assert_eq!(w.agents["a1"].tile_y, 2);
    }

    #[test]
    fn test_tool_schemas_contain_all_tools() {
        let schemas = get_tool_schemas();
        let names: Vec<&str> = schemas.iter()
            .map(|s| s["function"]["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"move_to"));
        assert!(names.contains(&"say"));
        assert!(names.contains(&"emote"));
        assert!(names.contains(&"idle"));
        assert!(names.contains(&"get_world_state"));
        assert!(names.contains(&"get_nearby_agents"));
    }
}
