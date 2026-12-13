use crate::application::config::application_service_handler::ApplicationServiceHandler;
use crate::application::config::repository_handler::RepositoryRepoHandler;
use crate::config::GlobalProperties;

pub struct ApplicationConfiguration {
    pub repositories: RepositoryRepoHandler,
    pub application_services: ApplicationServiceHandler,
    pub config: GlobalProperties,
}

impl ApplicationConfiguration {
    pub fn new(
        repository_repo_handler: RepositoryRepoHandler,
        application_service_handler: ApplicationServiceHandler,
        config: GlobalProperties,
    ) -> ApplicationConfiguration {
        ApplicationConfiguration {
            repositories: repository_repo_handler,
            application_services: application_service_handler,
            config,
        }
    }
}
