use crate::domain::ai::model::AiClassificationResponse;
use crate::domain::database::model::AiClassificationEntity;
use chrono::NaiveDate;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Clone, Debug)]
pub struct AiClassificationRepository {
    pool: PgPool,
}

impl AiClassificationRepository {
    const FIELDS: &str = "id::bigint, content::json, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }

    pub async fn save(
        &self,
        item: &AiClassificationResponse,
        feed_items: &Vec<i64>,
    ) -> Result<AiClassificationEntity, sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        let sql = format!(
            "INSERT INTO AI_CLASSIFICATION(content) VALUES ($1) RETURNING {}",
            Self::FIELDS
        );
        let classification = sqlx::query_as::<_, AiClassificationEntity>(AssertSqlSafe(sql))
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
        .bind(&feed_items.iter().map(|id| id).collect::<Vec<_>>())
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(classification)
    }

    pub async fn get_by_creation_date(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<AiClassificationEntity>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM AI_CLASSIFICATION ac WHERE DATE(ac.created_at) = $1",
            Self::FIELDS
        );
        let entity = sqlx::query_as::<_, AiClassificationEntity>(AssertSqlSafe(sql))
            .bind(date)
            .fetch_optional(&self.pool)
            .await?;

        Ok(entity)
    }
}
