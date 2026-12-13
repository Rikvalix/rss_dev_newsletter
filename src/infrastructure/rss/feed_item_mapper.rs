use crate::domain::rss::model::FeedItem;
use rss::Item;

pub fn map_channel_item(item: &Item) -> FeedItem {
    FeedItem::new(
        item.title.clone().unwrap_or_default(),
        item.link.clone(),
        item.guid.as_ref().map(|g| g.value().to_string()),
        item.description.clone(),
        item.content.clone(),
    )
    .unwrap_or_default()
}
