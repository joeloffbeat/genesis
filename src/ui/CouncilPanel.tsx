import { useAgentStore } from '../store/agentStore'

interface Props { visible: boolean }

export function CouncilPanel({ visible }: Props) {
  const agents = useAgentStore((s) => s.agents)
  if (!visible) return null

  return (
    <div style={{
      position: 'fixed', top: 40, left: 12, zIndex: 15, width: 180,
      background: 'rgba(10,8,3,0.78)', backdropFilter: 'blur(6px)',
      border: '1px solid rgba(139,115,85,0.25)', borderRadius: 6,
      padding: 10, fontFamily: 'monospace', fontSize: 10, color: '#c4a882',
    }}>
      <div style={{ color: '#e8d5a0', marginBottom: 8, letterSpacing: 1 }}>COUNCIL</div>
      {agents.map((agent) => (
        <div key={agent.id} style={{
          background: 'rgba(139,115,85,0.1)', border: '1px solid rgba(139,115,85,0.2)',
          borderRadius: 4, padding: 7, marginBottom: 5,
        }}>
          <div style={{ color: '#e8d5a0' }}>{agent.name}</div>
          <div style={{
            color: agent.sleep_debt > 0.8 ? '#c83c3c' : agent.sleep_debt > 0.6 ? '#c8825a' : '#5ac85a',
            fontSize: 9,
          }}>
            {agent.sleep_debt > 0.8 ? '✗ Crashed' : agent.sleep_debt > 0.6 ? '⚠ Exhausted' : agent.sleep_debt > 0.3 ? '~ Fatigued' : '● Rested'}
          </div>
          <div style={{ background: 'rgba(255,255,255,0.08)', borderRadius: 2, height: 3, margin: '5px 0' }}>
            <div style={{
              background: agent.sleep_debt > 0.8 ? '#c83c3c' : agent.sleep_debt > 0.6 ? '#c8825a' : '#5ac85a',
              width: `${agent.sleep_debt * 100}%`, height: '100%', borderRadius: 2,
              transition: 'width 0.5s',
            }} />
          </div>
          <div style={{ color: '#555', fontSize: 9 }}>
            debt {agent.sleep_debt.toFixed(2)} · mood {agent.mood_state}/10
          </div>
        </div>
      ))}
      <div style={{ color: '#4a3a20', textAlign: 'center', marginTop: 6, cursor: 'pointer' }}>
        + Spawn Agent
      </div>
    </div>
  )
}
