use async_trait::async_trait;
use chrono::NaiveDate;
use std::fmt::Debug;

#[async_trait]
pub trait NotificationI: Send + Sync {
    async fn send_summary(
        &self,
        date: &NaiveDate,
        user: &str,
        url_website: &str,
    ) -> Result<(), reqwest::Error>;
}

pub trait NotificationAdapterFactory: Send + Sync + Debug {
    fn create(&self, webhook_url: &str) -> Box<dyn NotificationI>;
}
