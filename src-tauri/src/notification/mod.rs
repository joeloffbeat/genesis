use crate::models::report::MorningReport;

pub trait NotificationService: Send + Sync {
    fn deliver(&self, report: &MorningReport) -> Result<(), String>;
}

pub mod in_app;
