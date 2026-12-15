use crate::config::AiProperties;
use crate::domain::ai::errors::AiError;
use crate::domain::ai::model::{
    AiClassificationItemResponse, AiClassificationResponse, AiSummaryResponse, ShortFeedItem,
};

pub trait AiI: Sized {
    fn new(ai_settings: &AiProperties) -> Result<Self, AiError>;

    fn generate_classification(
        &self,
        items: &[ShortFeedItem],
    ) -> impl Future<Output = Result<AiClassificationResponse, AiError>>;

    fn generate_summary(
        &self,
        items: &[AiClassificationItemResponse],
    ) -> impl Future<Output = Result<AiSummaryResponse, AiError>>;
}
