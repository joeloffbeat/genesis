import { invoke } from '@tauri-apps/api/core'
import type { Task } from '../types'

export const getTasks = (status?: string): Promise<Task[]> =>
  invoke('get_tasks', status ? { status } : undefined)

export const assignTask = (
  title: string,
  description?: string,
  priority?: 'urgent' | 'normal' | 'background',
  assigned_to?: string,
): Promise<Task> =>
  invoke('assign_task', { title, description, priority, assignedTo: assigned_to })

export const completeTask = (id: string): Promise<void> =>
  invoke('complete_task', { id })
