import { invoke } from '@tauri-apps/api/core'
import type { Agent } from '../types'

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
