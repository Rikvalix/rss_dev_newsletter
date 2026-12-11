use crate::domain::database::model::FeedEntity;
use crate::domain::rss::model::Feed;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Clone, Debug)]
pub struct FeedRepository {
    pool: PgPool,
}

impl FeedRepository {
    const FIELDS: &str = "id::bigint, title, url, feed_type, is_active, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }

    pub async fn save(&self, feed: &Feed) -> Result<FeedEntity, sqlx::Error> {
        if let Some(existing_feed) = self.find_by_title(&feed.title).await? {
            return Ok(existing_feed);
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

        Ok(saved)
    }

    pub async fn find_all(&self, is_active: bool) -> Result<Vec<FeedEntity>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM FEEDS f WHERE f.is_active = $1",
            Self::FIELDS
        );
        let feeds = sqlx::query_as::<_, FeedEntity>(AssertSqlSafe(sql))
            .bind(is_active)
            .fetch_all(&self.pool)
            .await?;

        Ok(feeds)
    }

    pub async fn find_by_title(&self, title: &str) -> Result<Option<FeedEntity>, sqlx::Error> {
        let sql = format!("SELECT {} FROM feeds WHERE title = $1", Self::FIELDS);
        let feed = sqlx::query_as::<_, FeedEntity>(AssertSqlSafe(sql))
            .bind(title)
            .fetch_optional(&self.pool)
            .await?;

        Ok(feed)
    }
}
