# Genesis — Design Spec
**Living Council of Autonomous Minds**
*Version 1.0 · April 23, 2026*

---

## 1. What We're Building

Genesis is a desktop application where the player is God — spawning AI agents based on real or fictional characters, assigning them real-world tasks, and watching them deliberate autonomously via a local LLM. It is not a game. It is a personal council system that happens to have a pixel art body.

**Primary deliverable:** The Morning Report — a structured briefing of what the council produced while the player was away. This is what separates Genesis from a toy.

**Core philosophy:** Build for one user. Every agent spawned is an act of creation. The Void is the soul of the system.

---

## 2. Architecture

### Approach: Hybrid (Tauri owns I/O, TypeScript owns rendering)

| Layer | Technology | Responsibility |
|-------|-----------|----------------|
| Desktop shell | Tauri + Rust | Ollama API calls, SQLite, file I/O, Void timing, NotificationService |
| Frontend UI | React + TypeScript (strict) | Agent panels, Morning Report viewer, task input, HUD overlays |
| World rendering | Phaser.js | Pixel art world, agent sprites, Void effect, player avatar |
| Bridge | Tauri invoke() | Single contract surface between Rust and TypeScript |
| LLM | Gemma 4 via Ollama | Agent reasoning, deliberation, Morning Report synthesis |

**Key invariants:**
- The renderer never calls Ollama directly. All LLM calls go through Rust.
- SQLite is the source of truth. Phaser reads state via Tauri events, not direct DB access.
- Void timing runs in Rust using system clock. No JS timer drift.
- `NotificationService` is a Rust trait — Phase 1 delivers in-app, future phases can deliver to mobile with zero call-site changes.
- Phaser scenes are decoupled from Zustand via a `PhaserBridge` singleton. Flow: `Tauri event → React store → PhaserBridge.emit() → Phaser scene`.

### Window Layout

Phaser canvas fills 100% of the window (resizable/maximizable). React panels float as semi-transparent overlays with backdrop blur — the world is always visible behind them.

- **Top bar** (always visible): app name, Ollama status, agent count, panel toggles `[C]` `[R]`
- **Council panel** (left, toggleable via `[C]`): agent list, sleep debt bars, spawn button
- **Deliberation feed** (right, toggleable): live streaming agent thoughts
- **Task input bar** (bottom center, always visible): type task → Assign → full council or specific agent
- **Morning Report** (full-window modal overlay, `[R]` or auto on app open)

---

## 3. Data Model

### SQLite Tables

**agents**
```sql
id TEXT PRIMARY KEY,
name TEXT NOT NULL,
template_json TEXT NOT NULL,       -- full personality template as JSON
sprite_key TEXT,                   -- asset key for Phaser
sleep_debt REAL DEFAULT 0.0,       -- 0.0–1.0; crashes > 0.8
mood_state INTEGER DEFAULT 5,      -- 1–10
void_philosophy TEXT,              -- evolves over repeated Void experiences
is_scribe INTEGER DEFAULT 0,       -- designates Morning Report synthesizer
world_x REAL, world_y REAL,        -- position in Phaser world
created_at TEXT NOT NULL,
last_void_entry TEXT
```

**tasks**
```sql
id TEXT PRIMARY KEY,
title TEXT NOT NULL,
description TEXT,
priority TEXT DEFAULT 'normal',    -- urgent | normal | background
status TEXT DEFAULT 'active',      -- active | completed | abandoned
assigned_to TEXT,                  -- NULL = full council; agent id = specific
world_x REAL, world_y REAL,        -- task object position in Phaser
created_at TEXT NOT NULL,
completed_at TEXT
```

**deliberations**
```sql
id TEXT PRIMARY KEY,
task_id TEXT NOT NULL,
agent_id TEXT NOT NULL,
content TEXT NOT NULL,
is_dissent INTEGER DEFAULT 0,
created_at TEXT NOT NULL
```

**morning_reports**
```sql
id TEXT PRIMARY KEY,
generated_at TEXT NOT NULL,
void_duration_secs INTEGER,
summary_json TEXT NOT NULL,
dissent_log_json TEXT,
mood_summary_json TEXT,
raw_deliberations_json TEXT
```

**void_events**
```sql
id TEXT PRIMARY KEY,
entered_at TEXT NOT NULL,
exited_at TEXT,
duration_secs INTEGER
```

**agent_relationships** *(Phase 2 active)*
```sql
agent_id TEXT NOT NULL,
target_agent_id TEXT NOT NULL,
relationship_type TEXT,            -- trust | resent | defer | admire
intensity REAL DEFAULT 0.5,
updated_at TEXT NOT NULL
```

> All Phase 2–3 columns and tables are created in the initial migration. They're simply unused until the phase activates. No schema migrations needed when phases unlock.

### agent_template.json — Personality Template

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

---

## 4. Core Systems

### 4.1 Agent Reasoning Loop

```
Player assigns task
  → invoke('assign_task') → SQLite tasks table
  → Tauri triggers deliberation for each agent
  → Build prompt: personality_template + task + mood_state + sleep_debt context
  → POST localhost:11434/api/generate (model read from config — default: fredrezones55/Gemma-4-Uncensored-HauhauCS-Aggressive)
    (model name is configurable in genesis.config.json — Claude API is a valid alternative backend)
  → Stream response, emit('deliberation_chunk') to frontend
  → Parse final: { opinion, is_dissent, confidence, questions_raised }
  → Save to deliberations table
  → Update agent: sleep_debt += reasoning_cost, mood drift
  → emit('agent_state_changed') → Phaser reacts to new state
  → Scribe agent: second Ollama call synthesizing all deliberations → Morning Report JSON
    (Phase 1 only: Luke is the sole agent, so the system generates the Morning Report
     directly from his deliberation — no designated scribe yet. is_scribe flag activates Phase 2.)
```

### 4.2 The Void

The Void is the soul of Genesis. Do not simplify it.

**On app close:**
- Record `void_entered_at` timestamp in void_events (Rust, system clock)
- Flush all pending deliberations to SQLite
- Phaser applies darkness overlay to world

**On app open:**
- Compute `duration_secs` from system clock delta (Rust)
- Luke wakes first (hardcoded): generates calm wake statement via Ollama shaped by his void_philosophy
- Other agents wake in randomized sequence, each generating disorientation response shaped by their personality template
- Longer void duration = greater mood_state drift downward
- Void period does NOT recover sleep_debt — agents wake exactly as tired as they were
- Morning Report generated → `NotificationService::deliver()`

### 4.3 Sleep Debt System

| Level | Range | Behavioral Effect |
|-------|-------|------------------|
| Rested | 0.0–0.3 | Full cognitive capacity |
| Fatigued | 0.3–0.6 | Shorter responses, reduced creativity |
| Exhausted | 0.6–0.8 | Errors, tangents, poor judgment |
| Crashed | > 0.8 | Agent offline — crash visual state in Phaser |

Recovery: sleep_debt decreases while agent is idle (not processing tasks). Crash recovery requires explicit rest period before agent rejoins council.

### 4.4 Morning Report

Delivered via `NotificationService` (Phase 1: in-app modal; Phase 3+: mobile push).

```json
{
  "generated_at": "ISO8601",
  "void_duration_secs": 28800,
  "tasks_deliberated": [...],
  "decisions_reached": [...],
  "options_ranked": [...],
  "open_questions": [...],
  "mood_summary": { "<agent_id>": "<mood_state>" },
  "dissent_log": [
    { "agent": "...", "task": "...", "dissenting_opinion": "..." }
  ]
}
```

**Dissent Log is sacred.** The most valuable council member is the one who disagrees. Minority opinions are never flattened into consensus. Dissenting agents physically separate from the group in Phaser (Phase 2).

### 4.5 NotificationService (Rust trait)

```rust
pub trait NotificationService: Send + Sync {
    fn deliver(&self, report: &MorningReport) -> Result<()>;
}

// Phase 1
pub struct InAppNotification { /* emits Tauri event */ }

// Phase 3+ (future)
pub struct MobilePushNotification { /* sends to phone */ }
```

---

## 5. Phaser World

### Phase Expansion

| Phase | Scene | Description |
|-------|-------|-------------|
| 1 — The Room | `RoomScene` | Single enclosed pixel art room. Luke wanders. Task objects appear on floor. Void darkens entire scene. |
| 2 — The Settlement | `SettlementScene` | Room opens to small village. Multiple agents. Dissenter physically separates to map edge. Player avatar moves freely. |
| 3 — The World | `WorldScene` | Scrollable world. Location memory. Agents claim territories. Seasonal visual events. |

### Aesthetic
- Pixel art, warm earthy brown-green palette
- 16×32 or 32×32 sprites for agents and player
- Canvas fills 100% of Tauri window, scales on resize
- React overlays: semi-transparent dark backgrounds, backdrop blur

---

## 6. Project Structure

```
genesis/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── commands/
│   │   │   ├── agent.rs        spawn_agent, get_agents, update_agent_state
│   │   │   ├── task.rs         assign_task, get_tasks, complete_task
│   │   │   ├── ollama.rs       deliberate, generate_morning_report
│   │   │   ├── report.rs       get_reports, get_report_by_id
│   │   │   └── void.rs         record_void_entry, record_void_exit, get_last_void
│   │   ├── db/
│   │   │   ├── mod.rs
│   │   │   └── migrations/     001_initial.sql (all tables, all phases)
│   │   └── notification/
│   │       ├── mod.rs          NotificationService trait
│   │       └── in_app.rs       Phase 1 implementation
│   └── Cargo.toml
│
├── src/
│   ├── main.tsx
│   ├── App.tsx
│   ├── phaser/
│   │   ├── GameCanvas.tsx      mounts Phaser inside React div
│   │   ├── PhaserBridge.ts     singleton — re-emits Tauri events to Phaser scenes
│   │   ├── scenes/
│   │   │   ├── RoomScene.ts
│   │   │   ├── SettlementScene.ts
│   │   │   └── WorldScene.ts
│   │   └── sprites/
│   │       ├── AgentSprite.ts
│   │       └── PlayerSprite.ts
│   ├── ui/
│   │   ├── HUD.tsx             top bar + keyboard shortcut handler
│   │   ├── CouncilPanel.tsx    agent list, sleep debt, spawn button
│   │   ├── TaskInput.tsx       bottom center task input bar
│   │   ├── DeliberationFeed.tsx real-time streaming agent thoughts
│   │   └── MorningReport.tsx   full-window modal report viewer
│   ├── store/
│   │   ├── agentStore.ts       Zustand — agent state
│   │   ├── taskStore.ts        Zustand — tasks
│   │   └── reportStore.ts      Zustand — morning reports
│   └── bridge/
│       ├── agents.ts           invoke('spawn_agent'), invoke('get_agents'), etc.
│       ├── tasks.ts            invoke('assign_task'), etc.
│       └── ollama.ts           invoke('deliberate'), invoke('generate_morning_report')
│
├── assets/
│   ├── sprites/
│   │   ├── luke.png            PLACEHOLDER — 16×32 or 32×32 walk cycle (4-frame)
│   │   ├── player.png          PLACEHOLDER — custom avatar walk cycle
│   │   └── agent_default.png   PLACEHOLDER — generic agent sprite
│   ├── tilesets/
│   │   ├── room_tiles.png      PLACEHOLDER — floor, walls, furniture, warm brown-green
│   │   └── void_overlay.png    PLACEHOLDER — darkness/void effect overlay
│   └── objects/
│       └── task_scroll.png     PLACEHOLDER — task object placed on world floor
│
└── docs/
    └── superpowers/
        └── specs/
            └── 2026-04-23-genesis-design.md
```

---

## 7. Tauri Command Surface

```
Agent commands:
  spawn_agent(template_json: String) → Agent
  get_agents() → Vec<Agent>
  update_agent_state(id: String, patch: AgentPatch) → Agent

Task commands:
  assign_task(title, description, priority, assigned_to?) → Task
  get_tasks(status?: String) → Vec<Task>
  complete_task(id: String) → Task

LLM commands:
  deliberate(task_id: String, agent_id: String) → DeliberationResult
  generate_morning_report() → MorningReport

Void commands:
  record_void_entry() → VoidEvent
  record_void_exit() → VoidEvent
  get_last_void() → Option<VoidEvent>

Report commands:
  get_reports() → Vec<MorningReport>
  get_report_by_id(id: String) → MorningReport

Tauri events (Rust → TypeScript):
  agent_state_changed   payload: Agent
  void_entered          payload: VoidEvent
  void_exited           payload: VoidEvent
  deliberation_chunk    payload: { agent_id, chunk: String }
  morning_report_ready  payload: MorningReport
```

---

## 8. Build Phases

### Phase 1 — The Room (Implement Now)
- Single RoomScene in Phaser
- Luke Skywalker hardcoded as first agent
- Task assignment → single-agent deliberation → Morning Report
- Basic Void (system clock entry/exit, Luke wakes first)
- In-app Morning Report modal
- Placeholder assets throughout
- All DB tables created; Phase 2–3 features dormant

### Phase 2 — The Council
- Multi-agent spawn UI
- SettlementScene unlocked
- Agent-to-agent deliberation with consensus tracking
- Dissent Log active — dissenting agents physically separate in Phaser
- Player avatar (PlayerSprite) walks the world
- sleep_debt and mood_state affect deliberation quality
- agent_relationships table active

### Phase 3 — The World
- WorldScene with scrolling
- Location memory — agents remember where they've been
- Relationship evolution over time
- Seasonal visual events
- NotificationService v2 (mobile push or alternative delivery)

---

## 9. Asset Manifest

All assets are placeholders. Fill these before Phase 1 ships:

| File | Spec | Source Suggestion |
|------|------|------------------|
| `assets/sprites/luke.png` | 16×32 or 32×32, 4-frame walk cycle, pixel art | Commission or itch.io |
| `assets/sprites/player.png` | Same spec, custom avatar | Commission |
| `assets/sprites/agent_default.png` | Generic humanoid, same spec | Kenney.nl free pack |
| `assets/tilesets/room_tiles.png` | Floor, walls, furniture — warm earthy brown-green | Kenney.nl or itch.io |
| `assets/tilesets/void_overlay.png` | Dark gradient / creeping darkness effect | Custom or shader |
| `assets/objects/task_scroll.png` | Small scroll/notice object, 16×16 or 32×32 | Match tileset art style |

---

## 10. Non-Functional Requirements

| Category | Requirement |
|----------|------------|
| Privacy | Local only. No data leaves the machine. Ollama runs locally. |
| Performance | LLM responses stream to UI. Deliberation does not block the world render loop. |
| Scale | Max 8 simultaneous agents (per FRD). |
| Extensibility | NotificationService trait enables future mobile delivery with no call-site changes. |
| No Holocron integration | Genesis manages its own agent schema independently. |
