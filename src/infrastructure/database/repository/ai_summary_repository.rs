use crate::domain::ai::model::{AiSummary, AiSummaryResponse, AiSummaryWithItems};
use crate::infrastructure::database::entities::{
    AiSummaryEntity, AiSummaryWithFeedItems, FeedItemEntity,
};
use crate::infrastructure::database::mappers::ai_summary_with_items_to_domain;
use crate::ports::repository_i::AiSummaryRepository;
use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;
use sqlx::types::Json;

#[derive(Clone, Debug)]
pub struct PostgresAiSummaryRepository {
    pool: PgPool,
}

impl PostgresAiSummaryRepository {
    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl AiSummaryRepository for PostgresAiSummaryRepository {
    async fn save(
        &self,
        summary: &AiSummaryResponse,
        ai_classification_id: &i64,
    ) -> Result<AiSummary, sqlx::Error> {
        let entity = sqlx::query_as::<_, AiSummaryEntity>(
            r#"
                    INSERT INTO ai_summary(content,ai_classification_id)
                    VALUES ($1, $2)
                     RETURNING id::bigint,ai_classification_id::bigint, content::json, created_at, updated_at
                "#,
        )
        .bind(Json(summary))
        .bind(ai_classification_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(crate::infrastructure::database::mappers::ai_summary_to_domain(entity))
    }

    async fn get_by_creation_date_with_feed_items(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiSummaryWithItems>, sqlx::Error> {
        let ai_summary = sqlx::query_as::<_, AiSummaryEntity>(r#"
            SELECT id::bigint,ai_classification_id::bigint, content::json, created_at, updated_at FROM AI_SUMMARY ac WHERE DATE(ac.created_at) = $1
        "#)
            .bind(date)
            .fetch_optional(&self.pool)
            .await?;

        let Some(ai_summary) = ai_summary else {
            return Ok(None);
        };

        let feed_items: Vec<FeedItemEntity> = sqlx::query_as::<_, FeedItemEntity>(
            r#"
            SELECT id::bigint, feed_id::bigint,guid,url,title,content, updated_at FROM feed_items  fi
                inner join ai_classification_feed_items acfi on acfi.feed_item_id = fi.id
                where acfi.ai_classification_id = $1
            "#,
        )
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
