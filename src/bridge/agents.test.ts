import { describe, it, expect, vi, beforeEach } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { getAgents, spawnAgent } from './agents'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))

describe('agents bridge', () => {
  beforeEach(() => vi.clearAllMocks())

  it('getAgents calls invoke with get_agents', async () => {
    vi.mocked(invoke).mockResolvedValue([])
    const result = await getAgents()
    expect(invoke).toHaveBeenCalledWith('get_agents')
    expect(result).toEqual([])
  })

  it('spawnAgent passes name and template', async () => {
    const mockAgent = { id: '1', name: 'Luke' }
    vi.mocked(invoke).mockResolvedValue(mockAgent)
    const result = await spawnAgent('Luke', '{"name":"Luke"}', 'luke')
    expect(invoke).toHaveBeenCalledWith('spawn_agent', {
      name: 'Luke',
      template_json: '{"name":"Luke"}',
      sprite_key: 'luke',
    })
    expect(result).toEqual(mockAgent)
  })
})
