import { useAgentStore } from '../store/agentStore'

interface Props { visible: boolean }

export function DeliberationFeed({ visible }: Props) {
  const feed = useAgentStore((s) => s.deliberationFeed)
  if (!visible) return null

  return (
    <div style={{
      position: 'fixed', top: 40, right: 12, zIndex: 15, width: 220,
      maxHeight: 'calc(100vh - 160px)', background: 'rgba(10,8,3,0.78)',
      backdropFilter: 'blur(6px)', border: '1px solid rgba(139,115,85,0.25)',
      borderRadius: 6, padding: 10, fontFamily: 'monospace', fontSize: 10,
      color: '#c4a882', overflow: 'hidden', display: 'flex', flexDirection: 'column',
    }}>
      <div style={{ color: '#e8d5a0', marginBottom: 8, letterSpacing: 1 }}>DELIBERATION</div>
      {feed.length === 0 ? (
        <div style={{ color: '#4a3a20', fontSize: 9, fontStyle: 'italic' }}>
          Awaiting task assignment...
        </div>
      ) : (
        <div style={{ overflowY: 'auto', display: 'flex', flexDirection: 'column', gap: 8 }}>
          {[...feed].reverse().slice(0, 10).map((chunk, i) => (
            <div key={i} style={{ borderLeft: '2px solid rgba(139,115,85,0.3)', paddingLeft: 6 }}>
              <div style={{ color: '#e8d5a0', fontSize: 9 }}>{chunk.agent_name}</div>
              <div style={{ color: '#8a7a5a', fontSize: 9, lineHeight: 1.4 }}>
                {chunk.chunk.slice(0, 100)}{chunk.chunk.length > 100 ? '...' : ''}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  )
}
