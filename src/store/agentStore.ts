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
    console.log('[agentStore] loaded agents:', agents)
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
