use crate::application::services::ai_application_service::AiApplicationService;
use crate::application::services::markdown_notification_service::MarkdownNotificationApplicationService;
use crate::application::services::rss_application_service::RssApplicationService;

#[derive(Debug)]
pub struct ApplicationServiceHandler {
    pub ai_application_service: AiApplicationService,
    pub markdown_notification_application_service: MarkdownNotificationApplicationService,
    pub rss_application_service: RssApplicationService,
}
