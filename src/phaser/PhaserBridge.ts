import { listen } from '@tauri-apps/api/event'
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

    listen<Task>('task_assigned', (e) =>
      this.broadcast({ type: 'task_assigned', payload: e.payload }))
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
