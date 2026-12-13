use crate::application::services::rss_application_service::RssApplicationService;
use chrono::Utc;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct RssProcessor {
    app_service: Arc<RssApplicationService>,
}

impl RssProcessor {
    pub fn new(app_service: Arc<RssApplicationService>) -> Self {
        RssProcessor { app_service }
    }

    pub async fn process(&self) -> Result<(), Box<dyn std::error::Error>> {
        let current_date = Utc::now().naive_utc().date();
        self.app_service.process_day(current_date).await
    }
}
