use crate::domain::rss::model::Feed;
use crate::infrastructure::database::entities::FeedEntity;
use crate::infrastructure::database::mappers::feed_to_domain;
use crate::ports::repository_i::FeedRepository;
use async_trait::async_trait;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Clone, Debug)]
pub struct PostgresFeedRepository {
    pool: PgPool,
}

impl PostgresFeedRepository {
    const FIELDS: &str = "id::bigint, title, url, feed_type, is_active, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl FeedRepository for PostgresFeedRepository {
    async fn save(&self, feed: &Feed) -> Result<Feed, sqlx::Error> {
        if let Some(existing) = self.find_by_title(&feed.title).await? {
            return Ok(existing);
        }

        let sql = format!(
            "INSERT INTO FEEDS (title, url, feed_type, is_active) VALUES ($1, $2, $3, $4) RETURNING {}",
            Self::FIELDS
        );
        let saved = sqlx::query_as::<_, FeedEntity>(AssertSqlSafe(sql))
            .bind(&feed.title)
            .bind(&feed.url)
            .bind(&feed.feed_type.to_string())
            .bind(feed.is_active)
            .fetch_one(&self.pool)
            .await?;

        Ok(feed_to_domain(saved))
    }

    async fn find_all(&self, is_active: bool) -> Result<Vec<Feed>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM FEEDS f WHERE f.is_active = $1",
            Self::FIELDS
        );
        let rows = sqlx::query_as::<_, FeedEntity>(AssertSqlSafe(sql))
            .bind(is_active)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(feed_to_domain).collect())
    }

    async fn find_by_title(&self, title: &str) -> Result<Option<Feed>, sqlx::Error> {
        let sql = format!("SELECT {} FROM feeds WHERE title = $1", Self::FIELDS);
        let row = sqlx::query_as::<_, FeedEntity>(AssertSqlSafe(sql))
            .bind(title)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(feed_to_domain))
    }
}
