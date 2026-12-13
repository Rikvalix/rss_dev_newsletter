use crate::application::config::application_configuration::ApplicationConfiguration;
use crate::infrastructure::web::handler::WebHandler;
use axum::Router;
use axum::routing::{get, post};

pub fn get_router(application_configuration: &ApplicationConfiguration) -> Router {
    let handler = WebHandler::new(application_configuration);
    Router::new()
        .route("/health", get(WebHandler::health_status))
        .route(
            "/api/v1/newsletter/generate",
            post(WebHandler::generate_newsletter_summary),
        )
        .route(
            "/api/v1/newsletter/latest",
            get(WebHandler::get_latest_newsletter),
        )
        .route("/api/v1/newsletter/all", get(WebHandler::all_shorts))
        .route(
            "/api/v1/newsletter/{public_id}",
            get(WebHandler::get_by_public_id),
        )
        .with_state(handler)
}
