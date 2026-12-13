use crate::domain::database::model::FeedItemEntity;
use crate::domain::rss::model::FeedItem;
use crate::ports::repository_i::FeedItemRepository;
use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;

#[derive(Clone, Debug)]
pub struct PostgresFeedItemRepository {
    pool: PgPool,
}

impl PostgresFeedItemRepository {
    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl FeedItemRepository for PostgresFeedItemRepository {
    async fn save(&self, item: &FeedItem, feed_id: &i64) -> Result<FeedItemEntity, sqlx::Error> {
        if let Some(existing_feed_item) = self.find_by_guid(&item.guid).await? {
            return Ok(existing_feed_item);
        }

        let saved = sqlx::query_as::<_, FeedItemEntity>(
            r#"
                insert into FEED_ITEMS (feed_id, guid, title, url, content, created_at, updated_at)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                RETURNING id::bigint, feed_id::bigint, guid, title, url, content, created_at, updated_at
                "#)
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

    async fn find_by_guid(&self, guid: &str) -> Result<Option<FeedItemEntity>, sqlx::Error> {
        let feed_item =
            sqlx::query_as::<_, FeedItemEntity>("SELECT id::bigint, feed_id::bigint, guid, url, title, content, created_at, updated_at FROM FEED_ITEMS WHERE guid = $1;")
                .bind(guid)
                .fetch_optional(&self.pool)
                .await?;

        Ok(feed_item)
    }

    async fn find_by_creation_date(
        &self,
        date: &NaiveDate,
    ) -> Result<Vec<FeedItemEntity>, sqlx::Error> {
        let feeds = sqlx::query_as::<_, FeedItemEntity>(
            r#"select id::bigint,feed_id::bigint,guid,url,title,content,created_at,updated_at from feed_items f
                        where date(f.created_at) = $1
                 "#)
            .bind(date)
            .fetch_all(&self.pool)
            .await?;
        Ok(feeds)
    }
}
