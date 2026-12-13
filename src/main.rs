use log::{error, info};
use rss_dev_newsletter::application::application_configuration::ApplicationConfiguration;
use rss_dev_newsletter::application::repository_handler::RepositoryRepoHandler;
use rss_dev_newsletter::application::scheduler::init_scheduled_task;
use rss_dev_newsletter::application::web_server::run_web_server;
use rss_dev_newsletter::config::GlobalProperties;
use rss_dev_newsletter::infrastructure::database::init_database::init_postgres_database;
use rss_dev_newsletter::infrastructure::database::repository::ai_classification_repository::PostgresAiClassificationRepository;
use rss_dev_newsletter::infrastructure::database::repository::ai_summary_repository::PostgresAiSummaryRepository;
use rss_dev_newsletter::infrastructure::database::repository::feed_item_repository::PostgresFeedItemRepository;
use rss_dev_newsletter::infrastructure::database::repository::feed_repository::PostgresFeedRepository;
use rss_dev_newsletter::infrastructure::database::repository::notification_repository::PostgresNotificationRepository;
use rss_dev_newsletter::infrastructure::database::repository::summary_repository::PostgresSummaryRepository;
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
    let repository_handler = RepositoryRepoHandler {
        ai_classification_repository: Arc::new(PostgresAiClassificationRepository::new(database)),
        ai_summary_repository: Arc::new(PostgresAiSummaryRepository::new(database)),
        feed_item_repository: Arc::new(PostgresFeedItemRepository::new(database)),
        feed_repository: Arc::new(PostgresFeedRepository::new(database)),
        notification_repository: Arc::new(PostgresNotificationRepository::new(database)),
        summary_repository: Arc::new(PostgresSummaryRepository::new(database)),
    };

    ApplicationConfiguration::new(repository_handler, settings)
}
