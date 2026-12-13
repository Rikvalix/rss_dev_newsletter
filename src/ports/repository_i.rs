use crate::domain::ai::model::{AiClassificationResponse, AiSummaryResponse};
use crate::domain::database::model::{
    AiClassificationEntity, AiSummaryEntity, AiSummaryWithFeedItems, FeedEntity, FeedItemEntity,
    NotificationEntity, SummaryEntity, SummaryMetadata,
};
use crate::domain::rss::model::{Feed, FeedItem};
use async_trait::async_trait;
use chrono::NaiveDate;
use std::fmt::Debug;

#[async_trait]
pub trait FeedRepository: Send + Sync + Debug {
    async fn save(&self, feed: &Feed) -> Result<FeedEntity, sqlx::Error>;
    async fn find_all(&self, is_active: bool) -> Result<Vec<FeedEntity>, sqlx::Error>;
    async fn find_by_title(&self, title: &str) -> Result<Option<FeedEntity>, sqlx::Error>;
}

#[async_trait]
pub trait FeedItemRepository: Send + Sync + Debug {
    async fn save(
        &self,
        item: &FeedItem,
        feed_id: &i64,
    ) -> Result<FeedItemEntity, sqlx::Error>;
    async fn find_by_guid(&self, guid: &str) -> Result<Option<FeedItemEntity>, sqlx::Error>;
    async fn find_by_creation_date(
        &self,
        date: &NaiveDate,
    ) -> Result<Vec<FeedItemEntity>, sqlx::Error>;
}

#[async_trait]
pub trait AiClassificationRepository: Send + Sync + Debug {
    async fn save(
        &self,
        item: &AiClassificationResponse,
        feed_items: &[i64],
    ) -> Result<AiClassificationEntity, sqlx::Error>;
    async fn get_by_creation_date(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiClassificationEntity>, sqlx::Error>;
}

#[async_trait]
pub trait AiSummaryRepository: Send + Sync + Debug {
    async fn save(
        &self,
        summary: &AiSummaryResponse,
        ai_classification_id: &i64,
    ) -> Result<AiSummaryEntity, sqlx::Error>;
    async fn get_by_creation_date_with_feed_items(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiSummaryWithFeedItems>, sqlx::Error>;
}

#[async_trait]
pub trait NotificationRepository: Send + Sync + Debug {
    async fn get_all(&self, active: bool) -> Result<Vec<NotificationEntity>, sqlx::Error>;
}

#[async_trait]
pub trait SummaryRepository: Send + Sync + Debug {
    async fn save(
        &self,
        ai_summary_response: &AiSummaryEntity,
        markdown_content: &String,
        metadata: &SummaryMetadata,
    ) -> Result<SummaryEntity, sqlx::Error>;
    async fn find_by_public_id(
        &self,
        public_id: String,
    ) -> Result<Option<SummaryEntity>, sqlx::Error>;
    async fn find_latest(&self) -> Result<Option<SummaryEntity>, sqlx::Error>;
    async fn find_all(&self) -> Result<Vec<SummaryEntity>, sqlx::Error>;
}
