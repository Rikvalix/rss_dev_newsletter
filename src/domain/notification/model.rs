use crate::domain::database::model::NotificationTarget;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct Notification {
    pub id: i64,
    pub target: NotificationTarget,
    pub url: String,
    pub target_user: String,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
