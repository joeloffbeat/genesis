import { useState } from 'react'
import { useAgentStore } from '../store/agentStore'
import { sendGodCommand } from '../bridge/god'

export function GodCommandPanel() {
  const agents = useAgentStore((s) => Object.values(s.agents))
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
      background: 'rgba(10,10,20,0.85)',
      border: '1px solid #333',
      borderRadius: 8,
      padding: '10px 14px',
      display: 'flex',
      gap: 8,
      alignItems: 'center',
      backdropFilter: 'blur(4px)',
      zIndex: 100,
      minWidth: 420,
    }}>
      <select
        value={selectedId ?? ''}
        onChange={(e) => setSelectedId(e.target.value || null)}
        style={{
          background: '#1a1a2e',
          color: '#ccc',
          border: '1px solid #444',
          borderRadius: 4,
          padding: '4px 8px',
          fontSize: 12,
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
            background: '#111',
            color: '#eee',
            border: '1px solid #444',
            borderRadius: 4,
            padding: '4px 10px',
            fontSize: 12,
          }}
        />
        <button
          type='submit'
          disabled={sending || !message.trim()}
          style={{
            background: '#4a4a8a',
            color: '#fff',
            border: 'none',
            borderRadius: 4,
            padding: '4px 14px',
            fontSize: 12,
            cursor: 'pointer',
          }}
        >
          {sending ? '...' : 'Send'}
        </button>
      </form>
    </div>
  )
}
