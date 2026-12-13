use crate::domain::ai::errors::AiError;
use crate::domain::ai::model::{AiClassification, ShortFeedItem};
use crate::domain::ai::services::daily_guard::DailyGuard;
use crate::domain::ai::services::important_articles_selector::ImportantArticlesSelector;
use crate::infrastructure::ai::mistral::MistralAdapter;
use crate::ports::ai_i::AiI;
use crate::ports::repository_i::{
    AiClassificationRepository, AiSummaryRepository, FeedItemRepository,
};
use chrono::NaiveDate;
use log::{error, info};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct AiApplicationService {
    ai_client: MistralAdapter,
    ai_classification_repository: Arc<dyn AiClassificationRepository>,
    ai_summary_repository: Arc<dyn AiSummaryRepository>,
    feed_item_repository: Arc<dyn FeedItemRepository>,
}

impl AiApplicationService {
    pub fn new(
        ai_client: MistralAdapter,
        ai_classification_repository: Arc<dyn AiClassificationRepository>,
        ai_summary_repository: Arc<dyn AiSummaryRepository>,
        feed_item_repository: Arc<dyn FeedItemRepository>,
    ) -> Self {
        AiApplicationService {
            ai_client,
            ai_classification_repository,
            ai_summary_repository,
            feed_item_repository,
        }
    }

    pub async fn process_day(&self, date: NaiveDate) -> Result<(), AiError> {
        let classification = self
            .ai_classification_repository
            .get_by_target_day(&date)
            .await
            .map_err(|err| {
                error!(
                    "Fail to check if classification has been generated for {} : {}",
                    &date, err
                )
            })
            .unwrap();

        if DailyGuard::needs_classification(&classification) {
            self.process_classification(&date).await?;
        } else {
            info!("AI classification has been already proceed");
        }

        let summary = self
            .ai_summary_repository
            .get_by_target_day_with_feed_items(&date)
            .await
            .map_err(|err| {
                error!(
                    "Fail to check if summary has been generated for {} : {}",
                    &date, err
                )
            })
            .unwrap();

        if DailyGuard::needs_summary(&summary) {
            self.process_summary(&date).await?;
        } else {
            info!("AI summary has been already proceed");
        }
        Ok(())
    }

    async fn process_classification(&self, date: &NaiveDate) -> Result<(), AiError> {
        let today_feeds = self
            .feed_item_repository
            .find_by_creation_date(date)
            .await
            .map_err(|err| error!("Fail to find feeds items: {}", err))
            .unwrap();

        if !DailyGuard::has_items_today(&today_feeds) {
            info!("No items to process");
            return Ok(());
        }

        let short_items: Vec<ShortFeedItem> = today_feeds
            .iter()
            .map(|f| ShortFeedItem {
                id: f.id.map(|i| i.0).unwrap_or(0),
                title: f.title.clone(),
            })
            .collect();

        let classified_items = self
            .ai_client
            .generate_classification(&short_items)
            .await
            .map_err(|err| {
                error!("Failed to generate classification: {}", err);
                AiError {
                    message: err.to_string(),
                }
            })?;

        let selected_items_id = ImportantArticlesSelector::select_valid_ids(
            &classified_items.important_articles,
            &today_feeds,
        );

        let classification = self
            .ai_classification_repository
            .save(&classified_items, *date, &selected_items_id)
            .await
            .map_err(|err| AiError {
                message: format!("Failed to save classification: {}", err),
            })?;

        info!(
            "Saved classification for date {} with id {}",
            date, classification.id
        );

        Ok(())
    }

    async fn process_summary(&self, date: &NaiveDate) -> Result<(), AiError> {
        let classification_opt: Option<AiClassification> = self
            .ai_classification_repository
            .get_by_target_day(date)
            .await
            .map_err(|err| {
                error!(
                    "Fail to get AI classification entity for date {} : {}",
                    &date, err
                )
            })
            .unwrap();

        if !DailyGuard::requires_classification(&classification_opt) {
            return Ok(());
        }

        let classified_entity = classification_opt.unwrap();

        let summary_generated = self
            .ai_client
            .generate_summary(&classified_entity.content.important_articles)
            .await
            .map_err(|err| {
                error!("Failed to generate summary: {}", err);
                AiError {
                    message: err.to_string(),
                }
            })?;

        let ai_summary = self
            .ai_summary_repository
            .save(&summary_generated, *date, &classified_entity.id)
            .await
            .map_err(|err| AiError {
                message: format!("Failed to save summary: {}", err),
            })?;

        info!("Saved summary for date {} with id {}", date, ai_summary.id);

        Ok(())
    }
}
