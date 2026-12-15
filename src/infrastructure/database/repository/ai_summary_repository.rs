use crate::domain::ai::model::{AiSummary, AiSummaryResponse, AiSummaryWithItems};
use crate::infrastructure::database::entities::{
    AiSummaryEntity, AiSummaryWithFeedItems, FeedItemEntity,
};
use crate::infrastructure::database::mappers::{
    ai_summary_to_domain, ai_summary_with_items_to_domain,
};
use crate::ports::repository_i::AiSummaryRepository;
use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Clone, Debug)]
pub struct PostgresAiSummaryRepository {
    pool: PgPool,
}

impl PostgresAiSummaryRepository {
    const FIELDS: &str = "id::bigint, ai_classification_id::bigint, content::json,target_day::date, created_at, updated_at";
    const FEED_ITEM_FIELDS: &str =
        "id::bigint, feed_id::bigint, guid, url, title, content, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl AiSummaryRepository for PostgresAiSummaryRepository {
    async fn save(
        &self,
        summary: &AiSummaryResponse,
        target_day: NaiveDate,
        ai_classification_id: &i64,
    ) -> Result<AiSummary, sqlx::Error> {
        let sql = format!(
            "INSERT INTO ai_summary(content, ai_classification_id,target_day) VALUES ($1, $2,$3) RETURNING {}",
            Self::FIELDS
        );
        let entity = sqlx::query_as::<_, AiSummaryEntity>(AssertSqlSafe(sql))
            .bind(Json(summary))
            .bind(ai_classification_id)
            .bind(target_day)
            .fetch_one(&self.pool)
            .await?;

        Ok(ai_summary_to_domain(entity))
    }

    async fn get_by_target_day_with_feed_items(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiSummaryWithItems>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM AI_SUMMARY ac WHERE DATE(ac.target_day) = $1",
            Self::FIELDS
        );
        let ai_summary = sqlx::query_as::<_, AiSummaryEntity>(AssertSqlSafe(sql))
            .bind(date)
            .fetch_optional(&self.pool)
            .await?;

        let Some(ai_summary) = ai_summary else {
            return Ok(None);
        };

        let sql = format!(
            "SELECT {} FROM feed_items fi INNER JOIN ai_classification_feed_items acfi ON acfi.feed_item_id = fi.id WHERE acfi.ai_classification_id = $1",
            Self::FEED_ITEM_FIELDS
        );
        let feed_items = sqlx::query_as::<_, FeedItemEntity>(AssertSqlSafe(sql))
            .bind(ai_summary.ai_classification_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(Some(ai_summary_with_items_to_domain(
            AiSummaryWithFeedItems {
                ai_summary,
                feed_items,
            },
        )))
    }
}
