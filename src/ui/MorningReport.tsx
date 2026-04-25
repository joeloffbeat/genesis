import { useReportStore } from '../store/reportStore'
import { generateMorningReport } from '../bridge/ollama'
import { useState } from 'react'

export function MorningReportModal() {
  const { latestReport, isVisible, hideReport } = useReportStore()
  const [generating, setGenerating] = useState(false)

  const handleGenerate = async () => {
    setGenerating(true)
    try {
      await generateMorningReport()
    } finally {
      setGenerating(false)
    }
  }

  if (!isVisible) return null

  const secs = latestReport?.void_duration_secs
  const voidLabel = secs
    ? `${Math.floor(secs / 3600)}h ${Math.floor((secs % 3600) / 60)}m in the Void`
    : null

  return (
    <div style={{
      position: 'fixed', inset: 0, zIndex: 30,
      background: 'rgba(5,4,2,0.92)', backdropFilter: 'blur(8px)',
      display: 'flex', alignItems: 'center', justifyContent: 'center',
    }}
      onClick={(e) => e.target === e.currentTarget && hideReport()}>
      <div style={{
        width: 640, maxHeight: '80vh', overflowY: 'auto',
        background: 'rgba(15,12,5,0.95)', border: '1px solid rgba(139,115,85,0.4)',
        borderRadius: 8, padding: 32, fontFamily: 'monospace', color: '#c4a882',
      }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 24 }}>
          <div>
            <h2 style={{ color: '#e8d5a0', margin: 0, fontSize: 16, letterSpacing: 2 }}>MORNING REPORT</h2>
            {voidLabel && <p style={{ color: '#6a5a3a', margin: '4px 0 0', fontSize: 11 }}>{voidLabel}</p>}
          </div>
          <button onClick={hideReport} style={{ background: 'none', border: 'none', color: '#6a5a3a', cursor: 'pointer', fontSize: 16 }}>✕</button>
        </div>

        {!latestReport ? (
          <div style={{ textAlign: 'center', padding: 32 }}>
            <p style={{ color: '#6a5a3a', marginBottom: 16 }}>No report yet. Assign tasks and let the council deliberate.</p>
            <button
              onClick={handleGenerate}
              disabled={generating}
              style={{
                background: 'rgba(139,115,85,0.25)', border: '1px solid rgba(139,115,85,0.4)',
                borderRadius: 4, padding: '10px 20px', color: '#c4a882',
                cursor: generating ? 'wait' : 'pointer', fontFamily: 'monospace', fontSize: 12,
              }}>
              {generating ? 'The council deliberates...' : 'Generate Report'}
            </button>
          </div>
        ) : (
          <>
            <Section title="DECISIONS REACHED">
              {latestReport.summary.decisions_reached.map((d, i) => (
                <p key={i} style={{ margin: '4px 0', fontSize: 12, color: '#aaa', lineHeight: 1.6 }}>• {d}</p>
              ))}
            </Section>

            <Section title="TASKS DELIBERATED">
              {latestReport.summary.tasks_deliberated.map((t, i) => (
                <p key={i} style={{ margin: '4px 0', fontSize: 12, color: '#aaa' }}>• {t}</p>
              ))}
            </Section>

            {latestReport.dissent_log.length > 0 && (
              <Section title="⚡ DISSENT LOG">
                {latestReport.dissent_log.map((d, i) => (
                  <div key={i} style={{ borderLeft: '2px solid #8a5a3a', paddingLeft: 12, marginBottom: 12 }}>
                    <div style={{ color: '#d2a882', fontSize: 11 }}>{d.agent_name} on "{d.task_title}"</div>
                    <div style={{ color: '#8a7a5a', fontSize: 11, marginTop: 4, lineHeight: 1.6 }}>
                      {d.dissenting_opinion.slice(0, 300)}
                    </div>
                  </div>
                ))}
              </Section>
            )}

            <Section title="COUNCIL MOOD">
              {Object.entries(latestReport.mood_summary).map(([id, mood]) => (
                <p key={id} style={{ margin: '2px 0', fontSize: 11, color: '#6a5a3a' }}>
                  {id.slice(0, 8)}... mood: {mood}/10
                </p>
              ))}
            </Section>
          </>
        )}
      </div>
    </div>
  )
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div style={{ marginBottom: 24 }}>
      <div style={{ color: '#6a5a3a', fontSize: 10, letterSpacing: 2, marginBottom: 8 }}>{title}</div>
      {children}
    </div>
  )
}
