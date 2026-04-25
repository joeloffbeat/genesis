import { useState } from 'react'
import { useAgentStore } from '../store/agentStore'
import { sendGodCommand } from '../bridge/god'

export function GodCommandPanel() {
  const agents = useAgentStore((s) => s.agents)
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [message, setMessage] = useState('')
  const [sending, setSending] = useState(false)

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!message.trim()) return
    setSending(true)
    try {
      await sendGodCommand(selectedId, message.trim())
      setMessage('')
    } finally {
      setSending(false)
    }
  }

  return (
    <div style={{
      position: 'fixed',
      bottom: 16,
      left: '50%',
      transform: 'translateX(-50%)',
      background: 'rgba(10,8,3,0.82)',
      border: '1px solid rgba(139,115,85,0.3)',
      borderRadius: 8,
      padding: '10px 14px',
      display: 'flex',
      gap: 8,
      alignItems: 'center',
      backdropFilter: 'blur(6px)',
      zIndex: 20,
      minWidth: 460,
    }}>
      <select
        value={selectedId ?? ''}
        onChange={(e) => setSelectedId(e.target.value || null)}
        style={{
          background: 'rgba(139,115,85,0.08)',
          color: '#c4a882',
          border: '1px solid rgba(139,115,85,0.2)',
          borderRadius: 4,
          padding: '7px 8px',
          fontSize: 11,
          fontFamily: 'monospace',
          outline: 'none',
        }}
      >
        <option value=''>All agents</option>
        {agents.map((a) => (
          <option key={a.id} value={a.id}>{a.name}</option>
        ))}
      </select>

      <form onSubmit={handleSubmit} style={{ display: 'flex', gap: 6, flex: 1 }}>
        <input
          value={message}
          onChange={(e) => setMessage(e.target.value)}
          placeholder='Command the agents...'
          disabled={sending}
          style={{
            flex: 1,
            background: 'rgba(139,115,85,0.08)',
            color: '#c4a882',
            border: '1px solid rgba(139,115,85,0.2)',
            borderRadius: 4,
            padding: '7px 10px',
            fontSize: 11,
            fontFamily: 'monospace',
            outline: 'none',
          }}
        />
        <button
          type='submit'
          disabled={sending || !message.trim()}
          style={{
            background: 'rgba(139,115,85,0.25)',
            color: '#c4a882',
            border: '1px solid rgba(139,115,85,0.4)',
            borderRadius: 4,
            padding: '7px 12px',
            fontSize: 11,
            fontFamily: 'monospace',
            cursor: sending ? 'wait' : 'pointer',
            whiteSpace: 'nowrap',
          }}
        >
          {sending ? '...' : 'Command →'}
        </button>
      </form>
    </div>
  )
}
