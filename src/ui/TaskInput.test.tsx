import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import { TaskInput } from './TaskInput'

vi.mock('../bridge/tasks', () => ({
  assignTask: vi.fn(() => Promise.resolve({ id: '1', title: 'test task', description: '', priority: 'normal', status: 'active', assigned_to: null, world_x: 128, world_y: 128, created_at: new Date().toISOString(), completed_at: null })),
}))
vi.mock('../store/taskStore', () => ({
  useTaskStore: (sel: any) => sel({ tasks: [], addTask: vi.fn(), loadTasks: vi.fn() }),
}))
vi.mock('../phaser/PhaserBridge', () => ({
  PhaserBridge: { notifyTaskAssigned: vi.fn() },
}))

describe('TaskInput', () => {
  it('renders placeholder text', () => {
    render(<TaskInput />)
    expect(screen.getByPlaceholderText('Assign a task to the council...')).toBeTruthy()
  })

  it('clears input after assign', async () => {
    render(<TaskInput />)
    const input = screen.getByPlaceholderText('Assign a task to the council...') as HTMLInputElement
    fireEvent.change(input, { target: { value: 'Plan the rebellion' } })
    fireEvent.keyDown(input, { key: 'Enter' })
    await vi.waitFor(() => expect(input.value).toBe(''))
  })
})
