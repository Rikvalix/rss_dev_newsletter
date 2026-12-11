use crate::domain::ai::model::AiSummaryResponse;
use crate::domain::database::model::{AiSummaryEntity, AiSummaryWithFeedItems, FeedItemEntity};
use chrono::NaiveDate;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Clone, Debug)]
pub struct AiSummaryRepository {
    pool: PgPool,
}

impl AiSummaryRepository {
    const FIELDS: &str =
        "id::bigint, ai_classification_id::bigint, content::json, created_at, updated_at";
    const FEED_ITEM_FIELDS: &str =
        "id::bigint, feed_id::bigint, guid, url, title, content, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }

    pub async fn save(
        &self,
        summary: &AiSummaryResponse,
        ai_classification_id: &i64,
    ) -> Result<AiSummaryEntity, sqlx::Error> {
        let sql = format!(
            "INSERT INTO ai_summary(content, ai_classification_id) VALUES ($1, $2) RETURNING {}",
            Self::FIELDS
        );
        let saved = sqlx::query_as::<_, AiSummaryEntity>(AssertSqlSafe(sql))
            .bind(Json(summary))
            .bind(ai_classification_id)
            .fetch_one(&self.pool)
            .await?;

        Ok(saved)
    }

    pub async fn get_by_creation_date_with_feed_items(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiSummaryWithFeedItems>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM AI_SUMMARY ac WHERE DATE(ac.created_at) = $1",
            Self::FIELDS
        );
        let ai_summary = sqlx::query_as::<_, AiSummaryEntity>(AssertSqlSafe(sql))
            .bind(date)
            .fetch_optional(&self.pool)
            .await?;

        if ai_summary.is_none() {
            return Ok(None);
        }
        let ai_summary = ai_summary.unwrap();

        let sql = format!(
            "SELECT {} FROM feed_items fi INNER JOIN ai_classification_feed_items acfi ON acfi.feed_item_id = fi.id WHERE acfi.ai_classification_id = $1",
            Self::FEED_ITEM_FIELDS
        );
        let feed_items = sqlx::query_as::<_, FeedItemEntity>(AssertSqlSafe(sql))
            .bind(ai_summary.ai_classification_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(Some(AiSummaryWithFeedItems {
            ai_summary,
            feed_items,
        }))
    }
}
