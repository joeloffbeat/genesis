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
