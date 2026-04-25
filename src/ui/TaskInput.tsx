import { useState } from 'react'
import { assignTask } from '../bridge/tasks'
import { generateMorningReport } from '../bridge/ollama'
import { useTaskStore } from '../store/taskStore'
import { PhaserBridge } from '../phaser/PhaserBridge'

export function TaskInput() {
  const [value, setValue] = useState('')
  const [busy, setBusy] = useState(false)
  const addTask = useTaskStore((s) => s.addTask)

  const submit = async () => {
    const title = value.trim()
    if (!title || busy) return
    setBusy(true)
    try {
      const task = await assignTask(title)
      addTask(task)
      PhaserBridge.notifyTaskAssigned(task)
      setValue('')
      // Kick off deliberation — fire and forget, events stream back via Tauri
      generateMorningReport().catch(console.error)
    } finally {
      setBusy(false)
    }
  }

  return (
    <div style={{
      position: 'fixed', bottom: 16, left: '50%', transform: 'translateX(-50%)',
      zIndex: 20, width: 520, background: 'rgba(10,8,3,0.82)',
      backdropFilter: 'blur(6px)', border: '1px solid rgba(139,115,85,0.3)',
      borderRadius: 8, padding: '10px 14px', display: 'flex', gap: 10,
    }}>
      <input
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onKeyDown={(e) => e.key === 'Enter' && submit()}
        placeholder="Assign a task to the council..."
        style={{
          flex: 1, background: 'rgba(139,115,85,0.08)',
          border: '1px solid rgba(139,115,85,0.2)', borderRadius: 4,
          padding: '7px 10px', fontSize: 11, color: '#c4a882',
          fontFamily: 'monospace', outline: 'none',
        }}
      />
      <button
        onClick={submit}
        disabled={busy}
        style={{
          background: 'rgba(139,115,85,0.25)', border: '1px solid rgba(139,115,85,0.4)',
          borderRadius: 4, padding: '7px 12px', fontSize: 11, color: '#c4a882',
          cursor: busy ? 'wait' : 'pointer', fontFamily: 'monospace', whiteSpace: 'nowrap',
        }}>
        {busy ? '...' : 'Assign →'}
      </button>
    </div>
  )
}
