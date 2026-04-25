import { create } from 'zustand'
import { listen } from '@tauri-apps/api/event'
import { MorningReport } from '../types'

interface ReportStore {
  reports: MorningReport[]
  latestReport: MorningReport | null
  isVisible: boolean
  initialize: () => void
  showReport: () => void
  hideReport: () => void
}

export const useReportStore = create<ReportStore>((set) => ({
  reports: [],
  latestReport: null,
  isVisible: false,

  initialize: () => {
    listen<MorningReport>('morning_report_ready', (event) => {
      set((state) => ({
        reports: [...state.reports, event.payload],
        latestReport: event.payload,
        isVisible: true,
      }))
    })
  },

  showReport: () => set({ isVisible: true }),
  hideReport: () => set({ isVisible: false }),
}))
