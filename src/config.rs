use config::{Config, ConfigError};
use serde::Deserialize;
use std::{env, path::PathBuf};

#[derive(Debug, Deserialize)]
pub struct GlobalProperties {
    pub server: ServerProperties,
    pub ai: AiProperties,
    pub notification: NotificationProperties,
    pub rss: RssProperties,
    pub database: DatabaseProperties,
}

// Web server
#[derive(Debug, Deserialize)]
pub struct ServerProperties {
    pub port: String,
}

// Rss

#[derive(Debug, Deserialize)]
pub struct RssProperties {
    pub enable: bool,
    pub cron_string: String,
}

// Database
#[derive(Debug, Deserialize)]
pub struct DatabaseProperties {
    pub host: String,
    pub port: String,
    pub user: String,
    pub password: String,
    pub database: String,
}

// Ai
#[derive(Debug, Deserialize)]
pub struct AiProperties {
    pub enable: bool,
    pub cron_string: String,
    pub mistral: MistralProperties,
    pub classification_prompt_filename: String,
    pub summary_prompt_filename: String,
    pub classification_json_output_schema_filename: String,
    pub summary_json_output_schema_filename: String,
    pub reasoning_effort: String,
    pub max_tokens: u32,
}

#[derive(Debug, Deserialize)]
pub struct MistralProperties {
    pub api_key: String,
    pub endpoint: String,
    pub max_retries: u32,
    pub timeout: u32,
    pub model: String,
    pub classification_agent_id: String,
    pub summary_agent_id: String,
}

// Notification

#[derive(Debug, Deserialize)]
pub struct NotificationProperties {
    pub enable: bool,
    pub cron_string: String,
    pub website_newsletter: String,
}

impl GlobalProperties {
    pub fn new() -> Result<Self, ConfigError> {
        let path: PathBuf = if let Ok(cargo_dir) = env::var("CARGO_MANIFEST_DIR") {
            let mut dev_path = PathBuf::from(cargo_dir);
            dev_path.push("config");
            dev_path
        } else {
            let mut exec_path = env::current_exe().map_err(|e| ConfigError::PathParse {
                cause: e.to_string().into(),
            })?;
            exec_path.pop();
            exec_path.push("config");
            exec_path
        };

        let run_mode = env::var("RUN_MODE").unwrap_or_else(|_| "dev".into());
        let config_builder = Config::builder()
            .add_source(config::File::with_name(&format!(
                "{}/default",
                path.display()
            )))
            .add_source(
                config::File::with_name(&format!("{}/{}", path.display(), run_mode))
                    .required(false),
            )
            .add_source(
                config::Environment::with_prefix("APP")
                    .separator("__")
                    .try_parsing(true),
            );
        config_builder.build()?.try_deserialize()
    }
}
