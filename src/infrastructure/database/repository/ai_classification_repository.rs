use crate::domain::ai::model::{AiClassification, AiClassificationResponse};
use crate::infrastructure::database::entities::AiClassificationEntity;
use crate::infrastructure::database::mappers::ai_classification_to_domain;
use crate::ports::repository_i::AiClassificationRepository;
use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Clone, Debug)]
pub struct PostgresAiClassificationRepository {
    pool: PgPool,
}

impl PostgresAiClassificationRepository {
    const FIELDS: &str = "id::bigint, content::json,target_day::date, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl AiClassificationRepository for PostgresAiClassificationRepository {
    async fn save(
        &self,
        item: &AiClassificationResponse,
        target_day: NaiveDate,
        feed_items: &[i64],
    ) -> Result<AiClassification, sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        let sql = format!(
            "INSERT INTO AI_CLASSIFICATION(content,target_day) VALUES ($1,$2) RETURNING {}",
            Self::FIELDS
        );
        let entity = sqlx::query_as::<_, AiClassificationEntity>(AssertSqlSafe(sql))
            .bind(Json(item))
            .bind(target_day)
            .fetch_one(&mut *tx)
            .await?;

        sqlx::query(
            r#"
                    INSERT INTO ai_classification_feed_items (ai_classification_id, feed_item_id)
                    SELECT $1, unnest($2::bigint[])
                "#,
        )
        .bind(entity.id)
        .bind(feed_items.iter().collect::<Vec<_>>())
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(ai_classification_to_domain(entity))
    }

    async fn get_by_target_day(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiClassification>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM AI_CLASSIFICATION ac WHERE DATE(ac.target_day) = $1",
            Self::FIELDS
        );
        let row = sqlx::query_as::<_, AiClassificationEntity>(AssertSqlSafe(sql))
            .bind(date)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(ai_classification_to_domain))
    }
}
