use crate::domain::database::model::NotificationEntity;
use sqlx::{AssertSqlSafe, PgPool};

#[derive(Clone, Debug)]
pub struct NotificationRepository {
    pool: PgPool,
}

impl NotificationRepository {
    const FIELDS: &str = "id::bigint, target, url, target_user, active, created_at, updated_at";

    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }

    pub async fn get_all(&self, active: bool) -> Result<Vec<NotificationEntity>, sqlx::Error> {
        let sql = format!(
            "SELECT {} FROM Notification WHERE active = $1",
            Self::FIELDS
        );
        let all = sqlx::query_as::<_, NotificationEntity>(AssertSqlSafe(sql))
            .bind(active)
            .fetch_all(&self.pool)
            .await?;

        Ok(all)
    }
}
