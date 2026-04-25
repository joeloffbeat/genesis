import { invoke } from '@tauri-apps/api/core'

export function sendGodCommand(agentId: string | null, message: string): Promise<void> {
  return invoke('send_god_command', {
    agent_id: agentId,
    message,
  })
}
