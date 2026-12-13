use crate::domain::ai::model::AiClassificationResponse;
use crate::domain::database::model::AiClassificationEntity;
use crate::ports::repository_i::AiClassificationRepository;
use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;
use sqlx::types::Json;

#[derive(Clone, Debug)]
pub struct PostgresAiClassificationRepository {
    pool: PgPool,
}

impl PostgresAiClassificationRepository {
    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl AiClassificationRepository for PostgresAiClassificationRepository {
    async fn save(
        &self,
        item: &AiClassificationResponse,
        feed_items: &[i64],
    ) -> Result<AiClassificationEntity, sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        let classification = sqlx::query_as::<_, AiClassificationEntity>(
            r#"
                INSERT INTO AI_CLASSIFICATION(content)
                VALUES($1)
                RETURNING id::bigint,content::json, created_at, updated_at
            "#,
        )
        .bind(Json(item))
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query(
            r#"
                    INSERT INTO ai_classification_feed_items (ai_classification_id, feed_item_id)
                    SELECT $1, unnest($2::bigint[])
                "#,
        )
        .bind(classification.id)
        .bind(feed_items.iter().collect::<Vec<_>>())
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(classification)
    }

    async fn get_by_creation_date(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiClassificationEntity>, sqlx::Error> {
        let entity: Option<AiClassificationEntity> = sqlx::query_as::<_, AiClassificationEntity>(r#"
            SELECT id::bigint,content::json, created_at, updated_at FROM AI_CLASSIFICATION ac WHERE DATE(ac.created_at) = $1
        "#)
            .bind(date)
            .fetch_optional(&self.pool)
            .await?;

        Ok(entity)
    }
}
