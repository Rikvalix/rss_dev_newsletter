use crate::domain::ai::errors::AiError;
use crate::domain::ai::model::AiSummaryWithItems;
use crate::domain::database::model::SummaryMetadata;
use crate::infrastructure::markdown_generator::generator::summary_generator;
use crate::infrastructure::notification::discord::DiscordAdapter;
use crate::ports::notification_i::NotificationI;
use crate::ports::repository_i::{
    AiSummaryRepository, FeedItemRepository, NotificationRepository, SummaryRepository,
};
use chrono::Utc;
use log::error;
use std::error::Error;
use std::sync::Arc;

#[derive(Debug)]
pub struct MarkdownNotificationProcessor {
    pub ai_summary_repository: Arc<dyn AiSummaryRepository>,
    pub feed_item_repository: Arc<dyn FeedItemRepository>,
    pub notification_repository: Arc<dyn NotificationRepository>,
    pub summary_repository: Arc<dyn SummaryRepository>,
    pub website: String,
}

impl MarkdownNotificationProcessor {
    pub fn new(
        ai_summary_repository: Arc<dyn AiSummaryRepository>,
        feed_item_repository: Arc<dyn FeedItemRepository>,
        notification_repository: Arc<dyn NotificationRepository>,
        summary_repository: Arc<dyn SummaryRepository>,
        website: &str,
    ) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            ai_summary_repository,
            feed_item_repository,
            notification_repository,
            summary_repository,
            website: website.to_owned(),
        })
    }

    pub async fn process(&self) -> Result<(), AiError> {
        let current_date = Utc::now().naive_utc().date();

        let current_summary_items: Option<AiSummaryWithItems> = self
            .ai_summary_repository
            .get_by_creation_date_with_feed_items(&current_date)
            .await
            .map_err(|err| {
                error!("Error getting summary for {}: {}", current_date, err);
            })
            .unwrap();

        if current_summary_items.is_none() {
            return Ok(());
        }

        let current_summary_items: AiSummaryWithItems = current_summary_items.unwrap();

        let markdown_gen = summary_generator(
            &current_summary_items.summary.content,
            &current_summary_items.feed_items,
        );

        self.summary_repository
            .save(
                &current_summary_items.summary,
                &markdown_gen,
                &SummaryMetadata {
                    model: Some("mistral-small-latest".to_string()),
                },
            )
            .await
            .unwrap();

        let target_users = self.notification_repository.get_all(true).await.unwrap();

        for user in target_users {
            let discord = DiscordAdapter::new(&user.url);
            discord
                .unwrap()
                .send_summary(&current_date, &user.target_user, &self.website)
                .await?;
        }
        Ok(())
    }
}
