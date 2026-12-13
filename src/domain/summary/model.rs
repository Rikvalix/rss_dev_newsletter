use crate::domain::database::model::SummaryMetadata;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Summary {
    pub id: i64,
    pub public_id: Uuid,
    pub ai_summary_id: i64,
    pub title: String,
    pub content: String,
    pub metadata: SummaryMetadata,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
