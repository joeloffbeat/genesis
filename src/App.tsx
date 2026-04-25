import { useEffect, useState } from 'react'
import { GameCanvas } from './phaser/GameCanvas'
import { HUD } from './ui/HUD'
import { CouncilPanel } from './ui/CouncilPanel'
import { TaskInput } from './ui/TaskInput'
import { GodCommandPanel } from './ui/GodCommandPanel'
import { DeliberationFeed } from './ui/DeliberationFeed'
import { MorningReportModal } from './ui/MorningReport'
import { useAgentStore } from './store/agentStore'
import { useTaskStore } from './store/taskStore'
import { useReportStore } from './store/reportStore'
import { listen } from '@tauri-apps/api/event'

export default function App() {
  const [councilVisible, setCouncilVisible] = useState(true)
  const [feedVisible] = useState(true)
  const [reportVisible, setReportVisible] = useState(false)

  const initAgents = useAgentStore((s) => s.initialize)
  const loadTasks = useTaskStore((s) => s.loadTasks)
  const initReports = useReportStore((s) => s.initialize)

  useEffect(() => {
    initAgents()
    loadTasks()
    initReports()

    listen('morning_report_ready', () => setReportVisible(true))
  }, [])

  return (
    <div style={{ position: 'fixed', inset: 0, overflow: 'hidden' }}>
      <GameCanvas />
      <HUD
        onToggleCouncil={() => setCouncilVisible((v) => !v)}
        onToggleReport={() => setReportVisible((v) => !v)}
      />
      <CouncilPanel visible={councilVisible} />
      <DeliberationFeed visible={feedVisible} />
      <TaskInput />
      <GodCommandPanel />
      {reportVisible && <MorningReportModal />}
    </div>
  )
}
