use crate::domain::ai::model::{AiClassificationResponse, AiSummaryResponse};
use crate::domain::database::model::SummaryMetadata;
use sqlx::types::{Json, Uuid};

#[derive(Debug, sqlx::FromRow)]
pub struct FeedEntity {
    pub id: i64,
    pub title: String,
    pub url: String,
    pub feed_type: String,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct FeedItemEntity {
    pub id: i64,
    pub feed_id: i64,
    pub guid: String,
    pub url: Option<String>,
    pub title: String,
    pub content: Option<String>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct AiClassificationEntity {
    pub id: i64,
    pub content: Json<AiClassificationResponse>,
    pub target_day: chrono::NaiveDate,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct AiSummaryEntity {
    pub id: i64,
    pub ai_classification_id: i64,
    pub content: Json<AiSummaryResponse>,
    pub target_day: chrono::NaiveDate,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct AiSummaryWithFeedItems {
    pub ai_summary: AiSummaryEntity,
    pub feed_items: Vec<FeedItemEntity>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct NotificationEntity {
    pub id: i64,
    pub target: String,
    pub url: String,
    pub target_user: String,
    pub active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, sqlx::FromRow)]
pub struct SummaryEntity {
    pub id: i64,
    pub public_id: Uuid,
    pub ai_summary_id: i64,
    pub title: String,
    pub content: String,
    pub metadata: Json<SummaryMetadata>,
    pub target_day: chrono::NaiveDate,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
