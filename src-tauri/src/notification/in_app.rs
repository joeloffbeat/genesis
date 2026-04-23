use crate::models::report::MorningReport;
use crate::notification::NotificationService;
use tauri::{AppHandle, Emitter};

pub struct InAppNotification {
    pub app: AppHandle,
}

impl NotificationService for InAppNotification {
    fn deliver(&self, report: &MorningReport) -> Result<(), String> {
        self.app
            .emit("morning_report_ready", report)
            .map_err(|e| e.to_string())
    }
}
