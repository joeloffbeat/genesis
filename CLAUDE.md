# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

Genesis is a Tauri 2 desktop app — a Rust backend paired with a React/TypeScript + Phaser 3 frontend. It simulates an AI agent council: multiple agents deliberate on tasks via a local LLM (Ollama), rendered as animated sprites in an isometric game world.

## Commands

```bash
# Frontend dev server only
npm run dev

# Full Tauri dev (launches desktop window)
npm run tauri dev

# Build (TS check + Vite bundle + Tauri compile)
npm run tauri build

# Run all tests (single pass)
npm run test

# Tests in watch mode
npm run test:watch

# Run a single test file
npx vitest run src/path/to/file.test.ts

# Rust backend only
cd src-tauri && cargo build
cd src-tauri && cargo test
cd src-tauri && cargo clippy
```

## Architecture

### Data flow

React UI → Zustand stores (`src/store/`) → bridge layer (`src/bridge/`) → Tauri `invoke()` → Rust command handlers (`src-tauri/src/commands/`) → SQLite (`src-tauri/src/db/`) or Ollama HTTP.

Events flow the other direction via Tauri event emitter: Rust emits `morning_report_ready` and void events; frontend listens in stores.

### Frontend (`src/`)

- **`bridge/`** — thin wrappers around `invoke()` for each domain (agents, tasks, ollama). All Tauri calls go through here, not directly from components.
- **`store/`** — Zustand stores (`agentStore`, `taskStore`, `reportStore`). These are the source of truth on the frontend.
- **`ui/`** — React components (HUD, CouncilPanel, DeliberationFeed, MorningReportModal, TaskInput). Reads from stores.
- **`phaser/`** — `GameCanvas.tsx` mounts the Phaser instance; `PhaserBridge` syncs agent positions/states into the game scene.
- **`types.ts`** — Canonical TypeScript types: `Agent`, `Task`, `Deliberation`, `MorningReport`, `VoidEvent`.

### Backend (`src-tauri/src/`)

- **`commands/`** — One file per domain: `agent.rs`, `task.rs`, `report.rs`, `ollama.rs`, `void.rs`. Each file registers Tauri commands.
- **`models/`** — Rust structs mirroring frontend types. Must stay in sync with `src/types.ts`.
- **`db/`** — SQLite via `rusqlite`. Migrations run at startup in `main.rs`.
- **`config.rs`** — App config (Ollama endpoint, model name, etc.).

### Tauri command conventions

- Rust command args use `snake_case` (enforced — see commit `000a773`).
- Frontend `invoke()` calls must pass matching `snake_case` keys.
- New commands must be registered in `main.rs` via `.invoke_handler(tauri::generate_handler![...])`.

### Agent lifecycle

Agents are spawned (`spawn_agent`) and persist in SQLite. Tasks are assigned (`assign_task`), triggering an Ollama deliberation cycle. Results surface as `Deliberation` records and feed into `MorningReport` generation. The `VoidEvent` subsystem tracks when the app window is closed/backgrounded.
