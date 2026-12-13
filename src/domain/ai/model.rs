use crate::domain::rss::model::FeedItem;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortFeedItem {
    pub id: i64,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiClassificationResponse {
    pub important_articles: Vec<AiClassificationItemResponse>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiClassificationItemResponse {
    pub id: i64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSummaryResponse {
    pub global_title: String,
    pub introduction: String,
    pub sections: Vec<AiSummaryContentItems>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSummaryContentItems {
    pub sub_title: String,
    pub source_ids: Vec<i64>,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct AiClassification {
    pub id: i64,
    pub content: AiClassificationResponse,
    pub target_day: chrono::NaiveDate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AiSummary {
    pub id: i64,
    pub ai_classification_id: i64,
    pub content: AiSummaryResponse,
    pub target_day: chrono::NaiveDate,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct AiSummaryWithItems {
    pub summary: AiSummary,
    pub feed_items: Vec<FeedItem>,
}
