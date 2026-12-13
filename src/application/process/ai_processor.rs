use crate::application::services::ai_application_service::AiApplicationService;
use crate::domain::ai::errors::AiError;
use chrono::Utc;
use std::sync::Arc;

#[derive(Debug)]
pub struct AiProcessor {
    app_service: Arc<AiApplicationService>,
}

impl AiProcessor {
    pub fn new(app_service: Arc<AiApplicationService>) -> Self {
        AiProcessor { app_service }
    }

    pub async fn process(&self) -> Result<(), AiError> {
        let current_date = Utc::now().naive_utc().date();
        self.app_service.process_day(current_date).await
    }
}
