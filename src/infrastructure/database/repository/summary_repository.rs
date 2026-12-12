use crate::domain::database::model::{AiSummaryEntity, SummaryEntity, SummaryMetadata};
use chrono::NaiveDate;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Debug, Clone)]
pub struct SummaryRepository {
    pub pool: PgPool,
}

impl SummaryRepository {
    const FIELDS: &str = "id::bigint, public_id::uuid, ai_summary_id::bigint, title, content, metadata, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }

    pub async fn save(
        &self,
        ai_summary_response: &AiSummaryEntity,
        markdown_content: &String,
        metadata: &SummaryMetadata,
    ) -> Result<SummaryEntity, sqlx::Error> {
        let sql = format!(
            "INSERT INTO SUMMARY (ai_summary_id, title, content, metadata) VALUES ($1, $2, $3, $4) RETURNING {}",
            Self::FIELDS
        );
        let saved = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .bind(&ai_summary_response.id)
            .bind(&ai_summary_response.content.global_title)
            .bind(markdown_content)
            .bind(Json(metadata))
            .fetch_one(&self.pool)
            .await?;

        Ok(saved)
    }

    pub async fn find_by_creation_date(
        &self,
        date: &NaiveDate,
    ) -> Result<Option<SummaryEntity>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM SUMMARY WHERE DATE(created_at) = $1",
            Self::FIELDS
        );
        let saved = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .bind(date)
            .fetch_optional(&self.pool)
            .await?;

        Ok(saved)
    }

    pub async fn find_by_public_id(
        &self,
        public_id: String,
    ) -> Result<Option<SummaryEntity>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM SUMMARY s WHERE s.public_id::text = $1",
            Self::FIELDS
        );
        let saved = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .bind(public_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(saved)
    }

    pub async fn find_latest(&self) -> Result<Option<SummaryEntity>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM SUMMARY ORDER BY id::bigint DESC LIMIT 1",
            Self::FIELDS
        );
        let saved = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .fetch_optional(&self.pool)
            .await?;
        Ok(saved)
    }

    pub async fn find_all(&self) -> Result<Vec<SummaryEntity>, sqlx::Error> {
        let sql = format!("SELECT {} FROM SUMMARY ORDER BY id DESC", Self::FIELDS);
        let all = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .fetch_all(&self.pool)
            .await?;

        Ok(all)
    }
}
