# Genesis Phase 2 Design Spec

**Date:** 2026-04-25  
**Status:** Approved

---

## Overview

Phase 2 replaces the hardcoded room scene with a data-driven open world, removes all autonomous frontend animation in favour of LLM-driven agent control, adds a real in-process MCP server for tool exposure, and introduces a "bore" loop that keeps agents alive without user input.

---

## 1. Bug Fixes

### 1.1 Character missing from scene
- Rebuild `AgentSprite` as a colored circle (see §4). The existing spritesheet approach is replaced.
- Fix scene initialisation order: `WorldScene.create()` calls `agentStore.initialize()` and awaits it before spawning sprites, ensuring agents are loaded from the DB before any `AgentSprite` is created.

### 1.2 Camera zoom and pan
- Mouse-wheel zoom: `camera.zoom` clamped `[0.3, 2.0]`
- Drag-to-pan: middle-mouse drag or click+drag on empty tile
- Follow toggle: `F` key or clicking an agent sprite locks camera to that agent; `F` again or clicking empty space unlocks

---

## 2. World Map

### 2.1 Definition
A `WORLD_MAP` string array constant in `src/world/worldMap.ts`. Hardcoded in source; changing it requires a recompile.

```ts
export const WORLD_MAP: string[] = [
  "BBBBBBBBBBBBB",
  "BGGGGGGRGGGB",
  "BGGGWWWGGGB",
  "BGGGWWWGGGB",
  "BGGGGGGGGGGB",
  "BBBBBBBBBBBBB",
]
```

### 2.2 Tile types

| Char | Name   | Walkable | Colour      |
|------|--------|----------|-------------|
| `G`  | Grass  | yes      | `#4a7c3f`   |
| `B`  | Brick  | **no**   | `#7a6045`   |
| `R`  | Rock   | yes      | `#8b7355`   |
| `W`  | Water  | **no**   | `#2980b9`   |
| `V`  | Void   | —        | not rendered |

### 2.3 Rendering
- Replaces `RoomScene`. New scene: `WorldScene`.
- Isometric projection: `cx = (col - row) * tileW + originX`, `cy = (col + row) * tileH * 0.5 + originY`
- Drawn back-to-front (ascending `col + row`).
- Phaser `Graphics` object, drawn once at scene start. Tiles never redraw unless the map changes.
- Tile size: 48px wide × 24px tall diamond.

### 2.4 Agent movement
- Agents move tile-to-tile. Position stored as integer `(tile_x, tile_y)`.
- `move_to(col, row)` validates the target is walkable before executing; returns an error to the LLM if not.
- Visual: smooth tween from current pixel position to target pixel position (~300 ms). No pathfinding in Phase 2 — LLM is expected to avoid walls. A* can be added later.

---

## 3. Data Model Changes

### 3.1 SQLite migration
New columns on the `agents` table:

| Column              | Type    | Default  | Notes                                  |
|---------------------|---------|----------|----------------------------------------|
| `color`             | TEXT    | `#60a5fa`| Hex colour for circle sprite           |
| `personality`       | TEXT    | `""`     | Short personality description, included verbatim in bore prompt |
| `bore_interval_secs`| INTEGER | `30`     | Seconds between bore triggers          |
| `tile_x`            | INTEGER | `1`      | Current tile column                    |
| `tile_y`            | INTEGER | `1`      | Current tile row                       |
| `journey_log_path`  | TEXT    | —        | Path to `<app_data>/agents/<id>/journey.log` |
| `last_activity_ts`  | INTEGER | `0`      | Unix timestamp, updated on every log write |

### 3.2 TypeScript `Agent` type additions
```ts
color: string
personality: string
bore_interval_secs: number
tile_x: number
tile_y: number
journey_log_path: string
last_activity_ts: number
```

### 3.3 Journey log format
Append-only, one JSON line per event, written to `journey_log_path`:
```json
{"ts":1777101800,"event":"bore_trigger","reason":"inactivity"}
{"ts":1777101801,"event":"tool_call","tool":"move_to","args":{"col":5,"row":3}}
{"ts":1777101802,"event":"say","message":"I wonder what's over there..."}
{"ts":1777101803,"event":"god_command","message":"Go find the others"}
```

The bore loop reads the last 20 lines of the log and includes them in the LLM prompt as short-term memory.

---

## 4. Agent Sprite

### 4.1 Default: colored circle
- Phaser `Graphics` circle, radius 12px, filled with `agent.color`.
- Name label rendered below.
- Thinking bubble (existing) retained.

### 4.2 Custom sprite
If `assets/sprites/<agent_id>.png` exists in the Tauri asset bundle, it is used instead of the circle. The file is loaded by `WorldScene.preload()` with a fallback to the circle if missing.

### 4.3 Removed
- Random wander tween from `AgentSprite.ts` is removed. All movement is LLM-driven via the bore loop.
- Idle bob animation is removed.

---

## 5. MCP Server (in-process)

### 5.1 Architecture
The MCP server lives inside the Tauri Rust process. It shares `Arc<Mutex<WorldState>>` with the bore loop. No external port or transport. The bore loop calls tool handlers directly as async functions — the MCP tool schema format is used for describing tools to Ollama, not for wire transport.

### 5.2 WorldState
The Rust backend has its own `WORLD_MAP: &str` constant (mirroring the TS one) parsed at startup into a `Vec<Vec<TileType>>`. This is the authoritative source for collision checks in `move_to`. The TS constant drives rendering only.

```rust
pub struct WorldState {
    pub agents: HashMap<String, AgentState>, // id → position, last_say, etc.
    pub map: Vec<Vec<TileType>>,             // parsed from Rust WORLD_MAP constant
}
```

### 5.3 Tool definitions

| Tool               | Args                          | Returns                        | Effect                                              |
|--------------------|-------------------------------|--------------------------------|-----------------------------------------------------|
| `move_to`          | `col: i32, row: i32`          | `"ok"` or `"blocked: <reason>"` | Moves agent, emits `agent_move` Tauri event        |
| `say`              | `message: String`             | `"ok"`                         | Speech bubble, emits `agent_say`, logs              |
| `emote`            | `expression: String`          | `"ok"`                         | Emote animation, emits `agent_emote`                |
| `idle`             | `seconds: u32`                | `"ok"`                         | Sets suppress timer, skips next N bore cycles       |
| `get_world_state`  | —                             | JSON of map + all agent positions | Read-only                                        |
| `get_nearby_agents`| `radius: u32`                 | JSON array of nearby agents with name, tile, last_say | Read-only              |

---

## 6. Bore Loop

### 6.1 Lifecycle
One `tokio::task` spawned per agent at app start, alongside the Tauri window. Tasks are stored in a `HashMap<String, JoinHandle>` and cancelled on app exit.

### 6.2 Trigger conditions
Each loop iteration:
1. If `idle_suppress_until > now` → sleep and skip
2. If `now - last_activity_ts < bore_interval_secs` AND agent has an active task → sleep remaining time
3. Otherwise → fire bore

### 6.3 Prompt structure
```
System: You are <agent.name>. <agent.personality>.
        You are in a world at tile (<tile_x>, <tile_y>).
        
Recent memory (last 20 journal entries):
<last 20 lines of journey.log>

Current state:
- Nearby agents: <get_nearby_agents(3) result>
- Active task: <task description or "none">

Decide what to do next. You may explore, socialise with nearby agents,
think quietly, or act on your task. Use the available tools.
```

### 6.4 Execution loop
1. Call `ollama.chat(messages, tools=mcp_schemas)`
2. If response contains `tool_calls`: execute each via MCP handler, append result to messages, go to step 1
3. Stop after 5 rounds or when `finish_reason = "stop"`
4. Append all events to `journey.log`; update `last_activity_ts` in DB
5. Sleep `bore_interval_secs`

### 6.5 Task wakeup
When `assign_task` is called, send a message on a `tokio::watch` channel to the agent's bore task to wake it immediately.

---

## 7. God Commands

### 7.1 UI
A "Command" panel in the HUD:
- Agent selector: dropdown (`All agents` + individual agents)
- Text input + submit button
- Keyboard shortcut: `Enter` to submit

### 7.2 Backend: `send_god_command` Tauri command
```rust
#[tauri::command]
async fn send_god_command(agent_id: Option<String>, message: String) -> Result<(), String>
```
- If `agent_id` is `None` → broadcast to all agents
- Each targeted agent: prepend god command as a `user` message in their Ollama chat session, trigger immediate bore execution (bypasses interval check), log `{"event":"god_command","message":"..."}` to `journey.log`

### 7.3 Broadcast behaviour
Each agent processes the god command independently with their own context and personality. Responses may differ.

---

## 8. Phaser Event Additions

New Tauri events emitted by the Rust backend:

| Event          | Payload                              | Consumer              |
|----------------|--------------------------------------|-----------------------|
| `agent_move`   | `{id, tile_x, tile_y}`               | WorldScene            |
| `agent_say`    | `{id, message}`                      | WorldScene (bubble)   |
| `agent_emote`  | `{id, expression}`                   | WorldScene            |
| `bore_triggered` | `{id, reason}`                     | HUD (optional indicator) |

---

## 9. Out of Scope (Phase 2)

- Pathfinding / A* navigation
- Agent-to-agent dialogue (turn-based exchange) — agents can read each other's `last_say` via `get_nearby_agents` but don't actively hand off conversation turns
- External MCP access (HTTP/SSE transport)
- Map editor UI
- Animated tile sprites (water animation etc.)
