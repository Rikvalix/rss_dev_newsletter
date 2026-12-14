use async_trait::async_trait;
use chrono::NaiveDate;

#[async_trait]
pub trait NotificationI: Send + Sync {
    async fn send_summary(
        &self,
        date: &NaiveDate,
        user: &str,
        url_website: &str,
    ) -> Result<(), reqwest::Error>;
}
