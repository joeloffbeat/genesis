# Genesis Phase 1 — "The Room" Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build Phase 1 of Genesis — a fullscreen pixel art room where Luke Skywalker deliberates on player-assigned tasks via a local LLM, produces a Morning Report on app open, and enters the Void on close.

**Architecture:** Hybrid Tauri v2 app. Rust owns SQLite, Ollama HTTP calls, Void timing, and the NotificationService trait. React + Phaser.js own the UI and canvas. All communication goes through Tauri `invoke()` and typed events.

**Tech Stack:** Tauri 2, Rust (rusqlite bundled, reqwest, tokio, serde, chrono, uuid), React 18, TypeScript strict, Phaser 3, Zustand 5, Vite, Vitest

---

## File Map

```
genesis/
├── src-tauri/src/
│   ├── main.rs
│   ├── config.rs
│   ├── commands/mod.rs
│   ├── commands/agent.rs
│   ├── commands/task.rs
│   ├── commands/ollama.rs
│   ├── commands/report.rs
│   ├── commands/void.rs
│   ├── db/mod.rs
│   ├── db/migrations/001_initial.sql
│   ├── models/mod.rs
│   ├── models/agent.rs
│   ├── models/task.rs
│   ├── models/deliberation.rs
│   ├── models/report.rs
│   ├── models/void_event.rs
│   ├── notification/mod.rs
│   └── notification/in_app.rs
├── src/
│   ├── types.ts
│   ├── main.tsx
│   ├── App.tsx
│   ├── test-setup.ts
│   ├── bridge/agents.ts
│   ├── bridge/tasks.ts
│   ├── bridge/ollama.ts
│   ├── store/agentStore.ts
│   ├── store/taskStore.ts
│   ├── store/reportStore.ts
│   ├── phaser/GameCanvas.tsx
│   ├── phaser/PhaserBridge.ts
│   ├── phaser/scenes/RoomScene.ts
│   ├── phaser/sprites/AgentSprite.ts
│   ├── ui/HUD.tsx
│   ├── ui/CouncilPanel.tsx
│   ├── ui/TaskInput.tsx
│   ├── ui/DeliberationFeed.tsx
│   └── ui/MorningReport.tsx
├── assets/
│   ├── luke_template.json
│   ├── sprites/luke.png          (PLACEHOLDER)
│   ├── sprites/agent_default.png (PLACEHOLDER)
│   ├── tilesets/room_tiles.png   (PLACEHOLDER)
│   └── objects/task_scroll.png   (PLACEHOLDER)
└── genesis.config.json
```

---

### Task 1: Scaffold Tauri + React + TypeScript project

**Files:**
- Create: all scaffold files via `create-tauri-app`
- Modify: `src-tauri/Cargo.toml`
- Modify: `vite.config.ts`
- Create: `src/test-setup.ts`
- Create: `genesis.config.json`

- [ ] **Step 1: Initialize inside existing repo**

```bash
cd D:/workspace/dev/repos/genesis
npm create tauri-app@latest . -- --template react-ts --manager npm
```
When prompted: identifier = `com.genesis.app`, name = `genesis`

- [ ] **Step 2: Install frontend dependencies**

```bash
npm install phaser zustand @tauri-apps/api
npm install --save-dev vitest @testing-library/react @testing-library/jest-dom jsdom @vitejs/plugin-react
```

- [ ] **Step 3: Replace `[dependencies]` in `src-tauri/Cargo.toml`**

```toml
[dependencies]
tauri = { version = "2", features = [] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.31", features = ["bundled"] }
reqwest = { version = "0.12", features = ["json", "stream"] }
tokio = { version = "1", features = ["full"] }
uuid = { version = "1", features = ["v4"] }
chrono = { version = "0.4", features = ["serde"] }
futures-util = "0.3"

[dev-dependencies]
tempfile = "3"
```

- [ ] **Step 4: Configure Vitest in `vite.config.ts`**

```typescript
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  envPrefix: ['VITE_', 'TAURI_'],
  build: { target: ['es2021', 'chrome100', 'safari13'], minify: !process.env.TAURI_DEBUG },
  test: {
    globals: true,
    environment: 'jsdom',
    setupFiles: ['./src/test-setup.ts'],
  },
})
```

- [ ] **Step 5: Create `src/test-setup.ts`**

```typescript
import '@testing-library/jest-dom'
```

- [ ] **Step 6: Create `genesis.config.json` in project root**

```json
{
  "ollama_url": "http://localhost:11434",
  "ollama_model": "fredrezones55/Gemma-4-Uncensored-HauhauCS-Aggressive",
  "max_agents": 8
}
```

- [ ] **Step 7: Update `.gitignore`**

Append:
```
.superpowers/
*.db
genesis.config.local.json
```

- [ ] **Step 8: Verify build**

```bash
npm run tauri dev
```
Expected: Tauri window opens. No compile errors.

- [ ] **Step 9: Commit**

```bash
git add -A
git commit -m "chore: scaffold Tauri v2 + React + TypeScript + Phaser project"
```

---

### Task 2: SQLite database layer

**Files:**
- Create: `src-tauri/src/db/mod.rs`
- Create: `src-tauri/src/db/migrations/001_initial.sql`

- [ ] **Step 1: Write the test**

At bottom of `src-tauri/src/db/mod.rs` (create the file with this content):
```rust
use rusqlite::{Connection, Result};
use std::sync::Mutex;

pub struct DbState(pub Mutex<Connection>);

pub fn open(path: &str) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    Ok(conn)
}

pub fn run_migrations(conn: &Connection) -> Result<()> {
    let sql = include_str!("migrations/001_initial.sql");
    conn.execute_batch(sql)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migrations_run_without_error() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();
        // verify tables exist
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table'", [], |r| r.get(0))
            .unwrap();
        assert!(count >= 5, "expected at least 5 tables, got {count}");
    }
}
```

- [ ] **Step 2: Create `src-tauri/src/db/migrations/001_initial.sql`**

```sql
CREATE TABLE IF NOT EXISTS agents (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  template_json TEXT NOT NULL,
  sprite_key TEXT DEFAULT 'agent_default',
  sleep_debt REAL DEFAULT 0.0,
  mood_state INTEGER DEFAULT 5,
  void_philosophy TEXT,
  is_scribe INTEGER DEFAULT 0,
  world_x REAL DEFAULT 64.0,
  world_y REAL DEFAULT 64.0,
  created_at TEXT NOT NULL,
  last_void_entry TEXT
);

CREATE TABLE IF NOT EXISTS tasks (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  description TEXT DEFAULT '',
  priority TEXT DEFAULT 'normal',
  status TEXT DEFAULT 'active',
  assigned_to TEXT,
  world_x REAL DEFAULT 128.0,
  world_y REAL DEFAULT 128.0,
  created_at TEXT NOT NULL,
  completed_at TEXT
);

CREATE TABLE IF NOT EXISTS deliberations (
  id TEXT PRIMARY KEY,
  task_id TEXT NOT NULL,
  agent_id TEXT NOT NULL,
  content TEXT NOT NULL,
  is_dissent INTEGER DEFAULT 0,
  created_at TEXT NOT NULL,
  FOREIGN KEY (task_id) REFERENCES tasks(id),
  FOREIGN KEY (agent_id) REFERENCES agents(id)
);

CREATE TABLE IF NOT EXISTS morning_reports (
  id TEXT PRIMARY KEY,
  generated_at TEXT NOT NULL,
  void_duration_secs INTEGER,
  summary_json TEXT NOT NULL,
  dissent_log_json TEXT DEFAULT '[]',
  mood_summary_json TEXT DEFAULT '{}',
  raw_deliberations_json TEXT DEFAULT '[]'
);

CREATE TABLE IF NOT EXISTS void_events (
  id TEXT PRIMARY KEY,
  entered_at TEXT NOT NULL,
  exited_at TEXT,
  duration_secs INTEGER
);

CREATE TABLE IF NOT EXISTS agent_relationships (
  agent_id TEXT NOT NULL,
  target_agent_id TEXT NOT NULL,
  relationship_type TEXT DEFAULT 'neutral',
  intensity REAL DEFAULT 0.5,
  updated_at TEXT NOT NULL,
  PRIMARY KEY (agent_id, target_agent_id)
);
```

- [ ] **Step 3: Run test**

```bash
cd src-tauri && cargo test db::tests::test_migrations_run_without_error -- --nocapture
```
Expected: `test db::tests::test_migrations_run_without_error ... ok`

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/db/
git commit -m "feat: SQLite database layer with full schema migration"
```

---

### Task 3: Data models (Rust structs)

**Files:**
- Create: `src-tauri/src/models/mod.rs`
- Create: `src-tauri/src/models/agent.rs`
- Create: `src-tauri/src/models/task.rs`
- Create: `src-tauri/src/models/deliberation.rs`
- Create: `src-tauri/src/models/report.rs`
- Create: `src-tauri/src/models/void_event.rs`

- [ ] **Step 1: Create `src-tauri/src/models/mod.rs`**

```rust
pub mod agent;
pub mod deliberation;
pub mod report;
pub mod task;
pub mod void_event;
```

- [ ] **Step 2: Create `src-tauri/src/models/agent.rs`**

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

- [ ] **Step 3: Create `src-tauri/src/models/task.rs`**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub priority: String,
    pub status: String,
    pub assigned_to: Option<String>,
    pub world_x: f64,
    pub world_y: f64,
    pub created_at: String,
    pub completed_at: Option<String>,
}
```

- [ ] **Step 4: Create `src-tauri/src/models/deliberation.rs`**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deliberation {
    pub id: String,
    pub task_id: String,
    pub agent_id: String,
    pub content: String,
    pub is_dissent: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliberationResult {
    pub deliberation: Deliberation,
    pub sleep_debt_delta: f64,
    pub mood_delta: i64,
}
```

- [ ] **Step 5: Create `src-tauri/src/models/report.rs`**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MorningReport {
    pub id: String,
    pub generated_at: String,
    pub void_duration_secs: Option<i64>,
    pub summary: ReportSummary,
    pub dissent_log: Vec<DissentEntry>,
    pub mood_summary: std::collections::HashMap<String, i64>,
    pub raw_deliberations: Vec<Deliberation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportSummary {
    pub tasks_deliberated: Vec<String>,
    pub decisions_reached: Vec<String>,
    pub options_ranked: Vec<String>,
    pub open_questions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DissentEntry {
    pub agent_name: String,
    pub task_title: String,
    pub dissenting_opinion: String,
}

use crate::models::deliberation::Deliberation;
```

- [ ] **Step 6: Create `src-tauri/src/models/void_event.rs`**

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoidEvent {
    pub id: String,
    pub entered_at: String,
    pub exited_at: Option<String>,
    pub duration_secs: Option<i64>,
}
```

- [ ] **Step 7: Verify compile**

```bash
cd src-tauri && cargo check
```
Expected: no errors.

- [ ] **Step 8: Commit**

```bash
git add src-tauri/src/models/
git commit -m "feat: data models for agents, tasks, deliberations, reports, void"
```

---

### Task 4: Config system

**Files:**
- Create: `src-tauri/src/config.rs`

- [ ] **Step 1: Write test**

```rust
// src-tauri/src/config.rs
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub ollama_url: String,
    pub ollama_model: String,
    pub max_agents: u8,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ollama_url: "http://localhost:11434".into(),
            ollama_model: "fredrezones55/Gemma-4-Uncensored-HauhauCS-Aggressive".into(),
            max_agents: 8,
        }
    }
}

pub fn load() -> Config {
    let path = std::env::current_dir()
        .unwrap_or_default()
        .join("genesis.config.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_has_expected_values() {
        let cfg = Config::default();
        assert_eq!(cfg.ollama_url, "http://localhost:11434");
        assert_eq!(cfg.max_agents, 8);
        assert!(!cfg.ollama_model.is_empty());
    }
}
```

- [ ] **Step 2: Run test**

```bash
cd src-tauri && cargo test config::tests -- --nocapture
```
Expected: `test config::tests::test_default_config_has_expected_values ... ok`

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/config.rs
git commit -m "feat: config loader reads genesis.config.json with safe defaults"
```

---

### Task 5: NotificationService trait + in-app implementation

**Files:**
- Create: `src-tauri/src/notification/mod.rs`
- Create: `src-tauri/src/notification/in_app.rs`

- [ ] **Step 1: Create `src-tauri/src/notification/mod.rs`**

```rust
use crate::models::report::MorningReport;

pub trait NotificationService: Send + Sync {
    fn deliver(&self, report: &MorningReport) -> Result<(), String>;
}

pub mod in_app;
```

- [ ] **Step 2: Create `src-tauri/src/notification/in_app.rs`**

```rust
use crate::models::report::MorningReport;
use crate::notification::NotificationService;
use tauri::{AppHandle, Emitter};

pub struct InAppNotification {
    pub app: AppHandle,
}

impl NotificationService for InAppNotification {
    fn deliver(&self, report: &MorningReport) -> Result<(), String> {
        self.app
            .emit("morning_report_ready", report)
            .map_err(|e| e.to_string())
    }
}
```

- [ ] **Step 3: Verify compile**

```bash
cd src-tauri && cargo check
```

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/notification/
git commit -m "feat: NotificationService trait + in-app delivery impl"
```

---

### Task 6: Luke's personality template asset

**Files:**
- Create: `assets/luke_template.json`
- Create: placeholder PNG files

- [ ] **Step 1: Create `assets/luke_template.json`**

```json
{
  "name": "Luke Skywalker",
  "archetype": "council_leader",
  "cognitive_style": "Intuitive, patient, hopeful — acts on feeling as much as analysis",
  "communication_style": "Warm, direct, occasionally philosophical. Never preachy. Always honest.",
  "drives": ["hope", "justice", "protection", "redemption"],
  "trauma": ["loss of mentor", "family revelation", "isolation"],
  "void_philosophy": "Quiet acceptance — he has faced darkness before. First words are a calm assessment of what needs doing.",
  "real_world_role": "Morning Report delivery, council moderation, task prioritization",
  "reminder_style": "Context-rich felt nudges. Never cold alerts.",
  "relationship_map": {
    "default_stance": "trust",
    "overrides": []
  },
  "sleep_debt_sensitivity": 0.6,
  "mood_baseline": 7,
  "sprite_key": "luke"
}
```

- [ ] **Step 2: Create placeholder PNG files**

Create 1×1 transparent PNG placeholders. In bash:
```bash
mkdir -p assets/sprites assets/tilesets assets/objects
# Create minimal valid 1x1 PNG (base64 encoded)
python3 -c "
import base64, pathlib
# Minimal 1x1 transparent PNG bytes
png = base64.b64decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==')
for f in ['assets/sprites/luke.png','assets/sprites/agent_default.png','assets/tilesets/room_tiles.png','assets/objects/task_scroll.png']:
    pathlib.Path(f).write_bytes(png)
    print(f'Created {f}')
" 2>/dev/null || for f in assets/sprites/luke.png assets/sprites/agent_default.png assets/tilesets/room_tiles.png assets/objects/task_scroll.png; do touch "$f"; done
```

- [ ] **Step 3: Commit**

```bash
git add assets/
git commit -m "feat: Luke personality template + placeholder pixel art assets"
```

---

### Task 7: Ollama client (Rust)

**Files:**
- Create: `src-tauri/src/commands/ollama.rs`
- Create: `src-tauri/src/commands/mod.rs`

- [ ] **Step 1: Write prompt-building test**

Create `src-tauri/src/commands/ollama.rs`:
```rust
use crate::config::Config;
use crate::models::deliberation::{Deliberation, DeliberationResult};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;

#[derive(Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaChunk {
    response: String,
    done: bool,
}

pub fn build_deliberation_prompt(
    template_json: &str,
    task_title: &str,
    task_description: &str,
    sleep_debt: f64,
    mood_state: i64,
) -> String {
    let debt_descriptor = match sleep_debt {
        d if d < 0.3 => "You are well-rested and thinking clearly.",
        d if d < 0.6 => "You are fatigued. Your responses may be shorter than usual.",
        d if d < 0.8 => "You are exhausted. You may lose your train of thought.",
        _ => "You are at the edge of collapse. Barely coherent.",
    };

    format!(
        r#"You are an AI agent with the following personality:
{template_json}

Current state: mood {mood_state}/10. {debt_descriptor}

You have been asked to deliberate on this task:
Title: {task_title}
Description: {task_description}

Respond as your character would. Share your genuine perspective, analysis, and any concerns.
If you disagree with the implied direction of this task, say so clearly.
End your response with: DISSENT: YES or DISSENT: NO"#,
        template_json = template_json,
        mood_state = mood_state,
        debt_descriptor = debt_descriptor,
        task_title = task_title,
        task_description = task_description,
    )
}

pub fn parse_dissent(response: &str) -> bool {
    response.contains("DISSENT: YES")
}

pub async fn call_ollama(prompt: String, config: &Config) -> Result<String, String> {
    let client = reqwest::Client::new();
    let url = format!("{}/api/generate", config.ollama_url);

    let body = OllamaRequest {
        model: config.ollama_model.clone(),
        prompt,
        stream: false,
    };

    let resp = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Ollama request failed: {e}"))?;

    #[derive(Deserialize)]
    struct OllamaResponse { response: String }

    let data: OllamaResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse Ollama response: {e}"))?;

    Ok(data.response)
}

pub fn make_deliberation(
    task_id: &str,
    agent_id: &str,
    content: String,
) -> DeliberationResult {
    let is_dissent = parse_dissent(&content);
    let sleep_delta = if content.len() > 500 { 0.05 } else { 0.02 };

    DeliberationResult {
        deliberation: Deliberation {
            id: Uuid::new_v4().to_string(),
            task_id: task_id.to_string(),
            agent_id: agent_id.to_string(),
            content,
            is_dissent,
            created_at: Utc::now().to_rfc3339(),
        },
        sleep_debt_delta: sleep_delta,
        mood_delta: if is_dissent { -1 } else { 0 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_prompt_includes_task_title() {
        let prompt = build_deliberation_prompt(
            r#"{"name":"Luke"}"#,
            "Plan the rebellion",
            "We need a strategy",
            0.1,
            7,
        );
        assert!(prompt.contains("Plan the rebellion"));
        assert!(prompt.contains("DISSENT: YES or DISSENT: NO"));
    }

    #[test]
    fn test_parse_dissent_yes() {
        assert!(parse_dissent("I disagree strongly. DISSENT: YES"));
    }

    #[test]
    fn test_parse_dissent_no() {
        assert!(!parse_dissent("I agree with this plan. DISSENT: NO"));
    }

    #[test]
    fn test_exhausted_descriptor_in_prompt() {
        let prompt = build_deliberation_prompt("{}", "task", "", 0.9, 5);
        assert!(prompt.contains("edge of collapse"));
    }
}
```

- [ ] **Step 2: Create `src-tauri/src/commands/mod.rs`**

```rust
pub mod agent;
pub mod ollama;
pub mod report;
pub mod task;
pub mod void;
```

- [ ] **Step 3: Run tests**

```bash
cd src-tauri && cargo test commands::ollama::tests -- --nocapture
```
Expected: 4 tests pass.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/commands/
git commit -m "feat: Ollama client with prompt building and dissent parsing"
```

---

### Task 8: Agent commands (Rust)

**Files:**
- Create: `src-tauri/src/commands/agent.rs`

- [ ] **Step 1: Write test**

```rust
// src-tauri/src/commands/agent.rs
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
        "INSERT INTO agents (id, name, template_json, sprite_key, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, name, template_json, sprite, now],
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
    })
}

#[tauri::command]
pub fn get_agents(db: State<'_, DbState>) -> Result<Vec<Agent>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, name, template_json, sprite_key, sleep_debt, mood_state,
                    void_philosophy, is_scribe, world_x, world_y, created_at, last_void_entry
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
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

    Ok(agents)
}

#[tauri::command]
pub fn update_agent_state(
    db: State<'_, DbState>,
    id: String,
    patch: AgentPatch,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;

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
    fn test_agent_roundtrip() {
        let conn = test_db();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO agents (id, name, template_json, sprite_key, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, "Luke", "{}", "luke", now],
        ).unwrap();

        let name: String = conn
            .query_row("SELECT name FROM agents WHERE id = ?1", params![id], |r| r.get(0))
            .unwrap();
        assert_eq!(name, "Luke");
    }
}
```

- [ ] **Step 2: Run test**

```bash
cd src-tauri && cargo test commands::agent::tests -- --nocapture
```
Expected: `test_agent_roundtrip ... ok`

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/commands/agent.rs
git commit -m "feat: agent Tauri commands — spawn, get, update"
```

---

### Task 9: Task commands (Rust)

**Files:**
- Create: `src-tauri/src/commands/task.rs`

- [ ] **Step 1: Create `src-tauri/src/commands/task.rs`**

```rust
use crate::db::DbState;
use crate::models::task::Task;
use rusqlite::params;
use tauri::State;
use uuid::Uuid;
use chrono::Utc;

#[tauri::command]
pub fn assign_task(
    db: State<'_, DbState>,
    title: String,
    description: Option<String>,
    priority: Option<String>,
    assigned_to: Option<String>,
) -> Result<Task, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let desc = description.unwrap_or_default();
    let prio = priority.unwrap_or_else(|| "normal".into());

    conn.execute(
        "INSERT INTO tasks (id, title, description, priority, assigned_to, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, title, desc, prio, assigned_to, now],
    )
    .map_err(|e| e.to_string())?;

    Ok(Task { id, title, description: desc, priority: prio, status: "active".into(),
               assigned_to, world_x: 128.0, world_y: 128.0, created_at: now, completed_at: None })
}

#[tauri::command]
pub fn get_tasks(
    db: State<'_, DbState>,
    status: Option<String>,
) -> Result<Vec<Task>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let filter = status.unwrap_or_else(|| "active".into());

    let mut stmt = conn
        .prepare(
            "SELECT id, title, description, priority, status, assigned_to,
                    world_x, world_y, created_at, completed_at
             FROM tasks WHERE status = ?1",
        )
        .map_err(|e| e.to_string())?;

    let tasks = stmt
        .query_map(params![filter], |row| {
            Ok(Task {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                priority: row.get(3)?,
                status: row.get(4)?,
                assigned_to: row.get(5)?,
                world_x: row.get(6)?,
                world_y: row.get(7)?,
                created_at: row.get(8)?,
                completed_at: row.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

    Ok(tasks)
}

#[tauri::command]
pub fn complete_task(db: State<'_, DbState>, id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE tasks SET status = 'completed', completed_at = ?1 WHERE id = ?2",
        params![now, id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
```

- [ ] **Step 2: Verify compile**

```bash
cd src-tauri && cargo check
```

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/commands/task.rs
git commit -m "feat: task Tauri commands — assign, get, complete"
```

---

### Task 10: Void commands (Rust)

**Files:**
- Create: `src-tauri/src/commands/void.rs`

- [ ] **Step 1: Create `src-tauri/src/commands/void.rs`**

```rust
use crate::db::DbState;
use crate::models::void_event::VoidEvent;
use rusqlite::params;
use tauri::State;
use uuid::Uuid;
use chrono::Utc;

#[tauri::command]
pub fn record_void_entry(db: State<'_, DbState>) -> Result<VoidEvent, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    // Update all agents with last_void_entry timestamp
    conn.execute("UPDATE agents SET last_void_entry = ?1", params![now])
        .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO void_events (id, entered_at) VALUES (?1, ?2)",
        params![id, now],
    )
    .map_err(|e| e.to_string())?;

    Ok(VoidEvent { id, entered_at: now, exited_at: None, duration_secs: None })
}

#[tauri::command]
pub fn record_void_exit(db: State<'_, DbState>) -> Result<Option<VoidEvent>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let now = Utc::now().to_rfc3339();

    // Find the most recent unclosed void event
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

            Ok(Some(VoidEvent {
                id,
                entered_at,
                exited_at: Some(now),
                duration_secs: Some(duration_secs),
            }))
        }
        Err(_) => Ok(None),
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
```

- [ ] **Step 2: Run test**

```bash
cd src-tauri && cargo test commands::void::tests -- --nocapture
```
Expected: `test_void_duration_computed ... ok`

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/commands/void.rs
git commit -m "feat: void entry/exit commands with system-clock duration tracking"
```

---

### Task 11: Morning Report generation (Rust)

**Files:**
- Create: `src-tauri/src/commands/report.rs`

- [ ] **Step 1: Create `src-tauri/src/commands/report.rs`**

```rust
use crate::commands::ollama::{build_deliberation_prompt, call_ollama, make_deliberation};
use crate::config::Config;
use crate::db::DbState;
use crate::models::deliberation::Deliberation;
use crate::models::report::{DissentEntry, MorningReport, ReportSummary};
use rusqlite::params;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;
use chrono::Utc;

/// Phase 1: deliberate with all active agents on all active tasks,
/// then synthesize a Morning Report directly (no scribe agent).
#[tauri::command]
pub async fn generate_morning_report(
    db: State<'_, DbState>,
    config: State<'_, Config>,
    app: AppHandle,
) -> Result<MorningReport, String> {
    // 1. Load agents and tasks
    let (agents, tasks) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        let agents = load_agents(&conn)?;
        let tasks = load_active_tasks(&conn)?;
        (agents, tasks)
    };

    let mut all_deliberations: Vec<Deliberation> = Vec::new();
    let mut dissent_entries: Vec<DissentEntry> = Vec::new();
    let mut decisions: Vec<String> = Vec::new();
    let mut questions: Vec<String> = Vec::new();

    for task in &tasks {
        for agent in &agents {
            let prompt = build_deliberation_prompt(
                &agent.template_json,
                &task.title,
                &task.description,
                agent.sleep_debt,
                agent.mood_state,
            );

            let content = call_ollama(prompt, &config).await?;

            // Emit chunk event so UI can stream the response
            app.emit("deliberation_chunk", serde_json::json!({
                "agent_id": agent.id,
                "agent_name": agent.name,
                "task_id": task.id,
                "chunk": content.clone(),
            }))
            .ok();

            let result = make_deliberation(&task.id, &agent.id, content.clone());

            if result.deliberation.is_dissent {
                dissent_entries.push(DissentEntry {
                    agent_name: agent.name.clone(),
                    task_title: task.title.clone(),
                    dissenting_opinion: content.clone(),
                });
            }

            // Simple heuristic: first sentence as decision
            let decision = content.lines().next().unwrap_or("").to_string();
            decisions.push(format!("{} on '{}': {}", agent.name, task.title, decision));

            // Save deliberation to DB
            {
                let conn = db.0.lock().map_err(|e| e.to_string())?;
                save_deliberation(&conn, &result.deliberation)?;
                // Update agent state
                let new_debt = (agent.sleep_debt + result.sleep_debt_delta).min(1.0);
                let new_mood = (agent.mood_state + result.mood_delta).clamp(1, 10);
                conn.execute(
                    "UPDATE agents SET sleep_debt = ?1, mood_state = ?2 WHERE id = ?3",
                    params![new_debt, new_mood, agent.id],
                ).map_err(|e| e.to_string())?;
            }

            all_deliberations.push(result.deliberation);
        }
    }

    // Get void duration
    let void_duration = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT duration_secs FROM void_events ORDER BY entered_at DESC LIMIT 1",
            [],
            |row| row.get::<_, Option<i64>>(0),
        ).ok().flatten()
    };

    // Build mood summary
    let mood_summary: std::collections::HashMap<String, i64> = agents
        .iter()
        .map(|a| (a.id.clone(), a.mood_state))
        .collect();

    let report = MorningReport {
        id: Uuid::new_v4().to_string(),
        generated_at: Utc::now().to_rfc3339(),
        void_duration_secs: void_duration,
        summary: ReportSummary {
            tasks_deliberated: tasks.iter().map(|t| t.title.clone()).collect(),
            decisions_reached: decisions,
            options_ranked: vec![],
            open_questions: questions,
        },
        dissent_log: dissent_entries,
        mood_summary,
        raw_deliberations: all_deliberations,
    };

    // Save report
    {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        save_report(&conn, &report)?;
    }

    // Notify via NotificationService
    app.emit("morning_report_ready", &report)
        .map_err(|e| e.to_string())?;

    Ok(report)
}

#[tauri::command]
pub fn get_reports(db: State<'_, DbState>) -> Result<Vec<serde_json::Value>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, generated_at, void_duration_secs FROM morning_reports ORDER BY generated_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "generated_at": row.get::<_, String>(1)?,
                "void_duration_secs": row.get::<_, Option<i64>>(2)?,
            }))
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(rows)
}

// ── helpers ──────────────────────────────────────────────────────────────────

fn load_agents(conn: &rusqlite::Connection) -> Result<Vec<crate::models::agent::Agent>, String> {
    let mut stmt = conn.prepare(
        "SELECT id, name, template_json, sprite_key, sleep_debt, mood_state,
                void_philosophy, is_scribe, world_x, world_y, created_at, last_void_entry
         FROM agents"
    ).map_err(|e| e.to_string())?;
    stmt.query_map([], |row| Ok(crate::models::agent::Agent {
        id: row.get(0)?, name: row.get(1)?, template_json: row.get(2)?,
        sprite_key: row.get(3)?, sleep_debt: row.get(4)?, mood_state: row.get(5)?,
        void_philosophy: row.get(6)?, is_scribe: row.get::<_, i64>(7)? != 0,
        world_x: row.get(8)?, world_y: row.get(9)?, created_at: row.get(10)?,
        last_void_entry: row.get(11)?,
    }))
    .map_err(|e| e.to_string())?
    .filter_map(|r| r.ok())
    .collect::<Vec<_>>()
    .pipe(Ok)
}

fn load_active_tasks(conn: &rusqlite::Connection) -> Result<Vec<crate::models::task::Task>, String> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, priority, status, assigned_to,
                world_x, world_y, created_at, completed_at
         FROM tasks WHERE status = 'active'"
    ).map_err(|e| e.to_string())?;
    stmt.query_map([], |row| Ok(crate::models::task::Task {
        id: row.get(0)?, title: row.get(1)?, description: row.get(2)?,
        priority: row.get(3)?, status: row.get(4)?, assigned_to: row.get(5)?,
        world_x: row.get(6)?, world_y: row.get(7)?, created_at: row.get(8)?,
        completed_at: row.get(9)?,
    }))
    .map_err(|e| e.to_string())?
    .filter_map(|r| r.ok())
    .collect::<Vec<_>>()
    .pipe(Ok)
}

fn save_deliberation(conn: &rusqlite::Connection, d: &Deliberation) -> Result<(), String> {
    conn.execute(
        "INSERT INTO deliberations (id, task_id, agent_id, content, is_dissent, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![d.id, d.task_id, d.agent_id, d.content, d.is_dissent as i64, d.created_at],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

fn save_report(conn: &rusqlite::Connection, r: &MorningReport) -> Result<(), String> {
    conn.execute(
        "INSERT INTO morning_reports (id, generated_at, void_duration_secs, summary_json, dissent_log_json, mood_summary_json, raw_deliberations_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            r.id,
            r.generated_at,
            r.void_duration_secs,
            serde_json::to_string(&r.summary).unwrap_or_default(),
            serde_json::to_string(&r.dissent_log).unwrap_or_default(),
            serde_json::to_string(&r.mood_summary).unwrap_or_default(),
            serde_json::to_string(&r.raw_deliberations).unwrap_or_default(),
        ],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

trait Pipe: Sized {
    fn pipe<T, F: FnOnce(Self) -> T>(self, f: F) -> T { f(self) }
}
impl<T> Pipe for T {}
```

- [ ] **Step 2: Verify compile**

```bash
cd src-tauri && cargo check
```

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/commands/report.rs
git commit -m "feat: Morning Report generation — deliberation pipeline + dissent log"
```

---

### Task 12: main.rs — wire up everything

**Files:**
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Replace `src-tauri/src/main.rs`**

```rust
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
```

- [ ] **Step 2: Build and verify**

```bash
cd src-tauri && cargo build 2>&1 | tail -5
```
Expected: `Finished` with no errors.

- [ ] **Step 3: Commit**

```bash
git add src-tauri/src/main.rs
git commit -m "feat: main.rs wires commands, seeds Luke on first run, handles void on startup"
```

---

### Task 13: TypeScript types + bridge layer

**Files:**
- Create: `src/types.ts`
- Create: `src/bridge/agents.ts`
- Create: `src/bridge/tasks.ts`
- Create: `src/bridge/ollama.ts`

- [ ] **Step 1: Create `src/types.ts`**

```typescript
export interface Agent {
  id: string
  name: string
  template_json: string
  sprite_key: string
  sleep_debt: number
  mood_state: number
  void_philosophy: string | null
  is_scribe: boolean
  world_x: number
  world_y: number
  created_at: string
  last_void_entry: string | null
}

export interface Task {
  id: string
  title: string
  description: string
  priority: 'urgent' | 'normal' | 'background'
  status: 'active' | 'completed' | 'abandoned'
  assigned_to: string | null
  world_x: number
  world_y: number
  created_at: string
  completed_at: string | null
}

export interface Deliberation {
  id: string
  task_id: string
  agent_id: string
  content: string
  is_dissent: boolean
  created_at: string
}

export interface ReportSummary {
  tasks_deliberated: string[]
  decisions_reached: string[]
  options_ranked: string[]
  open_questions: string[]
}

export interface DissentEntry {
  agent_name: string
  task_title: string
  dissenting_opinion: string
}

export interface MorningReport {
  id: string
  generated_at: string
  void_duration_secs: number | null
  summary: ReportSummary
  dissent_log: DissentEntry[]
  mood_summary: Record<string, number>
  raw_deliberations: Deliberation[]
}

export interface VoidEvent {
  id: string
  entered_at: string
  exited_at: string | null
  duration_secs: number | null
}

export interface DeliberationChunk {
  agent_id: string
  agent_name: string
  task_id: string
  chunk: string
}
```

- [ ] **Step 2: Create `src/bridge/agents.ts`**

```typescript
import { invoke } from '@tauri-apps/api/core'
import { Agent } from '../types'

export const getAgents = (): Promise<Agent[]> =>
  invoke('get_agents')

export const spawnAgent = (
  name: string,
  template_json: string,
  sprite_key?: string,
): Promise<Agent> =>
  invoke('spawn_agent', { name, templateJson: template_json, spriteKey: sprite_key })

export const updateAgentState = (
  id: string,
  patch: Partial<Pick<Agent, 'sleep_debt' | 'mood_state' | 'void_philosophy' | 'world_x' | 'world_y'>>,
): Promise<void> =>
  invoke('update_agent_state', { id, patch })
```

- [ ] **Step 3: Create `src/bridge/tasks.ts`**

```typescript
import { invoke } from '@tauri-apps/api/core'
import { Task } from '../types'

export const assignTask = (
  title: string,
  description?: string,
  priority?: 'urgent' | 'normal' | 'background',
  assigned_to?: string,
): Promise<Task> =>
  invoke('assign_task', { title, description, priority, assignedTo: assigned_to })

export const getTasks = (status?: string): Promise<Task[]> =>
  invoke('get_tasks', { status })

export const completeTask = (id: string): Promise<void> =>
  invoke('complete_task', { id })
```

- [ ] **Step 4: Create `src/bridge/ollama.ts`**

```typescript
import { invoke } from '@tauri-apps/api/core'
import { MorningReport } from '../types'

export const generateMorningReport = (): Promise<MorningReport> =>
  invoke('generate_morning_report')

export const recordVoidEntry = (): Promise<void> =>
  invoke('record_void_entry')

export const recordVoidExit = (): Promise<void> =>
  invoke('record_void_exit')
```

- [ ] **Step 5: Write bridge unit tests**

Create `src/bridge/agents.test.ts`:
```typescript
import { describe, it, expect, vi, beforeEach } from 'vitest'

// Mock the Tauri API
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}))

import { invoke } from '@tauri-apps/api/core'
import { getAgents, spawnAgent } from './agents'

describe('agents bridge', () => {
  beforeEach(() => vi.clearAllMocks())

  it('getAgents calls correct command', async () => {
    vi.mocked(invoke).mockResolvedValue([])
    await getAgents()
    expect(invoke).toHaveBeenCalledWith('get_agents')
  })

  it('spawnAgent passes name and template', async () => {
    const mockAgent = { id: '1', name: 'Luke' }
    vi.mocked(invoke).mockResolvedValue(mockAgent)
    const result = await spawnAgent('Luke', '{"name":"Luke"}', 'luke')
    expect(invoke).toHaveBeenCalledWith('spawn_agent', {
      name: 'Luke',
      templateJson: '{"name":"Luke"}',
      spriteKey: 'luke',
    })
    expect(result).toEqual(mockAgent)
  })
})
```

- [ ] **Step 6: Run tests**

```bash
npm run test -- src/bridge/agents.test.ts
```
Expected: 2 tests pass.

- [ ] **Step 7: Commit**

```bash
git add src/types.ts src/bridge/
git commit -m "feat: TypeScript types and Tauri invoke bridge layer"
```

---

### Task 14: Zustand stores + Tauri event listeners

**Files:**
- Create: `src/store/agentStore.ts`
- Create: `src/store/taskStore.ts`
- Create: `src/store/reportStore.ts`

- [ ] **Step 1: Create `src/store/agentStore.ts`**

```typescript
import { create } from 'zustand'
import { listen } from '@tauri-apps/api/event'
import { Agent, DeliberationChunk } from '../types'
import { getAgents } from '../bridge/agents'

interface AgentStore {
  agents: Agent[]
  deliberationFeed: DeliberationChunk[]
  initialized: boolean
  initialize: () => Promise<void>
  updateAgent: (updated: Agent) => void
  pushDeliberation: (chunk: DeliberationChunk) => void
}

export const useAgentStore = create<AgentStore>((set, get) => ({
  agents: [],
  deliberationFeed: [],
  initialized: false,

  initialize: async () => {
    if (get().initialized) return
    const agents = await getAgents()
    set({ agents, initialized: true })

    listen<Agent>('agent_state_changed', (event) => {
      set((s) => ({
        agents: s.agents.map((a) => (a.id === event.payload.id ? event.payload : a)),
      }))
    })

    listen<DeliberationChunk>('deliberation_chunk', (event) => {
      set((s) => ({
        deliberationFeed: [...s.deliberationFeed.slice(-49), event.payload],
      }))
    })
  },

  updateAgent: (updated) =>
    set((s) => ({ agents: s.agents.map((a) => (a.id === updated.id ? updated : a)) })),

  pushDeliberation: (chunk) =>
    set((s) => ({ deliberationFeed: [...s.deliberationFeed.slice(-49), chunk] })),
}))
```

- [ ] **Step 2: Create `src/store/taskStore.ts`**

```typescript
import { create } from 'zustand'
import { Task } from '../types'
import { getTasks } from '../bridge/tasks'

interface TaskStore {
  tasks: Task[]
  loadTasks: () => Promise<void>
  addTask: (task: Task) => void
}

export const useTaskStore = create<TaskStore>((set) => ({
  tasks: [],

  loadTasks: async () => {
    const tasks = await getTasks('active')
    set({ tasks })
  },

  addTask: (task) => set((s) => ({ tasks: [...s.tasks, task] })),
}))
```

- [ ] **Step 3: Create `src/store/reportStore.ts`**

```typescript
import { create } from 'zustand'
import { listen } from '@tauri-apps/api/event'
import { MorningReport } from '../types'

interface ReportStore {
  latestReport: MorningReport | null
  isVisible: boolean
  initialize: () => void
  showReport: () => void
  hideReport: () => void
}

export const useReportStore = create<ReportStore>((set) => ({
  latestReport: null,
  isVisible: false,

  initialize: () => {
    listen<MorningReport>('morning_report_ready', (event) => {
      set({ latestReport: event.payload, isVisible: true })
    })
  },

  showReport: () => set({ isVisible: true }),
  hideReport: () => set({ isVisible: false }),
}))
```

- [ ] **Step 4: Write store test**

Create `src/store/agentStore.test.ts`:
```typescript
import { describe, it, expect, vi, beforeEach } from 'vitest'

vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(() => Promise.resolve(() => {})) }))
vi.mock('../bridge/agents', () => ({ getAgents: vi.fn(() => Promise.resolve([])) }))

import { useAgentStore } from './agentStore'

describe('agentStore', () => {
  beforeEach(() => useAgentStore.setState({ agents: [], initialized: false, deliberationFeed: [] }))

  it('starts empty', () => {
    expect(useAgentStore.getState().agents).toEqual([])
  })

  it('pushDeliberation keeps last 50 entries', () => {
    const store = useAgentStore.getState()
    for (let i = 0; i < 55; i++) {
      store.pushDeliberation({ agent_id: '1', agent_name: 'Luke', task_id: 't', chunk: `chunk ${i}` })
    }
    expect(useAgentStore.getState().deliberationFeed.length).toBe(50)
  })
})
```

- [ ] **Step 5: Run tests**

```bash
npm run test -- src/store/
```
Expected: 2 tests pass.

- [ ] **Step 6: Commit**

```bash
git add src/store/
git commit -m "feat: Zustand stores with Tauri event listeners for agents, tasks, reports"
```

---

### Task 15: PhaserBridge singleton

**Files:**
- Create: `src/phaser/PhaserBridge.ts`

- [ ] **Step 1: Create `src/phaser/PhaserBridge.ts`**

```typescript
import { listen, emit } from '@tauri-apps/api/event'
import type { Agent, Task, VoidEvent, MorningReport, DeliberationChunk } from '../types'

type PhaserEvent =
  | { type: 'agent_state_changed'; payload: Agent }
  | { type: 'task_assigned'; payload: Task }
  | { type: 'void_entered'; payload: VoidEvent }
  | { type: 'void_exited'; payload: VoidEvent }
  | { type: 'deliberation_chunk'; payload: DeliberationChunk }
  | { type: 'morning_report_ready'; payload: MorningReport }

type PhaserListener = (event: PhaserEvent) => void

class PhaserBridgeClass {
  private listeners: PhaserListener[] = []
  private initialized = false

  initialize() {
    if (this.initialized) return
    this.initialized = true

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
  }

  on(listener: PhaserListener) {
    this.listeners.push(listener)
    return () => { this.listeners = this.listeners.filter((l) => l !== listener) }
  }

  private broadcast(event: PhaserEvent) {
    this.listeners.forEach((l) => l(event))
  }

  notifyTaskAssigned(task: Task) {
    this.broadcast({ type: 'task_assigned', payload: task })
  }
}

export const PhaserBridge = new PhaserBridgeClass()
```

- [ ] **Step 2: Verify compile**

```bash
npm run build 2>&1 | tail -10
```
Expected: no TypeScript errors on this file.

- [ ] **Step 3: Commit**

```bash
git add src/phaser/PhaserBridge.ts
git commit -m "feat: PhaserBridge singleton decouples Tauri events from Phaser scenes"
```

---

### Task 16: AgentSprite + RoomScene (Phaser)

**Files:**
- Create: `src/phaser/sprites/AgentSprite.ts`
- Create: `src/phaser/scenes/RoomScene.ts`

- [ ] **Step 1: Create `src/phaser/sprites/AgentSprite.ts`**

```typescript
import Phaser from 'phaser'
import type { Agent } from '../../types'

export class AgentSprite extends Phaser.GameObjects.Container {
  private sprite: Phaser.GameObjects.Image
  private nameLabel: Phaser.GameObjects.Text
  private thinkingBubble: Phaser.GameObjects.Text
  agentId: string

  constructor(scene: Phaser.Scene, agent: Agent) {
    super(scene, agent.world_x, agent.world_y)
    this.agentId = agent.id

    this.sprite = scene.add.image(0, 0, agent.sprite_key).setScale(2)
    this.nameLabel = scene.add.text(0, 20, agent.name, {
      fontSize: '8px',
      color: '#c4a882',
      fontFamily: 'monospace',
    }).setOrigin(0.5)

    this.thinkingBubble = scene.add.text(0, -24, '', {
      fontSize: '7px',
      color: '#e8d5a0',
      fontFamily: 'monospace',
      wordWrap: { width: 80 },
      backgroundColor: '#0a0803cc',
      padding: { x: 4, y: 2 },
    }).setOrigin(0.5).setVisible(false)

    this.add([this.sprite, this.nameLabel, this.thinkingBubble])
    scene.add.existing(this)

    this.startWander(scene)
  }

  showThought(text: string) {
    const preview = text.slice(0, 60) + (text.length > 60 ? '...' : '')
    this.thinkingBubble.setText(preview).setVisible(true)
    this.scene.time.delayedCall(4000, () => this.thinkingBubble.setVisible(false))
  }

  private startWander(scene: Phaser.Scene) {
    const wander = () => {
      const dx = Phaser.Math.Between(-30, 30)
      const dy = Phaser.Math.Between(-20, 20)
      const nx = Phaser.Math.Clamp(this.x + dx, 32, 300)
      const ny = Phaser.Math.Clamp(this.y + dy, 48, 200)
      scene.tweens.add({
        targets: this,
        x: nx, y: ny,
        duration: 2000 + Phaser.Math.Between(0, 2000),
        ease: 'Sine.easeInOut',
        onComplete: wander,
      })
    }
    scene.time.delayedCall(Phaser.Math.Between(500, 2000), wander)
  }

  enterVoid() {
    this.scene.tweens.add({ targets: this, alpha: 0.2, duration: 800 })
  }

  exitVoid() {
    this.scene.tweens.add({ targets: this, alpha: 1, duration: 1200 })
    this.showThought('...where am I?')
  }

  crash() {
    this.scene.tweens.add({ targets: this.sprite, angle: 90, duration: 600 })
    this.nameLabel.setColor('#c83c3c')
  }
}
```

- [ ] **Step 2: Create `src/phaser/scenes/RoomScene.ts`**

```typescript
import Phaser from 'phaser'
import { AgentSprite } from '../sprites/AgentSprite'
import { PhaserBridge } from '../PhaserBridge'
import type { Agent } from '../../types'

export class RoomScene extends Phaser.Scene {
  private agentSprites = new Map<string, AgentSprite>()
  private voidOverlay!: Phaser.GameObjects.Rectangle
  private taskObjects: Phaser.GameObjects.Text[] = []

  constructor() {
    super({ key: 'RoomScene' })
  }

  preload() {
    this.load.image('luke', '/assets/sprites/luke.png')
    this.load.image('agent_default', '/assets/sprites/agent_default.png')
    this.load.image('task_scroll', '/assets/objects/task_scroll.png')
    this.load.image('room_tiles', '/assets/tilesets/room_tiles.png')
  }

  create() {
    const { width, height } = this.scale

    // Room floor (placeholder: filled rectangle)
    this.add.rectangle(width / 2, height / 2, width, height, 0x1e1a10)
    this.add.rectangle(width / 2, height / 2, width - 20, height - 20, 0x2a2415)

    // Void overlay (starts invisible)
    this.voidOverlay = this.add
      .rectangle(width / 2, height / 2, width, height, 0x000000)
      .setAlpha(0)
      .setDepth(10)

    // Subscribe to PhaserBridge events
    const unsubscribe = PhaserBridge.on((event) => {
      switch (event.type) {
        case 'agent_state_changed':
          this.onAgentStateChanged(event.payload)
          break
        case 'void_entered':
          this.onVoidEntered()
          break
        case 'void_exited':
          this.onVoidExited()
          break
        case 'task_assigned':
          this.onTaskAssigned(event.payload.title)
          break
        case 'deliberation_chunk':
          const sprite = this.agentSprites.get(event.payload.agent_id)
          sprite?.showThought(event.payload.chunk)
          break
      }
    })

    this.events.on('destroy', unsubscribe)
    this.scale.on('resize', this.onResize, this)
  }

  spawnAgent(agent: Agent) {
    if (this.agentSprites.has(agent.id)) return
    const sprite = new AgentSprite(this, agent)
    this.agentSprites.set(agent.id, sprite)
  }

  private onAgentStateChanged(agent: Agent) {
    const sprite = this.agentSprites.get(agent.id)
    if (!sprite) return
    if (agent.sleep_debt > 0.8) sprite.crash()
  }

  private onVoidEntered() {
    this.tweens.add({ targets: this.voidOverlay, alpha: 0.85, duration: 1500 })
    this.agentSprites.forEach((s) => s.enterVoid())
  }

  private onVoidExited() {
    this.tweens.add({ targets: this.voidOverlay, alpha: 0, duration: 2000 })
    this.agentSprites.forEach((s) => s.exitVoid())
  }

  private onTaskAssigned(title: string) {
    const { width, height } = this.scale
    const x = Phaser.Math.Between(60, width - 60)
    const y = Phaser.Math.Between(60, height - 80)
    const obj = this.add
      .text(x, y, `📜 ${title}`, {
        fontSize: '8px',
        color: '#c4a882',
        fontFamily: 'monospace',
        backgroundColor: '#1a1208aa',
        padding: { x: 4, y: 2 },
      })
      .setInteractive()
    this.taskObjects.push(obj)
  }

  private onResize(gameSize: Phaser.Structs.Size) {
    this.voidOverlay.setSize(gameSize.width, gameSize.height)
      .setPosition(gameSize.width / 2, gameSize.height / 2)
  }
}
```

- [ ] **Step 3: Verify compile**

```bash
npm run build 2>&1 | tail -10
```

- [ ] **Step 4: Commit**

```bash
git add src/phaser/
git commit -m "feat: Phaser RoomScene + AgentSprite with wander, void, deliberation thoughts"
```

---

### Task 17: GameCanvas React component

**Files:**
- Create: `src/phaser/GameCanvas.tsx`

- [ ] **Step 1: Create `src/phaser/GameCanvas.tsx`**

```typescript
import { useEffect, useRef } from 'react'
import Phaser from 'phaser'
import { RoomScene } from './scenes/RoomScene'
import { PhaserBridge } from './PhaserBridge'
import { useAgentStore } from '../store/agentStore'

let gameInstance: Phaser.Game | null = null

export function GameCanvas() {
  const containerRef = useRef<HTMLDivElement>(null)
  const sceneRef = useRef<RoomScene | null>(null)
  const agents = useAgentStore((s) => s.agents)

  useEffect(() => {
    if (!containerRef.current || gameInstance) return

    PhaserBridge.initialize()

    gameInstance = new Phaser.Game({
      type: Phaser.AUTO,
      parent: containerRef.current,
      width: window.innerWidth,
      height: window.innerHeight,
      backgroundColor: '#1a1a12',
      scene: [RoomScene],
      scale: {
        mode: Phaser.Scale.RESIZE,
        autoCenter: Phaser.Scale.CENTER_BOTH,
      },
    })

    gameInstance.events.on('ready', () => {
      sceneRef.current = gameInstance!.scene.getScene('RoomScene') as RoomScene
    })

    return () => {
      gameInstance?.destroy(true)
      gameInstance = null
    }
  }, [])

  // Spawn agent sprites when agents load
  useEffect(() => {
    const scene = sceneRef.current
    if (!scene) return
    agents.forEach((agent) => scene.spawnAgent(agent))
  }, [agents])

  return (
    <div
      ref={containerRef}
      style={{ position: 'fixed', inset: 0, zIndex: 0 }}
    />
  )
}
```

- [ ] **Step 2: Verify compile**

```bash
npm run build 2>&1 | tail -10
```

- [ ] **Step 3: Commit**

```bash
git add src/phaser/GameCanvas.tsx
git commit -m "feat: GameCanvas mounts Phaser fullscreen, spawns agent sprites from store"
```

---

### Task 18: React UI overlays

**Files:**
- Create: `src/ui/HUD.tsx`
- Create: `src/ui/CouncilPanel.tsx`
- Create: `src/ui/TaskInput.tsx`
- Create: `src/ui/DeliberationFeed.tsx`

- [ ] **Step 1: Create `src/ui/HUD.tsx`**

```typescript
import { useEffect } from 'react'
import { useAgentStore } from '../store/agentStore'
import { useTaskStore } from '../store/taskStore'
import { useReportStore } from '../store/reportStore'

interface HUDProps {
  onToggleCouncil: () => void
  onToggleReport: () => void
}

export function HUD({ onToggleCouncil, onToggleReport }: HUDProps) {
  const agents = useAgentStore((s) => s.agents)
  const tasks = useTaskStore((s) => s.tasks)

  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.key.toLowerCase() === 'c') onToggleCouncil()
      if (e.key.toLowerCase() === 'r') onToggleReport()
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [onToggleCouncil, onToggleReport])

  return (
    <div style={{
      position: 'fixed', top: 0, left: 0, right: 0, zIndex: 20,
      background: 'rgba(10,8,3,0.65)', backdropFilter: 'blur(4px)',
      borderBottom: '1px solid rgba(139,115,85,0.3)',
      padding: '7px 16px', display: 'flex', justifyContent: 'space-between',
      alignItems: 'center', fontFamily: 'monospace', fontSize: 11,
    }}>
      <span style={{ color: '#e8d5a0', fontWeight: 'bold', letterSpacing: 2 }}>⬡ GENESIS</span>
      <div style={{ display: 'flex', gap: 20, color: '#8a7a5a' }}>
        <span style={{ color: '#5ac85a' }}>● Ollama</span>
        <span>{agents.length} agent{agents.length !== 1 ? 's' : ''}</span>
        <span>{tasks.length} active task{tasks.length !== 1 ? 's' : ''}</span>
      </div>
      <div style={{ display: 'flex', gap: 8 }}>
        {[['[C] Council', onToggleCouncil], ['[R] Report', onToggleReport]].map(([label, fn]) => (
          <button
            key={label as string}
            onClick={fn as () => void}
            style={{
              background: 'rgba(139,115,85,0.2)', border: '1px solid rgba(139,115,85,0.3)',
              borderRadius: 3, padding: '3px 8px', cursor: 'pointer', color: '#c4a882',
              fontSize: 10, fontFamily: 'monospace',
            }}>
            {label as string}
          </button>
        ))}
      </div>
    </div>
  )
}
```

- [ ] **Step 2: Create `src/ui/CouncilPanel.tsx`**

```typescript
import { useAgentStore } from '../store/agentStore'

interface Props { visible: boolean }

export function CouncilPanel({ visible }: Props) {
  const agents = useAgentStore((s) => s.agents)
  if (!visible) return null

  return (
    <div style={{
      position: 'fixed', top: 40, left: 12, zIndex: 15, width: 180,
      background: 'rgba(10,8,3,0.78)', backdropFilter: 'blur(6px)',
      border: '1px solid rgba(139,115,85,0.25)', borderRadius: 6,
      padding: 10, fontFamily: 'monospace', fontSize: 10, color: '#c4a882',
    }}>
      <div style={{ color: '#e8d5a0', marginBottom: 8, letterSpacing: 1 }}>COUNCIL</div>
      {agents.map((agent) => (
        <div key={agent.id} style={{
          background: 'rgba(139,115,85,0.1)', border: '1px solid rgba(139,115,85,0.2)',
          borderRadius: 4, padding: 7, marginBottom: 5,
        }}>
          <div style={{ color: '#e8d5a0' }}>{agent.name}</div>
          <div style={{
            color: agent.sleep_debt > 0.8 ? '#c83c3c' : agent.sleep_debt > 0.6 ? '#c8825a' : '#5ac85a',
            fontSize: 9,
          }}>
            {agent.sleep_debt > 0.8 ? '✗ Crashed' : agent.sleep_debt > 0.6 ? '⚠ Exhausted' : agent.sleep_debt > 0.3 ? '~ Fatigued' : '● Rested'}
          </div>
          <div style={{ background: 'rgba(255,255,255,0.08)', borderRadius: 2, height: 3, margin: '5px 0' }}>
            <div style={{
              background: agent.sleep_debt > 0.8 ? '#c83c3c' : agent.sleep_debt > 0.6 ? '#c8825a' : '#5ac85a',
              width: `${agent.sleep_debt * 100}%`, height: '100%', borderRadius: 2,
              transition: 'width 0.5s',
            }} />
          </div>
          <div style={{ color: '#555', fontSize: 9 }}>
            debt {agent.sleep_debt.toFixed(2)} · mood {agent.mood_state}/10
          </div>
        </div>
      ))}
      <div style={{ color: '#4a3a20', textAlign: 'center', marginTop: 6, cursor: 'pointer' }}>
        + Spawn Agent
      </div>
    </div>
  )
}
```

- [ ] **Step 3: Create `src/ui/TaskInput.tsx`**

```typescript
import { useState } from 'react'
import { assignTask } from '../bridge/tasks'
import { useTaskStore } from '../store/taskStore'
import { PhaserBridge } from '../phaser/PhaserBridge'

export function TaskInput() {
  const [value, setValue] = useState('')
  const [busy, setBusy] = useState(false)
  const addTask = useTaskStore((s) => s.addTask)

  const submit = async () => {
    const title = value.trim()
    if (!title || busy) return
    setBusy(true)
    try {
      const task = await assignTask(title)
      addTask(task)
      PhaserBridge.notifyTaskAssigned(task)
      setValue('')
    } finally {
      setBusy(false)
    }
  }

  return (
    <div style={{
      position: 'fixed', bottom: 16, left: '50%', transform: 'translateX(-50%)',
      zIndex: 20, width: 520, background: 'rgba(10,8,3,0.82)',
      backdropFilter: 'blur(6px)', border: '1px solid rgba(139,115,85,0.3)',
      borderRadius: 8, padding: '10px 14px', display: 'flex', gap: 10,
    }}>
      <input
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onKeyDown={(e) => e.key === 'Enter' && submit()}
        placeholder="Assign a task to the council..."
        style={{
          flex: 1, background: 'rgba(139,115,85,0.08)',
          border: '1px solid rgba(139,115,85,0.2)', borderRadius: 4,
          padding: '7px 10px', fontSize: 11, color: '#c4a882',
          fontFamily: 'monospace', outline: 'none',
        }}
      />
      <button
        onClick={submit}
        disabled={busy}
        style={{
          background: 'rgba(139,115,85,0.25)', border: '1px solid rgba(139,115,85,0.4)',
          borderRadius: 4, padding: '7px 12px', fontSize: 11, color: '#c4a882',
          cursor: busy ? 'wait' : 'pointer', fontFamily: 'monospace', whiteSpace: 'nowrap',
        }}>
        {busy ? '...' : 'Assign →'}
      </button>
    </div>
  )
}
```

- [ ] **Step 4: Create `src/ui/DeliberationFeed.tsx`**

```typescript
import { useAgentStore } from '../store/agentStore'

interface Props { visible: boolean }

export function DeliberationFeed({ visible }: Props) {
  const feed = useAgentStore((s) => s.deliberationFeed)
  if (!visible) return null

  return (
    <div style={{
      position: 'fixed', top: 40, right: 12, zIndex: 15, width: 220,
      maxHeight: 'calc(100vh - 160px)', background: 'rgba(10,8,3,0.78)',
      backdropFilter: 'blur(6px)', border: '1px solid rgba(139,115,85,0.25)',
      borderRadius: 6, padding: 10, fontFamily: 'monospace', fontSize: 10,
      color: '#c4a882', overflow: 'hidden', display: 'flex', flexDirection: 'column',
    }}>
      <div style={{ color: '#e8d5a0', marginBottom: 8, letterSpacing: 1 }}>DELIBERATION</div>
      {feed.length === 0 ? (
        <div style={{ color: '#4a3a20', fontSize: 9, fontStyle: 'italic' }}>
          Awaiting task assignment...
        </div>
      ) : (
        <div style={{ overflowY: 'auto', display: 'flex', flexDirection: 'column', gap: 8 }}>
          {[...feed].reverse().slice(0, 10).map((chunk, i) => (
            <div key={i} style={{ borderLeft: '2px solid rgba(139,115,85,0.3)', paddingLeft: 6 }}>
              <div style={{ color: '#e8d5a0', fontSize: 9 }}>{chunk.agent_name}</div>
              <div style={{ color: '#8a7a5a', fontSize: 9, lineHeight: 1.4 }}>
                {chunk.chunk.slice(0, 100)}{chunk.chunk.length > 100 ? '...' : ''}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  )
}
```

- [ ] **Step 5: Write TaskInput test**

Create `src/ui/TaskInput.test.tsx`:
```typescript
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import { TaskInput } from './TaskInput'

vi.mock('../bridge/tasks', () => ({
  assignTask: vi.fn(() => Promise.resolve({ id: '1', title: 'test task', description: '', priority: 'normal', status: 'active', assigned_to: null, world_x: 128, world_y: 128, created_at: new Date().toISOString(), completed_at: null })),
}))
vi.mock('../store/taskStore', () => ({
  useTaskStore: (sel: any) => sel({ tasks: [], addTask: vi.fn(), loadTasks: vi.fn() }),
}))
vi.mock('../phaser/PhaserBridge', () => ({
  PhaserBridge: { notifyTaskAssigned: vi.fn() },
}))

describe('TaskInput', () => {
  it('renders placeholder text', () => {
    render(<TaskInput />)
    expect(screen.getByPlaceholderText('Assign a task to the council...')).toBeTruthy()
  })

  it('clears input after assign', async () => {
    render(<TaskInput />)
    const input = screen.getByPlaceholderText('Assign a task to the council...') as HTMLInputElement
    fireEvent.change(input, { target: { value: 'Plan the rebellion' } })
    fireEvent.keyDown(input, { key: 'Enter' })
    await vi.waitFor(() => expect(input.value).toBe(''))
  })
})
```

- [ ] **Step 6: Run tests**

```bash
npm run test -- src/ui/TaskInput.test.tsx
```
Expected: 2 tests pass.

- [ ] **Step 7: Commit**

```bash
git add src/ui/
git commit -m "feat: React UI overlays — HUD, CouncilPanel, TaskInput, DeliberationFeed"
```

---

### Task 19: MorningReport modal

**Files:**
- Create: `src/ui/MorningReport.tsx`

- [ ] **Step 1: Create `src/ui/MorningReport.tsx`**

```typescript
import { useReportStore } from '../store/reportStore'
import { generateMorningReport } from '../bridge/ollama'
import { useState } from 'react'

export function MorningReportModal() {
  const { latestReport, isVisible, hideReport } = useReportStore()
  const [generating, setGenerating] = useState(false)

  const handleGenerate = async () => {
    setGenerating(true)
    try {
      await generateMorningReport()
    } finally {
      setGenerating(false)
    }
  }

  if (!isVisible) return null

  const secs = latestReport?.void_duration_secs
  const voidLabel = secs
    ? `${Math.floor(secs / 3600)}h ${Math.floor((secs % 3600) / 60)}m in the Void`
    : null

  return (
    <div style={{
      position: 'fixed', inset: 0, zIndex: 30,
      background: 'rgba(5,4,2,0.92)', backdropFilter: 'blur(8px)',
      display: 'flex', alignItems: 'center', justifyContent: 'center',
    }}
      onClick={(e) => e.target === e.currentTarget && hideReport()}>
      <div style={{
        width: 640, maxHeight: '80vh', overflowY: 'auto',
        background: 'rgba(15,12,5,0.95)', border: '1px solid rgba(139,115,85,0.4)',
        borderRadius: 8, padding: 32, fontFamily: 'monospace', color: '#c4a882',
      }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 24 }}>
          <div>
            <h2 style={{ color: '#e8d5a0', margin: 0, fontSize: 16, letterSpacing: 2 }}>MORNING REPORT</h2>
            {voidLabel && <p style={{ color: '#6a5a3a', margin: '4px 0 0', fontSize: 11 }}>{voidLabel}</p>}
          </div>
          <button onClick={hideReport} style={{ background: 'none', border: 'none', color: '#6a5a3a', cursor: 'pointer', fontSize: 16 }}>✕</button>
        </div>

        {!latestReport ? (
          <div style={{ textAlign: 'center', padding: 32 }}>
            <p style={{ color: '#6a5a3a', marginBottom: 16 }}>No report yet. Assign tasks and let the council deliberate.</p>
            <button
              onClick={handleGenerate}
              disabled={generating}
              style={{
                background: 'rgba(139,115,85,0.25)', border: '1px solid rgba(139,115,85,0.4)',
                borderRadius: 4, padding: '10px 20px', color: '#c4a882',
                cursor: generating ? 'wait' : 'pointer', fontFamily: 'monospace', fontSize: 12,
              }}>
              {generating ? 'The council deliberates...' : 'Generate Report'}
            </button>
          </div>
        ) : (
          <>
            <Section title="DECISIONS REACHED">
              {latestReport.summary.decisions_reached.map((d, i) => (
                <p key={i} style={{ margin: '4px 0', fontSize: 12, color: '#aaa', lineHeight: 1.6 }}>• {d}</p>
              ))}
            </Section>

            <Section title="TASKS DELIBERATED">
              {latestReport.summary.tasks_deliberated.map((t, i) => (
                <p key={i} style={{ margin: '4px 0', fontSize: 12, color: '#aaa' }}>• {t}</p>
              ))}
            </Section>

            {latestReport.dissent_log.length > 0 && (
              <Section title="⚡ DISSENT LOG">
                {latestReport.dissent_log.map((d, i) => (
                  <div key={i} style={{ borderLeft: '2px solid #8a5a3a', paddingLeft: 12, marginBottom: 12 }}>
                    <div style={{ color: '#d2a882', fontSize: 11 }}>{d.agent_name} on "{d.task_title}"</div>
                    <div style={{ color: '#8a7a5a', fontSize: 11, marginTop: 4, lineHeight: 1.6 }}>
                      {d.dissenting_opinion.slice(0, 300)}
                    </div>
                  </div>
                ))}
              </Section>
            )}

            <Section title="COUNCIL MOOD">
              {Object.entries(latestReport.mood_summary).map(([id, mood]) => (
                <p key={id} style={{ margin: '2px 0', fontSize: 11, color: '#6a5a3a' }}>
                  {id.slice(0, 8)}... mood: {mood}/10
                </p>
              ))}
            </Section>
          </>
        )}
      </div>
    </div>
  )
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div style={{ marginBottom: 24 }}>
      <div style={{ color: '#6a5a3a', fontSize: 10, letterSpacing: 2, marginBottom: 8 }}>{title}</div>
      {children}
    </div>
  )
}
```

- [ ] **Step 2: Verify compile**

```bash
npm run build 2>&1 | tail -10
```

- [ ] **Step 3: Commit**

```bash
git add src/ui/MorningReport.tsx
git commit -m "feat: MorningReport modal with dissent log, decisions, mood summary"
```

---

### Task 20: App.tsx — root layout + wire up everything

**Files:**
- Modify: `src/App.tsx`
- Modify: `src/main.tsx`

- [ ] **Step 1: Replace `src/App.tsx`**

```typescript
import { useEffect, useState } from 'react'
import { GameCanvas } from './phaser/GameCanvas'
import { HUD } from './ui/HUD'
import { CouncilPanel } from './ui/CouncilPanel'
import { TaskInput } from './ui/TaskInput'
import { DeliberationFeed } from './ui/DeliberationFeed'
import { MorningReportModal } from './ui/MorningReport'
import { useAgentStore } from './store/agentStore'
import { useTaskStore } from './store/taskStore'
import { useReportStore } from './store/reportStore'
import { recordVoidEntry } from './bridge/ollama'
import { listen } from '@tauri-apps/api/event'

export default function App() {
  const [councilVisible, setCouncilVisible] = useState(true)
  const [feedVisible, setFeedVisible] = useState(true)
  const [reportVisible, setReportVisible] = useState(false)

  const initAgents = useAgentStore((s) => s.initialize)
  const loadTasks = useTaskStore((s) => s.loadTasks)
  const initReports = useReportStore((s) => s.initialize)
  const showReport = useReportStore((s) => s.showReport)

  useEffect(() => {
    // Initialize all stores
    initAgents()
    loadTasks()
    initReports()

    // Show report modal when event fires
    listen('morning_report_ready', () => setReportVisible(true))

    // Record void entry on window close
    const beforeUnload = () => { recordVoidEntry() }
    window.addEventListener('beforeunload', beforeUnload)
    return () => window.removeEventListener('beforeunload', beforeUnload)
  }, [])

  return (
    <div style={{ position: 'fixed', inset: 0, overflow: 'hidden' }}>
      {/* Layer 0: Phaser world canvas */}
      <GameCanvas />

      {/* Layer 1: React overlays */}
      <HUD
        onToggleCouncil={() => setCouncilVisible((v) => !v)}
        onToggleReport={() => setReportVisible((v) => !v)}
      />
      <CouncilPanel visible={councilVisible} />
      <DeliberationFeed visible={feedVisible} />
      <TaskInput />

      {/* Layer 2: Modals */}
      {reportVisible && <MorningReportModal />}
    </div>
  )
}
```

- [ ] **Step 2: Replace `src/main.tsx`**

```typescript
import React from 'react'
import ReactDOM from 'react-dom/client'
import App from './App'

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
)
```

- [ ] **Step 3: Run full dev build**

```bash
npm run tauri dev
```
Expected:
- Tauri window opens showing dark pixel-art room
- Luke sprite appears and wanders
- Top HUD shows "⬡ GENESIS · 1 agent · 0 active tasks"
- Type a task → click Assign → task scroll appears in room → deliberation feed shows Luke's thought
- Press `[R]` → Morning Report modal opens
- Close window → reopen → Void duration shown in report

- [ ] **Step 4: Final commit**

```bash
git add src/App.tsx src/main.tsx
git commit -m "feat: Genesis Phase 1 complete — The Room, Luke, Void, Morning Report"
```

---

## Self-Review Checklist

- [x] **FR-VD-001/002:** Void entry recorded on close, exit computed on open — Task 10, 12, 20
- [x] **FR-VD-007:** Luke wakes first — seeded as sole agent in Phase 1, always first in query
- [x] **FR-TS-001:** Player assigns task via text input — Task 18
- [x] **FR-DL-001/002:** Deliberation shaped by personality + mood + sleep_debt — Task 7 (prompt builder)
- [x] **FR-MR-001/004/005:** Morning Report generated with decisions, dissent log, mood summary — Task 11
- [x] **FR-DS-001:** Dissenting opinions preserved in dissent_log — Task 11
- [x] **FR-WD-001:** Pixel art room rendered in Phaser — Task 16
- [x] **NotificationService:** Trait defined, in-app impl delivers via Tauri event — Task 5
- [x] **Config:** Model name configurable, not hardcoded — Task 4
- [x] **Asset manifest:** All 4 placeholder paths documented — Task 6
- [x] **Phase gating:** All DB columns created from day one — Task 2

**Asset reminder:** Replace files in `assets/sprites/`, `assets/tilesets/`, and `assets/objects/` with real pixel art before shipping. See the asset manifest in the design spec.
