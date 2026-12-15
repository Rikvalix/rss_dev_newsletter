use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct AiError {
    pub message: String,
}

impl Display for AiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AiError: {}", self.message)
    }
}

impl std::error::Error for AiError {}

impl From<std::io::Error> for AiError {
    fn from(err: std::io::Error) -> Self {
        AiError {
            message: format!("{}", err),
        }
    }
}

impl From<serde_json::error::Error> for AiError {
    fn from(err: serde_json::error::Error) -> Self {
        AiError {
            message: format!("{}", err),
        }
    }
}

impl From<mime::FromStrError> for AiError {
    fn from(err: mime::FromStrError) -> Self {
        AiError {
            message: format!("{}", err),
        }
    }
}

impl From<reqwest::Error> for AiError {
    fn from(err: reqwest::Error) -> Self {
        AiError {
            message: format!("{}", err),
        }
    }
}

impl From<sqlx::Error> for AiError {
    fn from(err: sqlx::Error) -> Self {
        AiError {
            message: format!("{}", err),
        }
    }
}
