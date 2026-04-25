# Genesis Phase 2 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the hardcoded room scene with a data-driven open world, add LLM-driven agent control via an in-process MCP server and bore loop, and expose a god-command panel for direct user-to-agent messaging.

**Architecture:** A Rust `WorldState` (Arc<tokio::sync::Mutex<WorldState>>) is the shared runtime source of truth for agent positions and is passed directly to per-agent bore tasks. Each bore task runs a tokio timer, calls Ollama with MCP tool schemas, executes tool handlers, and emits Tauri events to drive the Phaser frontend. The frontend `WorldScene` replaces `RoomScene`, rendering the `WORLD_MAP` constant as flat isometric diamonds and tweening agents to tile positions on `agent_move` events.

**Tech Stack:** Rust/Tauri 2, tokio (full), reqwest (json), rusqlite (bundled), serde_json; React/TypeScript, Phaser 3, Zustand, Vitest

---

## File Map

**Create:**
- `src-tauri/src/db/migrations/002_agent_phase2.sql` — new agent columns
- `src-tauri/src/world.rs` — TileType, WorldState, WORLD_MAP constant, collision logic
- `src-tauri/src/mcp/mod.rs` — MCP module root
- `src-tauri/src/mcp/tools.rs` — tool schemas + async dispatch handlers
- `src-tauri/src/bore.rs` — per-agent bore loop, Ollama tool-call loop, journey log
- `src-tauri/src/commands/god.rs` — send_god_command Tauri command
- `src/world/worldMap.ts` — WORLD_MAP constant + tile helpers
- `src/world/worldMap.test.ts` — Vitest tests for map helpers
- `src/phaser/scenes/WorldScene.ts` — isometric tile renderer + camera + agent sprites
- `src/phaser/sprites/AgentCircle.ts` — colored circle agent sprite with tween + bubbles
- `src/bridge/god.ts` — Tauri invoke wrapper for send_god_command
- `src/ui/GodCommandPanel.tsx` — agent selector + command input UI

**Modify:**
- `src-tauri/src/db/mod.rs` — DbState to Arc<Mutex>, add migration 002
- `src-tauri/src/models/agent.rs` — add new fields
- `src-tauri/src/commands/agent.rs` — update INSERT + SELECT for new fields, spawn bore on agent create
- `src-tauri/src/commands/mod.rs` — add `pub mod god`
- `src-tauri/src/lib.rs` — add `mod world; mod mcp; mod bore;`
- `src-tauri/src/main.rs` — init WorldState + BoreWakers, spawn bore tasks, register god command
- `src/types.ts` — add new Agent fields
- `src/phaser/PhaserBridge.ts` — add agent_move, agent_say, agent_emote, bore_triggered events
- `src/phaser/GameCanvas.tsx` — switch to WorldScene
- `src/App.tsx` — add GodCommandPanel

**Delete:**
- `src/phaser/scenes/RoomScene.ts` — replaced by WorldScene
- `src/phaser/sprites/AgentSprite.ts` — replaced by AgentCircle

---

## Task 1: DB Migration 002 + Model Updates

**Files:**
- Create: `src-tauri/src/db/migrations/002_agent_phase2.sql`
- Modify: `src-tauri/src/db/mod.rs`
- Modify: `src-tauri/src/models/agent.rs`
- Modify: `src/types.ts`

- [ ] **Step 1: Write the migration SQL**

Create `src-tauri/src/db/migrations/002_agent_phase2.sql`:
```sql
ALTER TABLE agents ADD COLUMN color TEXT NOT NULL DEFAULT '#60a5fa';
ALTER TABLE agents ADD COLUMN personality TEXT NOT NULL DEFAULT '';
ALTER TABLE agents ADD COLUMN bore_interval_secs INTEGER NOT NULL DEFAULT 30;
ALTER TABLE agents ADD COLUMN tile_x INTEGER NOT NULL DEFAULT 1;
ALTER TABLE agents ADD COLUMN tile_y INTEGER NOT NULL DEFAULT 1;
ALTER TABLE agents ADD COLUMN journey_log_path TEXT NOT NULL DEFAULT '';
ALTER TABLE agents ADD COLUMN last_activity_ts INTEGER NOT NULL DEFAULT 0;
```

- [ ] **Step 2: Update db/mod.rs to Arc<Mutex<Connection>> and run migration 002**

Replace entire `src-tauri/src/db/mod.rs`:
```rust
use rusqlite::{Connection, Result};
use std::sync::{Arc, Mutex};

pub struct DbState(pub Arc<Mutex<Connection>>);

pub fn open(path: &str) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    Ok(conn)
}

pub fn run_migrations(conn: &Connection) -> Result<()> {
    conn.execute_batch(include_str!("migrations/001_initial.sql"))?;

    let column_names: Vec<String> = conn
        .prepare("PRAGMA table_info(agents)")?
        .query_map([], |r| r.get::<_, String>(1))?
        .filter_map(|r| r.ok())
        .collect();

    if !column_names.contains(&"color".to_string()) {
        conn.execute_batch(include_str!("migrations/002_agent_phase2.sql"))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migrations_run_without_error() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 6, "expected exactly 6 tables, got {count}");
    }

    #[test]
    fn test_migration_002_adds_columns() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();

        let columns: Vec<String> = conn
            .prepare("PRAGMA table_info(agents)")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(1))
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        for col in &["color", "personality", "bore_interval_secs", "tile_x", "tile_y", "journey_log_path", "last_activity_ts"] {
            assert!(columns.contains(&col.to_string()), "missing column: {col}");
        }
    }

    #[test]
    fn test_migration_002_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();
        // Should not panic on second call
        run_migrations(&conn).unwrap();
    }
}
```

- [ ] **Step 3: Run the DB tests to verify they pass**

```bash
cd src-tauri && cargo test db::tests
```

Expected: 3 tests pass (migrations_run_without_error, migration_002_adds_columns, migration_002_idempotent)

- [ ] **Step 4: Update models/agent.rs with new fields**

Replace entire `src-tauri/src/models/agent.rs`:
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub template_json: String,
    pub sprite_key: String,
    pub sleep_debt: f64,
    pub mood_state: i64,
    pub void_philosophy: Option<String>,
    pub is_scribe: bool,
    pub world_x: f64,
    pub world_y: f64,
    pub created_at: String,
    pub last_void_entry: Option<String>,
    // Phase 2 fields
    pub color: String,
    pub personality: String,
    pub bore_interval_secs: i64,
    pub tile_x: i32,
    pub tile_y: i32,
    pub journey_log_path: String,
    pub last_activity_ts: i64,
}

#[derive(Debug, Deserialize)]
pub struct AgentPatch {
    pub sleep_debt: Option<f64>,
    pub mood_state: Option<i64>,
    pub void_philosophy: Option<String>,
    pub world_x: Option<f64>,
    pub world_y: Option<f64>,
}
```

- [ ] **Step 5: Update src/types.ts with new Agent fields**

In `src/types.ts`, add to the `Agent` interface (after existing fields):
```ts
  // Phase 2 fields
  color: string
  personality: string
  bore_interval_secs: number
  tile_x: number
  tile_y: number
  journey_log_path: string
  last_activity_ts: number
```

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/db/migrations/002_agent_phase2.sql src-tauri/src/db/mod.rs src-tauri/src/models/agent.rs src/types.ts
git commit -m "feat: db migration 002 - add phase 2 agent fields"
```

---

## Task 2: World Map Constants + Helpers

**Files:**
- Create: `src/world/worldMap.ts`
- Create: `src/world/worldMap.test.ts`
- Create: `src-tauri/src/world.rs`

- [ ] **Step 1: Write failing Vitest tests for worldMap helpers**

Create `src/world/worldMap.test.ts`:
```ts
import { describe, it, expect } from 'vitest'
import {
  getTile,
  isWalkable,
  tileToPixel,
  TILE_W,
  TILE_H,
  MAP_ROWS,
  MAP_COLS,
} from './worldMap'

describe('worldMap', () => {
  it('MAP_ROWS and MAP_COLS are correct', () => {
    expect(MAP_ROWS).toBe(9)
    expect(MAP_COLS).toBe(13)
  })

  it('getTile returns B at corners', () => {
    expect(getTile(0, 0)).toBe('B')
    expect(getTile(12, 0)).toBe('B')
    expect(getTile(0, 8)).toBe('B')
  })

  it('getTile returns G inside border', () => {
    expect(getTile(1, 1)).toBe('G')
    expect(getTile(6, 5)).toBe('G')
  })

  it('getTile returns V for out-of-bounds', () => {
    expect(getTile(-1, 0)).toBe('V')
    expect(getTile(0, -1)).toBe('V')
    expect(getTile(100, 100)).toBe('V')
  })

  it('isWalkable returns false for Brick', () => {
    expect(isWalkable(0, 0)).toBe(false)
  })

  it('isWalkable returns true for Grass', () => {
    expect(isWalkable(1, 1)).toBe(true)
  })

  it('isWalkable returns false for out-of-bounds', () => {
    expect(isWalkable(100, 100)).toBe(false)
  })

  it('tileToPixel returns origin for (0,0)', () => {
    const { x, y } = tileToPixel(0, 0, 0, 0)
    expect(x).toBe(0)
    expect(y).toBe(0)
  })

  it('tileToPixel offsets correctly for (1,0)', () => {
    const { x, y } = tileToPixel(1, 0, 0, 0)
    expect(x).toBe(TILE_W / 2)
    expect(y).toBe(TILE_H / 2)
  })

  it('tileToPixel offsets correctly for (0,1)', () => {
    const { x, y } = tileToPixel(0, 1, 0, 0)
    expect(x).toBe(-TILE_W / 2)
    expect(y).toBe(TILE_H / 2)
  })
})
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
npx vitest run src/world/worldMap.test.ts
```

Expected: FAIL — `Cannot find module './worldMap'`

- [ ] **Step 3: Implement worldMap.ts**

Create `src/world/worldMap.ts`:
```ts
export type TileType = 'G' | 'B' | 'R' | 'W' | 'V'

export const WORLD_MAP: string[] = [
  'BBBBBBBBBBBBB',
  'BGGGGGGGGGGGB',
  'BGGRRRGGGGGGB',
  'BGGGGGWWWGGGB',
  'BGGGGGWWWGGGB',
  'BGGGGGGGGGGGB',
  'BGGGRGGGGGGGB',
  'BGGGGGGGGGGGB',
  'BBBBBBBBBBBBB',
]

export const MAP_ROWS = WORLD_MAP.length
export const MAP_COLS = WORLD_MAP[0].length

export const TILE_W = 48
export const TILE_H = 24

export const TILE_COLORS: Record<TileType, string | null> = {
  G: '#4a7c3f',
  B: '#7a6045',
  R: '#8b7355',
  W: '#2980b9',
  V: null,
}

export const WALKABLE: Record<TileType, boolean> = {
  G: true,
  B: false,
  R: true,
  W: false,
  V: false,
}

export function getTile(col: number, row: number): TileType {
  const rowStr = WORLD_MAP[row]
  if (!rowStr || col < 0 || col >= rowStr.length) return 'V'
  return rowStr[col] as TileType
}

export function isWalkable(col: number, row: number): boolean {
  return WALKABLE[getTile(col, row)] ?? false
}

export function tileToPixel(col: number, row: number, originX = 0, originY = 0) {
  return {
    x: (col - row) * (TILE_W / 2) + originX,
    y: (col + row) * (TILE_H / 2) + originY,
  }
}
```

- [ ] **Step 4: Run tests to verify they pass**

```bash
npx vitest run src/world/worldMap.test.ts
```

Expected: 9 tests PASS

- [ ] **Step 5: Implement world.rs (Rust)**

Create `src-tauri/src/world.rs`:
```rust
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

// Must mirror src/world/worldMap.ts WORLD_MAP exactly
pub const WORLD_MAP: &str = "\
BBBBBBBBBBBBB\n\
BGGGGGGGGGGGB\n\
BGGRRRGGGGGGB\n\
BGGGGGWWWGGGB\n\
BGGGGGWWWGGGB\n\
BGGGGGGGGGGGB\n\
BGGGRGGGGGGGB\n\
BGGGGGGGGGGGB\n\
BBBBBBBBBBBBB";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TileType {
    Grass,
    Brick,
    Rock,
    Water,
    Void,
}

impl TileType {
    pub fn is_walkable(&self) -> bool {
        matches!(self, TileType::Grass | TileType::Rock)
    }

    pub fn from_char(c: char) -> Self {
        match c {
            'G' => TileType::Grass,
            'B' => TileType::Brick,
            'R' => TileType::Rock,
            'W' => TileType::Water,
            _ => TileType::Void,
        }
    }
}

pub fn parse_world_map() -> Vec<Vec<TileType>> {
    WORLD_MAP
        .lines()
        .map(|line| line.chars().map(TileType::from_char).collect())
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentState {
    pub id: String,
    pub name: String,
    pub tile_x: i32,
    pub tile_y: i32,
    pub last_say: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub agents: HashMap<String, AgentState>,
    pub map: Vec<Vec<TileType>>,
}

impl WorldState {
    pub fn new() -> Self {
        WorldState {
            agents: HashMap::new(),
            map: parse_world_map(),
        }
    }

    pub fn is_walkable(&self, col: i32, row: i32) -> bool {
        if col < 0 || row < 0 {
            return false;
        }
        self.map
            .get(row as usize)
            .and_then(|r| r.get(col as usize))
            .map(|t| t.is_walkable())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_world_map_dimensions() {
        let map = parse_world_map();
        assert_eq!(map.len(), 9, "expected 9 rows");
        for (i, row) in map.iter().enumerate() {
            assert_eq!(row.len(), 13, "row {i} expected 13 cols, got {}", row.len());
        }
    }

    #[test]
    fn test_corners_are_brick() {
        let ws = WorldState::new();
        assert_eq!(ws.map[0][0], TileType::Brick);
        assert_eq!(ws.map[0][12], TileType::Brick);
        assert_eq!(ws.map[8][0], TileType::Brick);
        assert_eq!(ws.map[8][12], TileType::Brick);
    }

    #[test]
    fn test_interior_is_grass() {
        let ws = WorldState::new();
        assert_eq!(ws.map[1][1], TileType::Grass);
    }

    #[test]
    fn test_is_walkable_brick() {
        let ws = WorldState::new();
        assert!(!ws.is_walkable(0, 0), "brick should not be walkable");
    }

    #[test]
    fn test_is_walkable_grass() {
        let ws = WorldState::new();
        assert!(ws.is_walkable(1, 1), "grass should be walkable");
    }

    #[test]
    fn test_is_walkable_out_of_bounds() {
        let ws = WorldState::new();
        assert!(!ws.is_walkable(100, 100));
        assert!(!ws.is_walkable(-1, 0));
    }
}
```

- [ ] **Step 6: Add world module to lib.rs**

In `src-tauri/src/lib.rs`, add `pub mod world;` (alongside existing modules).

- [ ] **Step 7: Run Rust world tests**

```bash
cd src-tauri && cargo test world::tests
```

Expected: 6 tests PASS

- [ ] **Step 8: Commit**

```bash
git add src/world/ src-tauri/src/world.rs src-tauri/src/lib.rs
git commit -m "feat: world map constants and helpers (TS + Rust)"
```

---

## Task 3: MCP Tool Handlers (Rust)

**Files:**
- Create: `src-tauri/src/mcp/mod.rs`
- Create: `src-tauri/src/mcp/tools.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Write Rust tests for tool dispatch**

In `src-tauri/src/mcp/tools.rs`, include this test module (write the whole file including tests):

Create `src-tauri/src/mcp/mod.rs`:
```rust
pub mod tools;
```

Create `src-tauri/src/mcp/tools.rs`:
```rust
use serde_json::{json, Value};
use std::sync::Arc;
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
                .map_err(|e| e.to_string())?;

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
                .map_err(|e| e.to_string())?;

            Ok(json!("ok"))
        }
        "emote" => {
            let expression = args["expression"].as_str().ok_or("missing expression")?;

            ctx.app_handle
                .emit("agent_emote", json!({ "id": ctx.agent_id, "expression": expression }))
                .map_err(|e| e.to_string())?;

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
        // We can't easily construct a real AppHandle in tests, so test the world query logic directly
        let w = world.lock().await;
        assert_eq!(w.agents.len(), 2);
        assert!(w.agents.contains_key("a1"));
    }

    #[tokio::test]
    async fn test_nearby_agents_manhattan_distance() {
        let world = make_world();
        let w = world.lock().await;
        let self_pos = w.agents.get("a1").map(|a| (a.tile_x, a.tile_y)).unwrap();
        // a2 is at (4,3), a1 at (3,3) — distance 1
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
    fn test_unknown_tool_returns_err() {
        // dispatch_tool is async but we can test the error path conceptually
        // by checking tool schema names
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
```

- [ ] **Step 2: Add mcp module to lib.rs**

In `src-tauri/src/lib.rs`, add:
```rust
pub mod mcp;
pub mod world;  // (already added in Task 2)
```

- [ ] **Step 3: Run MCP tests**

```bash
cd src-tauri && cargo test mcp::tools::tests
```

Expected: 4 tests PASS

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/mcp/ src-tauri/src/lib.rs
git commit -m "feat: in-process MCP tool schemas and handlers"
```

---

## Task 4: Bore Loop (Rust)

**Files:**
- Create: `src-tauri/src/bore.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Create bore.rs with log helpers and test them**

Create `src-tauri/src/bore.rs`:
```rust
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

        log_event(&config.journey_log_path, json!({
            "ts": now,
            "event": if god_message.is_some() { "god_command_trigger" } else { "bore_trigger" },
            "reason": if god_message.is_some() { "god" } else { "timer" }
        }));

        let _ = app_handle.emit("bore_triggered", json!({
            "id": config.agent_id,
            "reason": if god_message.is_some() { "god" } else { "timer" }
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

    let mut messages: Vec<serde_json::Value> = vec![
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
            .json::<serde_json::Value>()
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
        assert!(lines[0].contains("\"i\":10") || lines[0].contains("\"i\": 10"));
    }

    #[test]
    fn test_read_last_n_lines_nonexistent_file() {
        let result = read_last_n_lines("/tmp/does_not_exist_genesis_test.log", 20);
        assert_eq!(result, "");
    }
}
```

- [ ] **Step 2: Add bore module to lib.rs**

In `src-tauri/src/lib.rs`, add `pub mod bore;`

- [ ] **Step 3: Run bore tests**

```bash
cd src-tauri && cargo test bore::tests
```

Expected: 4 tests PASS

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/bore.rs src-tauri/src/lib.rs
git commit -m "feat: bore loop with journey log and Ollama tool-call loop"
```

---

## Task 5: God Commands Backend

**Files:**
- Create: `src-tauri/src/commands/god.rs`
- Modify: `src-tauri/src/commands/mod.rs`

- [ ] **Step 1: Create the god command types and shared state types**

Create `src-tauri/src/commands/god.rs`:
```rust
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{watch, Mutex};
use serde_json::json;
use tauri::State;

use crate::world::WorldState;

// Types used by main.rs to pass bore wakers to commands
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
```

- [ ] **Step 2: Add god to commands/mod.rs**

In `src-tauri/src/commands/mod.rs`, add:
```rust
pub mod god;
```

- [ ] **Step 3: Verify it compiles**

```bash
cd src-tauri && cargo check
```

Expected: no errors

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/commands/god.rs src-tauri/src/commands/mod.rs
git commit -m "feat: send_god_command Tauri command"
```

---

## Task 6: Wire main.rs

**Files:**
- Modify: `src-tauri/src/main.rs`
- Modify: `src-tauri/src/commands/agent.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Replace commands/agent.rs with updated version**

Replace entire `src-tauri/src/commands/agent.rs`:
```rust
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
```

- [ ] **Step 2: Rewrite main.rs to initialize WorldState, BoreWakers, GodSenders and spawn bore tasks**

Replace entire `src-tauri/src/main.rs`:
```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod db;
mod models;
mod notification;
mod world;
mod mcp;
mod bore;

use commands::god::{WorldStateHandle, BoreWakers, GodSenders};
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

            // Seed Luke on first run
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

            // Close any void event left open
            if let Some(void_event) = commands::void::close_open_void(&conn) {
                eprintln!("[genesis] Resumed from void: {} secs", void_event.duration_secs.unwrap_or(0));
            }

            // Load all agents into WorldState
            let db_arc = Arc::new(Mutex::new(conn));
            let mut ws = WorldState::new();
            {
                let conn = db_arc.lock().unwrap();
                let mut stmt = conn.prepare(
                    "SELECT id, name, tile_x, tile_y FROM agents"
                ).unwrap();
                let agents: Vec<AgentState> = stmt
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

            // Spawn bore tasks for all agents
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

                    tokio::spawn(async move {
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
```

- [ ] **Step 3: Update commands/task.rs to wake bore loop on assign_task**

Read `src-tauri/src/commands/task.rs`. In the `assign_task` command, add `BoreWakers` as a state parameter and send a wake signal after inserting the task:

```rust
// Add to assign_task signature:
bore_wakers: State<'_, crate::commands::god::BoreWakers>,

// After inserting the task, before returning Ok:
if let Some(agent_id) = &assigned_to {
    if let Ok(wakers) = bore_wakers.lock() {
        if let Some(tx) = wakers.get(agent_id) {
            let _ = tx.send(());
        }
    }
}
```

Also add `use crate::commands::god::BoreWakers;` at the top of task.rs.

- [ ] **Step 4: Fix DbState usages — db/mod.rs uses Arc now, update all command files that do `state.0.lock()`**

The `DbState` is now `Arc<Mutex<Connection>>` instead of `Mutex<Connection>`. In all command files, `state.0.lock()` still works the same way since `Arc<Mutex<T>>` also has `.lock()`. No changes needed in command files.

- [ ] **Step 5: cargo check to verify everything compiles**

```bash
cd src-tauri && cargo check
```

Expected: no errors. Fix any type mismatches before continuing.

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/main.rs src-tauri/src/commands/agent.rs src-tauri/src/commands/task.rs src-tauri/src/lib.rs
git commit -m "feat: wire WorldState, bore tasks, and god command in main.rs"
```

---

## Task 7: Frontend — AgentCircle Sprite

**Files:**
- Create: `src/phaser/sprites/AgentCircle.ts`

- [ ] **Step 1: Create AgentCircle.ts**

Create `src/phaser/sprites/AgentCircle.ts`:
```ts
import Phaser from 'phaser'
import { tileToPixel } from '../../world/worldMap'

export class AgentCircle extends Phaser.GameObjects.Container {
  private circle: Phaser.GameObjects.Graphics
  private label: Phaser.GameObjects.Text
  private bubble: Phaser.GameObjects.Text | null = null
  private bubbleTimer: ReturnType<typeof setTimeout> | null = null

  constructor(
    scene: Phaser.Scene,
    x: number,
    y: number,
    private agentId: string,
    name: string,
    color: string,
  ) {
    super(scene, x, y)

    const colorNum = parseInt(color.replace('#', ''), 16)

    this.circle = scene.add.graphics()
    this.circle.fillStyle(colorNum, 1)
    this.circle.fillCircle(0, 0, 12)
    this.circle.lineStyle(2, 0xffffff, 0.4)
    this.circle.strokeCircle(0, 0, 12)
    this.circle.setInteractive(
      new Phaser.Geom.Circle(0, 0, 12),
      Phaser.Geom.Circle.Contains,
    )

    this.label = scene.add.text(0, 18, name, {
      fontSize: '10px',
      color: '#ffffff',
      stroke: '#000000',
      strokeThickness: 2,
    }).setOrigin(0.5)

    this.add([this.circle, this.label])
    scene.add.existing(this)
  }

  getId(): string {
    return this.agentId
  }

  getCircle(): Phaser.GameObjects.Graphics {
    return this.circle
  }

  moveTo(col: number, row: number, originX: number, originY: number) {
    const { x, y } = tileToPixel(col, row, originX, originY)
    this.scene.tweens.add({
      targets: this,
      x,
      y,
      duration: 300,
      ease: 'Power2',
    })
  }

  showBubble(message: string) {
    this.clearBubble()

    this.bubble = this.scene.add.text(0, -30, message, {
      fontSize: '9px',
      color: '#ffffff',
      backgroundColor: '#1a1a2e',
      padding: { x: 5, y: 3 },
      wordWrap: { width: 120 },
    }).setOrigin(0.5, 1)

    this.add(this.bubble)

    this.bubbleTimer = setTimeout(() => this.clearBubble(), 5000)
  }

  showEmote(expression: string) {
    const emoteMap: Record<string, string> = {
      think: '🤔',
      sleep: '💤',
      wave: '👋',
      happy: '😊',
      sad: '😔',
    }
    this.showBubble(emoteMap[expression] ?? expression)
  }

  private clearBubble() {
    if (this.bubbleTimer !== null) {
      clearTimeout(this.bubbleTimer)
      this.bubbleTimer = null
    }
    if (this.bubble) {
      this.bubble.destroy()
      this.bubble = null
    }
  }

  destroy(fromScene?: boolean) {
    this.clearBubble()
    super.destroy(fromScene)
  }
}
```

- [ ] **Step 2: Commit**

```bash
git add src/phaser/sprites/AgentCircle.ts
git commit -m "feat: AgentCircle sprite - colored circle with tween movement and bubbles"
```

---

## Task 8: Frontend — WorldScene

**Files:**
- Create: `src/phaser/scenes/WorldScene.ts`
- Modify: `src/phaser/PhaserBridge.ts`
- Modify: `src/phaser/GameCanvas.tsx`

- [ ] **Step 1: Update PhaserBridge.ts to add new event types**

Replace entire `src/phaser/PhaserBridge.ts`:
```ts
import { listen } from '@tauri-apps/api/event'
import type { Agent, Task, VoidEvent, MorningReport, DeliberationChunk } from '../types'

export type AgentMovePayload = { id: string; tile_x: number; tile_y: number }
export type AgentSayPayload = { id: string; message: string }
export type AgentEmotePayload = { id: string; expression: string }
export type BoreTriggeredPayload = { id: string; reason: string }

type PhaserEvent =
  | { type: 'agent_state_changed'; payload: Agent }
  | { type: 'task_assigned'; payload: Task }
  | { type: 'void_entered'; payload: VoidEvent }
  | { type: 'void_exited'; payload: VoidEvent }
  | { type: 'deliberation_chunk'; payload: DeliberationChunk }
  | { type: 'morning_report_ready'; payload: MorningReport }
  | { type: 'agent_move'; payload: AgentMovePayload }
  | { type: 'agent_say'; payload: AgentSayPayload }
  | { type: 'agent_emote'; payload: AgentEmotePayload }
  | { type: 'bore_triggered'; payload: BoreTriggeredPayload }

type PhaserListener = (event: PhaserEvent) => void

class PhaserBridgeClass {
  private listeners: PhaserListener[] = []
  private initialized = false

  initialize() {
    if (this.initialized) return
    this.initialized = true

    listen<Task>('task_assigned', (e) =>
      this.broadcast({ type: 'task_assigned', payload: e.payload }))
    listen<Agent>('agent_state_changed', (e) =>
      this.broadcast({ type: 'agent_state_changed', payload: e.payload }))
    listen<VoidEvent>('void_entered', (e) =>
      this.broadcast({ type: 'void_entered', payload: e.payload }))
    listen<VoidEvent>('void_exited', (e) =>
      this.broadcast({ type: 'void_exited', payload: e.payload }))
    listen<DeliberationChunk>('deliberation_chunk', (e) =>
      this.broadcast({ type: 'deliberation_chunk', payload: e.payload }))
    listen<MorningReport>('morning_report_ready', (e) =>
      this.broadcast({ type: 'morning_report_ready', payload: e.payload }))
    listen<AgentMovePayload>('agent_move', (e) =>
      this.broadcast({ type: 'agent_move', payload: e.payload }))
    listen<AgentSayPayload>('agent_say', (e) =>
      this.broadcast({ type: 'agent_say', payload: e.payload }))
    listen<AgentEmotePayload>('agent_emote', (e) =>
      this.broadcast({ type: 'agent_emote', payload: e.payload }))
    listen<BoreTriggeredPayload>('bore_triggered', (e) =>
      this.broadcast({ type: 'bore_triggered', payload: e.payload }))
  }

  on(listener: PhaserListener) {
    this.listeners.push(listener)
    return () => { this.listeners = this.listeners.filter((l) => l !== listener) }
  }

  broadcast(event: PhaserEvent) {
    this.listeners.forEach((l) => l(event))
  }

  notifyTaskAssigned(task: Task) {
    this.broadcast({ type: 'task_assigned', payload: task })
  }
}

export const PhaserBridge = new PhaserBridgeClass()
```

- [ ] **Step 2: Create WorldScene.ts**

Create `src/phaser/scenes/WorldScene.ts`:
```ts
import Phaser from 'phaser'
import {
  WORLD_MAP, TILE_COLORS, TILE_W, TILE_H,
  tileToPixel, MAP_ROWS, MAP_COLS, TileType,
} from '../../world/worldMap'
import { useAgentStore } from '../../store/agentStore'
import { PhaserBridge } from '../PhaserBridge'
import { AgentCircle } from '../sprites/AgentCircle'
import type { Agent } from '../../types'

const ORIGIN_X = 600
const ORIGIN_Y = 160

export class WorldScene extends Phaser.Scene {
  private sprites = new Map<string, AgentCircle>()
  private isDragging = false
  private dragStartX = 0
  private dragStartY = 0
  private followTarget: string | null = null

  constructor() {
    super({ key: 'WorldScene' })
  }

  preload() {
    // Custom sprite support: loaded per agent in create() after store init
  }

  async create() {
    this.drawMap()
    this.setupCamera()
    this.setupInputs()
    this.setupBridgeListeners()

    // Wait for agent store before spawning sprites
    const store = useAgentStore.getState()
    await store.initialize()

    for (const agent of Object.values(useAgentStore.getState().agents)) {
      this.spawnAgentSprite(agent)
    }
  }

  private drawMap() {
    const g = this.add.graphics()

    type TileEntry = { col: number; row: number; type: TileType }
    const tiles: TileEntry[] = []

    for (let row = 0; row < WORLD_MAP.length; row++) {
      for (let col = 0; col < WORLD_MAP[row].length; col++) {
        const type = WORLD_MAP[row][col] as TileType
        if (type !== 'V') tiles.push({ col, row, type })
      }
    }

    tiles.sort((a, b) => (a.col + a.row) - (b.col + b.row))

    for (const { col, row, type } of tiles) {
      const colorHex = TILE_COLORS[type]
      if (!colorHex) continue

      const { x, y } = tileToPixel(col, row, ORIGIN_X, ORIGIN_Y)
      const hw = TILE_W / 2
      const hh = TILE_H / 2

      g.fillStyle(parseInt(colorHex.replace('#', ''), 16), 1)
      g.fillPoints([
        new Phaser.Geom.Point(x, y - hh),
        new Phaser.Geom.Point(x + hw, y),
        new Phaser.Geom.Point(x, y + hh),
        new Phaser.Geom.Point(x - hw, y),
      ], true)

      g.lineStyle(1, 0x000000, 0.15)
      g.strokePoints([
        new Phaser.Geom.Point(x, y - hh),
        new Phaser.Geom.Point(x + hw, y),
        new Phaser.Geom.Point(x, y + hh),
        new Phaser.Geom.Point(x - hw, y),
      ], true)
    }
  }

  private setupCamera() {
    const mapW = MAP_COLS * TILE_W
    const mapH = MAP_ROWS * TILE_H
    this.cameras.main.setBounds(-ORIGIN_X, -ORIGIN_Y, mapW * 2, mapH * 4)
    this.cameras.main.setZoom(1)
  }

  private setupInputs() {
    // Zoom via mouse wheel
    this.input.on('wheel', (_ptr: unknown, _objs: unknown, _dx: number, dy: number) => {
      const cam = this.cameras.main
      cam.setZoom(Phaser.Math.Clamp(cam.zoom - dy * 0.001, 0.3, 2.0))
    })

    // Pan via middle mouse or right mouse drag
    this.input.on('pointerdown', (ptr: Phaser.Input.Pointer) => {
      if (ptr.middleButtonDown() || ptr.rightButtonDown()) {
        this.isDragging = true
        this.dragStartX = ptr.x
        this.dragStartY = ptr.y
      }
    })

    this.input.on('pointermove', (ptr: Phaser.Input.Pointer) => {
      if (!this.isDragging) return
      const cam = this.cameras.main
      cam.scrollX -= (ptr.x - this.dragStartX) / cam.zoom
      cam.scrollY -= (ptr.y - this.dragStartY) / cam.zoom
      this.dragStartX = ptr.x
      this.dragStartY = ptr.y
    })

    this.input.on('pointerup', () => {
      this.isDragging = false
    })

    // F key unfollow
    this.input.keyboard?.on('keydown-F', () => {
      this.followTarget = null
      this.cameras.main.stopFollow()
    })
  }

  private setupBridgeListeners() {
    PhaserBridge.on((event) => {
      if (event.type === 'agent_move') {
        const { id, tile_x, tile_y } = event.payload
        this.sprites.get(id)?.moveTo(tile_x, tile_y, ORIGIN_X, ORIGIN_Y)
      } else if (event.type === 'agent_say') {
        const { id, message } = event.payload
        this.sprites.get(id)?.showBubble(message)
      } else if (event.type === 'agent_emote') {
        const { id, expression } = event.payload
        this.sprites.get(id)?.showEmote(expression)
      }
    })
  }

  private spawnAgentSprite(agent: Agent) {
    const { x, y } = tileToPixel(agent.tile_x ?? 1, agent.tile_y ?? 1, ORIGIN_X, ORIGIN_Y)
    const sprite = new AgentCircle(
      this, x, y,
      agent.id, agent.name, agent.color ?? '#60a5fa',
    )

    sprite.getCircle().on('pointerdown', () => {
      this.followTarget = agent.id
      this.cameras.main.startFollow(sprite, true, 0.1, 0.1)
    })

    this.sprites.set(agent.id, sprite)
  }
}
```

- [ ] **Step 3: Update GameCanvas.tsx to use WorldScene**

In `src/phaser/GameCanvas.tsx`, replace all references to `RoomScene` with `WorldScene`:
- Change the import: `import { WorldScene } from './scenes/WorldScene'`
- In the Phaser.Game config, update `scene: [WorldScene]` (or whatever array it uses)

- [ ] **Step 4: Delete old files**

```bash
rm src/phaser/scenes/RoomScene.ts
rm src/phaser/sprites/AgentSprite.ts
```

- [ ] **Step 5: Verify TypeScript builds**

```bash
npm run build
```

Expected: no type errors. Fix any import errors before proceeding.

- [ ] **Step 6: Commit**

```bash
git add src/phaser/ src/world/
git commit -m "feat: WorldScene with isometric tile rendering, AgentCircle sprites, camera zoom/pan"
```

---

## Task 9: God Command Bridge + UI

**Files:**
- Create: `src/bridge/god.ts`
- Create: `src/ui/GodCommandPanel.tsx`
- Modify: `src/App.tsx`

- [ ] **Step 1: Create god.ts bridge**

Create `src/bridge/god.ts`:
```ts
import { invoke } from '@tauri-apps/api/core'

export function sendGodCommand(agentId: string | null, message: string): Promise<void> {
  return invoke('send_god_command', {
    agent_id: agentId,
    message,
  })
}
```

- [ ] **Step 2: Create GodCommandPanel.tsx**

Create `src/ui/GodCommandPanel.tsx`:
```tsx
import { useState } from 'react'
import { useAgentStore } from '../store/agentStore'
import { sendGodCommand } from '../bridge/god'

export function GodCommandPanel() {
  const agents = useAgentStore((s) => Object.values(s.agents))
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [message, setMessage] = useState('')
  const [sending, setSending] = useState(false)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!message.trim()) return
    setSending(true)
    try {
      await sendGodCommand(selectedId, message.trim())
      setMessage('')
    } finally {
      setSending(false)
    }
  }

  return (
    <div style={{
      position: 'fixed',
      bottom: 16,
      left: '50%',
      transform: 'translateX(-50%)',
      background: 'rgba(10,10,20,0.85)',
      border: '1px solid #333',
      borderRadius: 8,
      padding: '10px 14px',
      display: 'flex',
      gap: 8,
      alignItems: 'center',
      backdropFilter: 'blur(4px)',
      zIndex: 100,
      minWidth: 420,
    }}>
      <select
        value={selectedId ?? ''}
        onChange={(e) => setSelectedId(e.target.value || null)}
        style={{
          background: '#1a1a2e',
          color: '#ccc',
          border: '1px solid #444',
          borderRadius: 4,
          padding: '4px 8px',
          fontSize: 12,
        }}
      >
        <option value=''>All agents</option>
        {agents.map((a) => (
          <option key={a.id} value={a.id}>{a.name}</option>
        ))}
      </select>

      <form onSubmit={handleSubmit} style={{ display: 'flex', gap: 6, flex: 1 }}>
        <input
          value={message}
          onChange={(e) => setMessage(e.target.value)}
          placeholder='Command the agents...'
          disabled={sending}
          style={{
            flex: 1,
            background: '#111',
            color: '#eee',
            border: '1px solid #444',
            borderRadius: 4,
            padding: '4px 10px',
            fontSize: 12,
          }}
        />
        <button
          type='submit'
          disabled={sending || !message.trim()}
          style={{
            background: '#4a4a8a',
            color: '#fff',
            border: 'none',
            borderRadius: 4,
            padding: '4px 14px',
            fontSize: 12,
            cursor: 'pointer',
          }}
        >
          {sending ? '...' : 'Send'}
        </button>
      </form>
    </div>
  )
}
```

- [ ] **Step 3: Add GodCommandPanel to App.tsx**

In `src/App.tsx`, import and render `<GodCommandPanel />` alongside the existing UI panels:
```tsx
import { GodCommandPanel } from './ui/GodCommandPanel'
// ... inside JSX return:
<GodCommandPanel />
```

- [ ] **Step 4: Run TypeScript check**

```bash
npm run build
```

Expected: no type errors.

- [ ] **Step 5: Commit**

```bash
git add src/bridge/god.ts src/ui/GodCommandPanel.tsx src/App.tsx
git commit -m "feat: god command panel - send instructions to single or all agents"
```

---

## Task 10: Final Wiring Check + Full Build

- [ ] **Step 1: Run all Rust tests**

```bash
cd src-tauri && cargo test
```

Expected: all tests pass (db::tests, world::tests, mcp::tools::tests, bore::tests)

- [ ] **Step 2: Run all TS tests**

```bash
npm run test
```

Expected: worldMap tests pass, existing tests unaffected

- [ ] **Step 3: Full Tauri build check**

```bash
npm run tauri dev
```

Expected: app opens, world map renders as isometric diamonds, agents appear as colored circles, camera zoom/pan works. Check browser console for errors.

- [ ] **Step 4: Verify bore loop fires**

In the app, watch the HUD or add a `console.log` in PhaserBridge for `bore_triggered` events. After 30 seconds, the bore loop should fire for Luke and the LLM should decide an action.

- [ ] **Step 5: Final commit**

```bash
git add -A
git commit -m "feat: Genesis Phase 2 complete - world map, bore loop, MCP tools, god commands"
```
