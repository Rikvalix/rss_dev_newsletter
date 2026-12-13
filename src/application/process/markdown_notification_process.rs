use crate::application::services::markdown_notification_service::MarkdownNotificationApplicationService;
use crate::domain::ai::errors::AiError;
use chrono::Utc;
use std::sync::Arc;

#[derive(Debug)]
pub struct MarkdownNotificationProcessor {
    app_service: Arc<MarkdownNotificationApplicationService>,
}

impl MarkdownNotificationProcessor {
    pub fn new(app_service: Arc<MarkdownNotificationApplicationService>) -> Self {
        MarkdownNotificationProcessor { app_service }
    }

    pub async fn process(&self) -> Result<(), AiError> {
        let current_date = Utc::now().naive_utc().date();
        self.app_service.process_day(current_date, false).await
    }
}
