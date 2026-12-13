use crate::domain::rss::model::Feed;
use crate::infrastructure::rss::feed_item_mapper::map_channel_item;
use crate::infrastructure::rss::rss_client::RssAdapter;
use crate::ports::repository_i::{FeedItemRepository, FeedRepository};
use log::warn;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct RssProcessor {
    client: RssAdapter,
    feed_item_repository: Arc<dyn FeedItemRepository>,
    feed_repository: Arc<dyn FeedRepository>,
}

impl RssProcessor {
    pub fn new(
        rss_adapter: &RssAdapter,
        feed_item_repository: Arc<dyn FeedItemRepository>,
        feed_repository: Arc<dyn FeedRepository>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(RssProcessor {
            client: rss_adapter.clone(),
            feed_item_repository,
            feed_repository,
        })
    }
    pub async fn process(&self) -> Result<(), Box<dyn std::error::Error>> {
        let feeds = self.feed_repository.find_all(true).await?;

        for feed in feeds {
            self.process_channel(&feed).await?;
        }
        Ok(())
    }

    /// Fetch channel content and save it
    async fn process_channel(&self, feed: &Feed) -> Result<(), Box<dyn std::error::Error>> {
        let channel = match self.client.fetch(&feed.url).await {
            Ok(result) => result,
            Err(err) => {
                warn!("Could not retrieve for {}", feed.title);
                return Err(err);
            }
        };
        let Some(feed_id) = feed.id else {
            return Err("feed has no id".into());
        };
        for item in &channel.items {
            let feed_item = map_channel_item(item);
            self.feed_item_repository.save(&feed_item, &feed_id).await?;
        }
        Ok(())
    }
}
