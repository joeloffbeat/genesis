import { invoke } from '@tauri-apps/api/core'
import type { MorningReport } from '../types'

export const generateMorningReport = (): Promise<MorningReport> =>
  invoke('generate_morning_report')

export const getReports = (): Promise<{ id: string; generated_at: string; void_duration_secs: number | null }[]> =>
  invoke('get_reports')

export const recordVoidEntry = (): Promise<void> =>
  invoke('record_void_entry')

export const recordVoidExit = (): Promise<void> =>
  invoke('record_void_exit')
