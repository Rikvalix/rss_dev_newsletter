use crate::ports::repository_i::{
    AiClassificationRepository, AiSummaryRepository, FeedItemRepository, FeedRepository,
    NotificationRepository, SummaryRepository,
};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct RepositoryRepoHandler {
    pub ai_classification_repository: Arc<dyn AiClassificationRepository>,
    pub ai_summary_repository: Arc<dyn AiSummaryRepository>,
    pub feed_item_repository: Arc<dyn FeedItemRepository>,
    pub feed_repository: Arc<dyn FeedRepository>,
    pub notification_repository: Arc<dyn NotificationRepository>,
    pub summary_repository: Arc<dyn SummaryRepository>,
}
