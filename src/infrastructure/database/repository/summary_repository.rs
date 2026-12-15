use crate::domain::ai::model::AiSummary;
use crate::domain::database::model::SummaryMetadata;
use crate::domain::summary::model::Summary;
use crate::infrastructure::database::entities::SummaryEntity;
use crate::infrastructure::database::mappers::summary_to_domain;
use crate::ports::repository_i::SummaryRepository;
use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Debug, Clone)]
pub struct PostgresSummaryRepository {
    pub pool: PgPool,
}

impl PostgresSummaryRepository {
    const FIELDS: &str = "id::bigint, public_id::uuid, ai_summary_id::bigint, title, content, metadata,target_day::date, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl SummaryRepository for PostgresSummaryRepository {
    async fn save(
        &self,
        ai_summary: &AiSummary,
        markdown_content: &str,
        date: &NaiveDate,
        metadata: &SummaryMetadata,
    ) -> Result<Summary, sqlx::Error> {
        let sql = format!(
            "INSERT INTO SUMMARY (ai_summary_id, title, content, metadata, target_day) VALUES ($1, $2, $3, $4, $5) RETURNING {}",
            Self::FIELDS
        );
        let entity = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .bind(ai_summary.id)
            .bind(&ai_summary.content.global_title)
            .bind(markdown_content)
            .bind(Json(metadata))
            .bind(date)
            .fetch_one(&self.pool)
            .await?;

        Ok(summary_to_domain(entity))
    }

    async fn find_by_target_day(&self, date: &NaiveDate) -> Result<Option<Summary>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM SUMMARY WHERE DATE(created_at) = $1",
            Self::FIELDS
        );
        let row = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .bind(date)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(summary_to_domain))
    }

    async fn find_by_public_id(&self, public_id: String) -> Result<Option<Summary>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM SUMMARY s WHERE s.public_id::text = $1",
            Self::FIELDS
        );
        let row = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .bind(&public_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(summary_to_domain))
    }

    async fn find_latest(&self) -> Result<Option<Summary>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM SUMMARY ORDER BY id::bigint DESC LIMIT 1",
            Self::FIELDS
        );
        let row = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(summary_to_domain))
    }

    async fn find_all(&self) -> Result<Vec<Summary>, sqlx::Error> {
        let sql = format!("SELECT {} FROM SUMMARY ORDER BY id DESC", Self::FIELDS);
        let rows = sqlx::query_as::<_, SummaryEntity>(AssertSqlSafe(sql))
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(summary_to_domain).collect())
    }
}
