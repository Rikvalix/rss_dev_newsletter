use crate::application::repository_handler::RepositoryRepoHandler;
use crate::config::GlobalProperties;

pub struct ApplicationConfiguration {
    pub repositories: RepositoryRepoHandler,
    pub config: GlobalProperties,
}

impl ApplicationConfiguration {
    pub fn new(
        repository_repo_handler: RepositoryRepoHandler,
        config: GlobalProperties,
    ) -> ApplicationConfiguration {
        ApplicationConfiguration {
            repositories: repository_repo_handler,
            config,
        }
    }
}
