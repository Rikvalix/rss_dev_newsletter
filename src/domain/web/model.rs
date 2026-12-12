use core::fmt;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use strum_macros::EnumString;

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthDto {
    pub active: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewsletterShortDto {
    pub public_id: String,
    pub date: NaiveDate,
    pub title: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewsletterDto {
    pub public_id: String,
    pub date: NaiveDate,
    pub title: String,
    pub content: String,
    pub metadata: MetadataDto,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MetadataDto {
    pub model: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GenerateSummaryRequestDto {
    pub regenerate: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GenerateSummaryResponseDto {
    pub status: GenerateSummaryResponseStatus,
    pub message: String,
    pub public_id: Option<String>,
}

#[derive(Debug, Clone, Copy, EnumString, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum GenerateSummaryResponseStatus {
    GENERATED,
    CONFLICT,
    ERROR,
}

impl fmt::Display for GenerateSummaryResponseStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GenerateSummaryResponseStatus::GENERATED => write!(f, "GENERATED"),
            GenerateSummaryResponseStatus::CONFLICT => write!(f, "CONFLICT"),
            GenerateSummaryResponseStatus::ERROR => write!(f, "ERROR"),
        }
    }
}
