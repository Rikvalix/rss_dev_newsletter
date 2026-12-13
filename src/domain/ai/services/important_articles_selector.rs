use crate::domain::ai::model::AiClassificationItemResponse;
use crate::domain::rss::model::FeedItem;

pub struct ImportantArticlesSelector;

impl ImportantArticlesSelector {
    pub fn select_valid_ids(
        classified: &[AiClassificationItemResponse],
        available_items: &[FeedItem],
    ) -> Vec<i64> {
        classified
            .iter()
            .filter(|c| {
                available_items
                    .iter()
                    .any(|f| f.id.map(|i| i.0) == Some(c.id))
            })
            .map(|c| c.id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ai::services::important_articles_selector::ImportantArticlesSelector;
    use crate::domain::rss::value_objects::FeedItemId;

    fn classified(id: i64) -> AiClassificationItemResponse {
        AiClassificationItemResponse {
            id,
            reason: format!("reason-{id}"),
        }
    }

    fn item(id: i64) -> FeedItem {
        FeedItem {
            id: Some(FeedItemId::new(id)),
            ..Default::default()
        }
    }

    #[test]
    fn keeps_all_ids_when_all_exist() {
        // given
        let classified = vec![classified(1), classified(2), classified(3)];
        let items = vec![item(1), item(2), item(3)];

        // when
        let result = ImportantArticlesSelector::select_valid_ids(&classified, &items);

        // then
        assert_eq!(result, vec![1, 2, 3]);
    }

    #[test]
    fn drops_ids_not_in_available_items() {
        // given
        let classified = vec![classified(1), classified(99), classified(3)];
        let items = vec![item(1), item(3)];

        // when
        let result = ImportantArticlesSelector::select_valid_ids(&classified, &items);

        // then
        assert_eq!(result, vec![1, 3]);
    }

    #[test]
    fn returns_empty_when_no_classified_items() {
        // given
        let classified: Vec<AiClassificationItemResponse> = vec![];
        let items = vec![item(1)];

        // when
        let result = ImportantArticlesSelector::select_valid_ids(&classified, &items);

        // then
        assert!(result.is_empty());
    }

    #[test]
    fn returns_empty_when_no_available_items() {
        // given
        let classified = vec![classified(1), classified(2)];
        let items: Vec<FeedItem> = vec![];

        // when
        let result = ImportantArticlesSelector::select_valid_ids(&classified, &items);

        // then
        assert!(result.is_empty());
    }

    #[test]
    fn ignores_items_without_id() {
        // given
        let classified = vec![classified(1)];
        let mut no_id_item = item(1);
        no_id_item.id = None;
        let items = vec![no_id_item];

        // when
        let result = ImportantArticlesSelector::select_valid_ids(&classified, &items);

        // then
        assert!(result.is_empty());
    }

    #[test]
    fn preserves_classification_order() {
        // given
        let classified = vec![classified(3), classified(1), classified(2)];
        let items = vec![item(1), item(2), item(3)];

        // when
        let result = ImportantArticlesSelector::select_valid_ids(&classified, &items);

        // then
        assert_eq!(result, vec![3, 1, 2]);
    }
}
