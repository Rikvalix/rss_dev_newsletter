use crate::domain::ai::model::{AiClassification, AiSummaryWithItems};
use crate::domain::rss::model::FeedItem;

pub struct DailyGuard;

impl DailyGuard {
    pub fn needs_classification(classification: &Option<AiClassification>) -> bool {
        classification.is_none()
    }

    pub fn needs_summary(summary: &Option<AiSummaryWithItems>) -> bool {
        summary.is_none()
    }

    pub fn has_items_today(items: &[FeedItem]) -> bool {
        !items.is_empty()
    }

    pub fn requires_classification(classification: &Option<AiClassification>) -> bool {
        classification.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_classification_when_none() {
        // given / when / then
        assert!(DailyGuard::needs_classification(&None));
    }

    #[test]
    fn skips_classification_when_already_done() {
        // given
        let classification = Some(AiClassification {
            id: 1,
            content: crate::domain::ai::model::AiClassificationResponse {
                important_articles: vec![],
            },
            target_day: Default::default(),
            created_at: Default::default(),
            updated_at: Default::default(),
        });

        // when / then
        assert!(!DailyGuard::needs_classification(&classification));
    }

    #[test]
    fn needs_summary_when_none() {
        // given / when / then
        assert!(DailyGuard::needs_summary(&None));
    }

    #[test]
    fn skips_summary_when_already_done() {
        // given
        let summary = Some(AiSummaryWithItems {
            summary: crate::domain::ai::model::AiSummary {
                id: 1,
                ai_classification_id: 1,
                content: crate::domain::ai::model::AiSummaryResponse {
                    global_title: String::new(),
                    introduction: String::new(),
                    sections: vec![],
                },
                target_day: Default::default(),
                created_at: Default::default(),
                updated_at: Default::default(),
            },
            feed_items: vec![],
        });

        // when / then
        assert!(!DailyGuard::needs_summary(&summary));
    }

    #[test]
    fn has_items_today_when_not_empty() {
        // given
        let items = vec![FeedItem::default()];

        // when / then
        assert!(DailyGuard::has_items_today(&items));
    }

    #[test]
    fn no_items_today_when_empty() {
        // given / when / then
        assert!(!DailyGuard::has_items_today(&[]));
    }

    #[test]
    fn requires_classification_when_some() {
        // given
        let classification = Some(AiClassification {
            id: 1,
            content: crate::domain::ai::model::AiClassificationResponse {
                important_articles: vec![],
            },
            target_day: Default::default(),
            created_at: Default::default(),
            updated_at: Default::default(),
        });

        // when / then
        assert!(DailyGuard::requires_classification(&classification));
    }

    #[test]
    fn blocks_summary_without_classification() {
        // given / when / then
        assert!(!DailyGuard::requires_classification(&None));
    }
}
