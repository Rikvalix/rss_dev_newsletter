use crate::domain::ai::model::{AiClassification, AiSummary, AiSummaryWithItems};
use crate::domain::database::model::NotificationTarget;
use crate::domain::notification::model::Notification;
use crate::domain::rss::model::{Feed, FeedItem, Type};
use crate::domain::rss::value_objects::{FeedId, FeedItemId};
use crate::domain::summary::model::Summary;
use crate::infrastructure::database::entities::{
    AiClassificationEntity, AiSummaryEntity, AiSummaryWithFeedItems, FeedEntity, FeedItemEntity,
    NotificationEntity, SummaryEntity,
};
use std::str::FromStr;

pub fn feed_to_domain(e: FeedEntity) -> Feed {
    Feed {
        id: Some(FeedId::new(e.id)),
        title: e.title,
        url: e.url,
        feed_type: Type::from_str(&e.feed_type).unwrap_or(Type::Unknown),
        is_active: e.is_active,
        created_at: Some(e.created_at),
        updated_at: Some(e.updated_at),
    }
}

pub fn feed_item_to_domain(e: FeedItemEntity) -> FeedItem {
    FeedItem {
        id: Some(FeedItemId::new(e.id)),
        feed_id: Some(FeedId::new(e.feed_id)),
        guid: e.guid,
        url: e.url.unwrap_or_default(),
        title: e.title,
        description: String::new(),
        content: e.content.unwrap_or_default(),
        created_at: None,
        updated_at: Some(e.updated_at),
    }
}

pub fn ai_classification_to_domain(e: AiClassificationEntity) -> AiClassification {
    AiClassification {
        id: e.id,
        content: e.content.0,
        target_day: e.target_day,
        created_at: e.created_at,
        updated_at: e.updated_at,
    }
}

pub fn ai_summary_to_domain(e: AiSummaryEntity) -> AiSummary {
    AiSummary {
        id: e.id,
        ai_classification_id: e.ai_classification_id,
        content: e.content.0,
        target_day: e.target_day,
        created_at: e.created_at,
        updated_at: e.updated_at,
    }
}

pub fn ai_summary_with_items_to_domain(e: AiSummaryWithFeedItems) -> AiSummaryWithItems {
    AiSummaryWithItems {
        summary: ai_summary_to_domain(e.ai_summary),
        feed_items: e.feed_items.into_iter().map(feed_item_to_domain).collect(),
    }
}

pub fn notification_to_domain(e: NotificationEntity) -> Notification {
    Notification {
        id: e.id,
        target: NotificationTarget::from_str(&e.target).unwrap_or(NotificationTarget::Unknown),
        url: e.url,
        target_user: e.target_user,
        active: e.active,
        created_at: e.created_at,
        updated_at: e.updated_at,
    }
}

pub fn summary_to_domain(e: SummaryEntity) -> Summary {
    Summary {
        id: e.id,
        public_id: e.public_id,
        ai_summary_id: e.ai_summary_id,
        title: e.title,
        content: e.content,
        metadata: e.metadata.0,
        target_day: e.target_day,
        created_at: e.created_at,
        updated_at: e.updated_at,
    }
}
