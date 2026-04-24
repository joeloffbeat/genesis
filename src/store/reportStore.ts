import { create } from 'zustand'
import { listen } from '@tauri-apps/api/event'
import { MorningReport } from '../types'

interface ReportStore {
  latestReport: MorningReport | null
  isVisible: boolean
  initialize: () => void
  showReport: () => void
  hideReport: () => void
}

export const useReportStore = create<ReportStore>((set) => ({
  latestReport: null,
  isVisible: false,

  initialize: () => {
    listen<MorningReport>('morning_report_ready', (event) => {
      set({ latestReport: event.payload, isVisible: true })
    })
  },

  showReport: () => set({ isVisible: true }),
  hideReport: () => set({ isVisible: false }),
}))
