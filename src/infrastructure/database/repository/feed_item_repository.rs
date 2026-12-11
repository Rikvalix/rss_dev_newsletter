use crate::domain::database::model::FeedItemEntity;
use crate::domain::rss::model::FeedItem;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Clone, Debug)]
pub struct FeedItemRepository {
    pool: PgPool,
}

impl FeedItemRepository {
    const FIELDS: &str =
        "id::bigint, feed_id::bigint, guid, url, title, content, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }

    pub async fn save(
        &self,
        item: &FeedItem,
        feed_id: &i64,
    ) -> Result<FeedItemEntity, sqlx::Error> {
        if let Some(existing_feed_item) = self.find_by_guid(&item.guid).await? {
            return Ok(existing_feed_item);
        }

        let sql = format!(
            "INSERT INTO FEED_ITEMS (feed_id, guid, title, url, content, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING {}",
            Self::FIELDS
        );
        let saved = sqlx::query_as::<_, FeedItemEntity>(AssertSqlSafe(sql))
            .bind(feed_id)
            .bind(&item.guid)
            .bind(&item.title)
            .bind(&item.url)
            .bind(&item.content)
            .bind(chrono::Utc::now())
            .bind(chrono::Utc::now())
            .fetch_one(&self.pool)
            .await?;

        Ok(saved)
    }

    pub async fn find_by_guid(&self, guid: &str) -> Result<Option<FeedItemEntity>, sqlx::Error> {
        let sql = format!("SELECT {} FROM FEED_ITEMS WHERE guid = $1", Self::FIELDS);
        let feed_item = sqlx::query_as::<_, FeedItemEntity>(AssertSqlSafe(sql))
            .bind(guid)
            .fetch_optional(&self.pool)
            .await?;

        Ok(feed_item)
    }

    pub async fn find_by_creation_date(
        &self,
        date: &chrono::NaiveDate,
    ) -> Result<Vec<FeedItemEntity>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM feed_items f WHERE DATE(f.created_at) = $1",
            Self::FIELDS
        );
        let feeds = sqlx::query_as::<_, FeedItemEntity>(AssertSqlSafe(sql))
            .bind(date)
            .fetch_all(&self.pool)
            .await?;
        Ok(feeds)
    }
}
