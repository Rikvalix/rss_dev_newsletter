use crate::application::config::application_configuration::ApplicationConfiguration;
use crate::application::services::ai_application_service::AiApplicationService;
use crate::application::services::markdown_notification_service::MarkdownNotificationApplicationService;
use crate::domain::summary::model::Summary;
use crate::domain::web::model::{
    GenerateSummaryRequestDto, GenerateSummaryResponseDto, GenerateSummaryResponseStatus,
    HealthDto, MetadataDto, NewsletterDto, NewsletterShortDto,
};
use crate::ports::repository_i::SummaryRepository;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct WebHandler {
    pub summary_repository: Arc<dyn SummaryRepository>,
    pub ai_service: AiApplicationService,
    pub markdown_service: MarkdownNotificationApplicationService,
}

impl WebHandler {
    pub fn new(application_configuration: &ApplicationConfiguration) -> WebHandler {
        WebHandler {
            summary_repository: Arc::clone(
                &application_configuration.repositories.summary_repository,
            ),
            ai_service: application_configuration
                .application_services
                .ai_application_service
                .clone(),
            markdown_service: application_configuration
                .application_services
                .markdown_notification_application_service
                .clone(),
        }
    }
    pub async fn health_status() -> (StatusCode, Json<HealthDto>) {
        let dto = HealthDto { active: true };

        (StatusCode::OK, Json(dto))
    }

    // Newsletter
    pub async fn generate_newsletter_summary(
        State(state): State<Self>,
        Query(query): Query<GenerateSummaryRequestDto>,
    ) -> (StatusCode, Json<Option<GenerateSummaryResponseDto>>) {
        let date = query.date;

        state
            .ai_service
            .process_day(date)
            .await
            .map_err(|err| {
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(Some(GenerateSummaryResponseDto {
                        status: GenerateSummaryResponseStatus::Ai,
                        message: err.to_string(),
                    })),
                )
            })
            .unwrap();

        state
            .markdown_service
            .process_day(date, false)
            .await
            .map_err(|err| {
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(Some(GenerateSummaryResponseDto {
                        status: GenerateSummaryResponseStatus::Markdown,
                        message: err.to_string(),
                    })),
                )
            })
            .unwrap();
        (
            StatusCode::OK,
            Json(Some(GenerateSummaryResponseDto {
                status: GenerateSummaryResponseStatus::Generated,
                message: format!("The summary for {} was generated", date).to_string(),
            })),
        )
    }

    pub async fn get_by_public_id(
        Path(public_id): Path<String>,
        State(state): State<Self>,
    ) -> (StatusCode, Json<Option<NewsletterDto>>) {
        let entity_opt = state
            .summary_repository
            .find_by_public_id(public_id)
            .await
            .unwrap();

        match entity_opt {
            None => (StatusCode::NO_CONTENT, Json(None)),
            Some(entity) => (StatusCode::OK, Json(Some(summary_to_dto(&entity)))),
        }
    }

    pub async fn get_latest_newsletter(
        State(state): State<Self>,
    ) -> (StatusCode, Json<Option<NewsletterDto>>) {
        let latest_summary_opt: Option<Summary> =
            state.summary_repository.find_latest().await.unwrap();

        match latest_summary_opt {
            None => (StatusCode::NO_CONTENT, Json(None)),
            Some(entity) => (StatusCode::OK, Json(Some(summary_to_dto(&entity)))),
        }
    }

    pub async fn all_shorts(
        State(state): State<Self>,
    ) -> (StatusCode, Json<Vec<NewsletterShortDto>>) {
        let summaries: Vec<Summary> = state.summary_repository.find_all().await.unwrap();

        let dtos: Vec<NewsletterShortDto> = summaries
            .iter()
            .map(|it| NewsletterShortDto {
                public_id: it.public_id.to_string(),
                date: it.created_at.date_naive(),
                title: it.title.clone(),
            })
            .collect();

        (StatusCode::OK, Json(dtos))
    }
}

fn summary_to_dto(entity: &Summary) -> NewsletterDto {
    NewsletterDto {
        public_id: entity.public_id.to_string(),
        date: entity.created_at.date_naive(),
        title: entity.title.to_string(),
        content: entity.content.to_string(),
        metadata: MetadataDto {
            model: entity.metadata.model.clone(),
        },
    }
}
