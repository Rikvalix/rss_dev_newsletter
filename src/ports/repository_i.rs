use crate::domain::ai::model::{
    AiClassification, AiClassificationResponse, AiSummary, AiSummaryResponse, AiSummaryWithItems,
};
use crate::domain::database::model::SummaryMetadata;
use crate::domain::notification::model::Notification;
use crate::domain::rss::model::{Feed, FeedItem};
use crate::domain::rss::value_objects::{FeedId, Guid};
use crate::domain::summary::model::Summary;
use crate::infrastructure::database::entities::SummaryEntity;
use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::AssertSqlSafe;
use std::fmt::Debug;
use std::format;

#[async_trait]
pub trait FeedRepository: Send + Sync + Debug {
    async fn save(&self, feed: &Feed) -> Result<Feed, sqlx::Error>;
    async fn find_all(&self, is_active: bool) -> Result<Vec<Feed>, sqlx::Error>;
    async fn find_by_title(&self, title: &str) -> Result<Option<Feed>, sqlx::Error>;
}

#[async_trait]
pub trait FeedItemRepository: Send + Sync + Debug {
    async fn save(&self, item: &FeedItem, feed_id: &FeedId) -> Result<FeedItem, sqlx::Error>;
    async fn find_by_guid(&self, guid: &Guid) -> Result<Option<FeedItem>, sqlx::Error>;
    async fn find_by_creation_date(&self, date: &NaiveDate) -> Result<Vec<FeedItem>, sqlx::Error>;
}

#[async_trait]
pub trait AiClassificationRepository: Send + Sync + Debug {
    async fn save(
        &self,
        item: &AiClassificationResponse,
        feed_items: &[i64],
    ) -> Result<AiClassification, sqlx::Error>;
    async fn get_by_creation_date(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiClassification>, sqlx::Error>;
}

#[async_trait]
pub trait AiSummaryRepository: Send + Sync + Debug {
    async fn save(
        &self,
        summary: &AiSummaryResponse,
        ai_classification_id: &i64,
    ) -> Result<AiSummary, sqlx::Error>;
    async fn get_by_creation_date_with_feed_items(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiSummaryWithItems>, sqlx::Error>;
}

#[async_trait]
pub trait NotificationRepository: Send + Sync + Debug {
    async fn get_all(&self, active: bool) -> Result<Vec<Notification>, sqlx::Error>;
}

#[async_trait]
pub trait SummaryRepository: Send + Sync + Debug {
    async fn save(
        &self,
        ai_summary: &AiSummary,
        markdown_content: &str,
        metadata: &SummaryMetadata,
    ) -> Result<Summary, sqlx::Error>;
    async fn find_by_creation_date(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<SummaryEntity>, sqlx::Error>;
    async fn find_by_public_id(&self, public_id: String) -> Result<Option<Summary>, sqlx::Error>;
    async fn find_latest(&self) -> Result<Option<Summary>, sqlx::Error>;
    async fn find_all(&self) -> Result<Vec<Summary>, sqlx::Error>;
}
