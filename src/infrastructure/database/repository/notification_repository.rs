use crate::domain::notification::model::Notification;
use crate::infrastructure::database::entities::NotificationEntity;
use crate::infrastructure::database::mappers::notification_to_domain;
use crate::ports::repository_i::NotificationRepository;
use async_trait::async_trait;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Clone, Debug)]
pub struct PostgresNotificationRepository {
    pool: PgPool,
}

impl PostgresNotificationRepository {
    const FIELDS: &str = "id::bigint, target, url, target_user, active, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl NotificationRepository for PostgresNotificationRepository {
    async fn get_all(&self, active: bool) -> Result<Vec<Notification>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM Notification WHERE active = $1",
            Self::FIELDS
        );
        let rows = sqlx::query_as::<_, NotificationEntity>(AssertSqlSafe(sql))
            .bind(active)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(notification_to_domain).collect())
    }
}
