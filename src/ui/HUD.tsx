import { useEffect } from 'react'
import { useAgentStore } from '../store/agentStore'
import { useTaskStore } from '../store/taskStore'

interface HUDProps {
  onToggleCouncil: () => void
  onToggleReport: () => void
}

export function HUD({ onToggleCouncil, onToggleReport }: HUDProps) {
  const agents = useAgentStore((s) => s.agents)
  const tasks = useTaskStore((s) => s.tasks)

  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.key.toLowerCase() === 'c') onToggleCouncil()
      if (e.key.toLowerCase() === 'r') onToggleReport()
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [onToggleCouncil, onToggleReport])

  return (
    <div style={{
      position: 'fixed', top: 0, left: 0, right: 0, zIndex: 20,
      background: 'rgba(10,8,3,0.65)', backdropFilter: 'blur(4px)',
      borderBottom: '1px solid rgba(139,115,85,0.3)',
      padding: '7px 16px', display: 'flex', justifyContent: 'space-between',
      alignItems: 'center', fontFamily: 'monospace', fontSize: 11,
    }}>
      <span style={{ color: '#e8d5a0', fontWeight: 'bold', letterSpacing: 2 }}>⬡ GENESIS</span>
      <div style={{ display: 'flex', gap: 20, color: '#8a7a5a' }}>
        <span style={{ color: '#5ac85a' }}>● Ollama</span>
        <span>{agents.length} agent{agents.length !== 1 ? 's' : ''}</span>
        <span>{tasks.length} active task{tasks.length !== 1 ? 's' : ''}</span>
      </div>
      <div style={{ display: 'flex', gap: 8 }}>
        {[['[C] Council', onToggleCouncil], ['[R] Report', onToggleReport]].map(([label, fn]) => (
          <button
            key={label as string}
            onClick={fn as () => void}
            style={{
              background: 'rgba(139,115,85,0.2)', border: '1px solid rgba(139,115,85,0.3)',
              borderRadius: 3, padding: '3px 8px', cursor: 'pointer', color: '#c4a882',
              fontSize: 10, fontFamily: 'monospace',
            }}>
            {label as string}
          </button>
        ))}
      </div>
    </div>
  )
}
