use serde::{Deserialize, Serialize};
use std::fmt;
use std::fmt::Formatter;
use strum_macros::EnumString;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryMetadata {
    pub model: Option<String>,
}

#[derive(Debug, Clone, Copy, EnumString, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum NotificationTarget {
    Discord,
    #[serde(other)]
    Unknown,
}
impl fmt::Display for NotificationTarget {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            NotificationTarget::Discord => write!(f, "DISCORD"),
            NotificationTarget::Unknown => write!(f, "UNKNOWN"),
        }
    }
}
