use crate::ports::notification_i::{NotificationAdapterFactory, NotificationI};
use async_trait::async_trait;
use chrono::NaiveDate;
use reqwest::multipart::Form;
use serde_json::json;
use std::fmt::Debug;

#[derive(Debug)]
pub struct DiscordAdapter {
    client: reqwest::Client,
    base_url: String,
}

#[derive(Debug, Default)]
pub struct DiscordAdapterFactory;

impl NotificationAdapterFactory for DiscordAdapterFactory {
    fn create(&self, webhook_url: &str) -> Box<dyn NotificationI> {
        Box::new(DiscordAdapter::new(webhook_url))
    }
}

#[async_trait]
impl NotificationI for DiscordAdapter {
    async fn send_summary(
        &self,
        date: &NaiveDate,
        user: &str,
        url_website: &str,
    ) -> Result<(), reqwest::Error> {
        let payload_json = json!({
            "content": format!("**Bonjour {}, le brief IA du {}** est disponible à ce [lien]({})!**",user,date,url_website),
            "username": "Bot Aggrégateur RSS"
        })
            .to_string();

        let form = Form::new().text("payload_json", payload_json);

        let response = self
            .client
            .post(&self.base_url)
            .multipart(form)
            .send()
            .await?;

        response.error_for_status()?;

        Ok(())
    }
}

impl DiscordAdapter {
    pub fn new(webhook_url: &str) -> Self {
        DiscordAdapter {
            client: reqwest::Client::new(),
            base_url: webhook_url.to_string(),
        }
    }
}
