use crate::domain::ai::errors::AiError;
use crate::domain::ai::model::AiSummaryWithItems;
use crate::domain::ai::services::daily_guard::DailyGuard;
use crate::domain::database::model::SummaryMetadata;
use crate::domain::summary::services::newsletter_composer::NewsletterComposer;
use crate::infrastructure::notification::discord::DiscordAdapter;
use crate::ports::notification_i::NotificationI;
use crate::ports::repository_i::{AiSummaryRepository, NotificationRepository, SummaryRepository};
use chrono::NaiveDate;
use log::{error, info};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct MarkdownNotificationApplicationService {
    ai_summary_repository: Arc<dyn AiSummaryRepository>,
    notification_repository: Arc<dyn NotificationRepository>,
    summary_repository: Arc<dyn SummaryRepository>,
    website: String,
}

impl MarkdownNotificationApplicationService {
    pub fn new(
        ai_summary_repository: Arc<dyn AiSummaryRepository>,
        notification_repository: Arc<dyn NotificationRepository>,
        summary_repository: Arc<dyn SummaryRepository>,
        website: &str,
    ) -> Self {
        Self {
            ai_summary_repository,
            notification_repository,
            summary_repository,
            website: website.to_owned(),
        }
    }

    pub async fn process_day(&self, date: NaiveDate, notification: bool) -> Result<(), AiError> {
        let current_summary_items: Option<AiSummaryWithItems> = self
            .ai_summary_repository
            .get_by_target_day_with_feed_items(&date)
            .await
            .map_err(|err| {
                error!("Error getting summary for {}: {}", date, err);
            })
            .unwrap();

        if !DailyGuard::needs_summary(&current_summary_items) {
            info!("AI Summary has been already generated for {}", date);
            return Ok(());
        }

        self.generate_markdown(current_summary_items.unwrap(), &date)
            .await?;
        if notification {
            self.send_notifications(&date).await?;
        }

        Ok(())
    }

    async fn generate_markdown(
        &self,
        summary_items: AiSummaryWithItems,
        date: &NaiveDate,
    ) -> Result<(), sqlx::Error> {
        let content =
            NewsletterComposer::compose(&summary_items.summary.content, &summary_items.feed_items);

        self.summary_repository
            .save(
                &summary_items.summary,
                &content.0,
                date,
                &SummaryMetadata {
                    model: Some("mistral-small-latest".to_string()),
                },
            )
            .await?;
        info!("Summary saved for {}", date);
        Ok(())
    }

    async fn send_notifications(&self, date: &NaiveDate) -> Result<(), reqwest::Error> {
        let target_users = self.notification_repository.get_all(true).await.unwrap();

        for user in target_users {
            DiscordAdapter::new(&user.url)
                .send_summary(date, &user.target_user, &self.website)
                .await?;
        }
        info!("Notifications sent for {}", date);
        Ok(())
    }
}
