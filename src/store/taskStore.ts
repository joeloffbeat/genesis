import { create } from 'zustand'
import { Task } from '../types'
import { getTasks } from '../bridge/tasks'

interface TaskStore {
  tasks: Task[]
  loadTasks: () => Promise<void>
  addTask: (task: Task) => void
}

export const useTaskStore = create<TaskStore>((set) => ({
  tasks: [],

  loadTasks: async () => {
    const tasks = await getTasks('active')
    set({ tasks })
  },

  addTask: (task) => set((s) => ({ tasks: [...s.tasks, task] })),
}))
