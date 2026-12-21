use log::{error, info};

use rss_dev_newsletter::application::config::application_configuration::ApplicationConfiguration;
use rss_dev_newsletter::application::config::application_service_handler::ApplicationServiceHandler;
use rss_dev_newsletter::application::config::repository_handler::RepositoryRepoHandler;
use rss_dev_newsletter::application::scheduler::init_scheduled_task;
use rss_dev_newsletter::application::services::ai_application_service::AiApplicationService;
use rss_dev_newsletter::application::services::markdown_notification_service::MarkdownNotificationApplicationService;
use rss_dev_newsletter::application::services::rss_application_service::RssApplicationService;
use rss_dev_newsletter::application::web_server::run_web_server;
use rss_dev_newsletter::config::GlobalProperties;
use rss_dev_newsletter::infrastructure::ai::mistral::MistralAdapter;
use rss_dev_newsletter::infrastructure::database::init_database::init_postgres_database;
use rss_dev_newsletter::infrastructure::database::repository::ai_classification_repository::PostgresAiClassificationRepository;
use rss_dev_newsletter::infrastructure::database::repository::ai_summary_repository::PostgresAiSummaryRepository;
use rss_dev_newsletter::infrastructure::database::repository::feed_item_repository::PostgresFeedItemRepository;
use rss_dev_newsletter::infrastructure::database::repository::feed_repository::PostgresFeedRepository;
use rss_dev_newsletter::infrastructure::database::repository::notification_repository::PostgresNotificationRepository;
use rss_dev_newsletter::infrastructure::database::repository::summary_repository::PostgresSummaryRepository;
use rss_dev_newsletter::infrastructure::rss::rss_client::RssAdapter;
use rss_dev_newsletter::ports::ai_i::AiI;
use sqlx::PgPool;
use std::sync::Arc;
use tracing_subscriber::fmt::time;

#[tokio::main]
async fn main() {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("Failed to install rustls crypto provider");

    tracing_subscriber::fmt()
        .with_timer(time::LocalTime::rfc_3339())
        .init();

    let settings = match GlobalProperties::new() {
        Ok(settings) => settings,
        Err(err) => {
            error!("Fail to init configuration {}", err);
            std::process::exit(1);
        }
    };
    info!("Configuration is setup");

    let database = init_postgres_database(&settings.database)
        .await
        .unwrap_or_else(|err| {
            error!("Fail to init Postgres database {}", err);
            std::process::exit(1);
        });

    info!("Database is initialized");

    let application_configuration = init_application_configuration(settings, &database);

    info!("Application configuration is initialized");

    init_scheduled_task(&application_configuration).await;

    info!("Scheduler is started");

    run_web_server(&application_configuration).await;
}

fn init_application_configuration(
    settings: GlobalProperties,
    database: &PgPool,
) -> ApplicationConfiguration {
    let ai_client = MistralAdapter::new(&settings.ai).unwrap_or_else(|err| {
        error!("Fail to init RSS processor: {err}");
        std::process::exit(1);
    });

    let repository_handler = RepositoryRepoHandler {
        ai_classification_repository: Arc::new(PostgresAiClassificationRepository::new(database)),
        ai_summary_repository: Arc::new(PostgresAiSummaryRepository::new(database)),
        feed_item_repository: Arc::new(PostgresFeedItemRepository::new(database)),
        feed_repository: Arc::new(PostgresFeedRepository::new(database)),
        notification_repository: Arc::new(PostgresNotificationRepository::new(database)),
        summary_repository: Arc::new(PostgresSummaryRepository::new(database)),
    };

    let applications_service_handler = ApplicationServiceHandler {
        ai_application_service: AiApplicationService::new(
            ai_client,
            repository_handler.ai_classification_repository.clone(),
            repository_handler.ai_summary_repository.clone(),
            repository_handler.feed_item_repository.clone(),
        ),
        markdown_notification_application_service: MarkdownNotificationApplicationService::new(
            repository_handler.ai_summary_repository.clone(),
            repository_handler.notification_repository.clone(),
            repository_handler.summary_repository.clone(),
            &settings.notification.website_newsletter,
            &settings.ai.mistral.model,
        ),
        rss_application_service: RssApplicationService::new(
            RssAdapter::new(),
            repository_handler.feed_item_repository.clone(),
            repository_handler.feed_repository.clone(),
        ),
    };
    ApplicationConfiguration::new(repository_handler, applications_service_handler, settings)
}
