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
  // Phase 2 fields
  color: string
  personality: string
  bore_interval_secs: number
  tile_x: number
  tile_y: number
  journey_log_path: string
  last_activity_ts: number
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
