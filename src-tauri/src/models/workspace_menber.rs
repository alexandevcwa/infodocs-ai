use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct WorkspaceMemberModel {
    pub id: String,
    pub workspace_id: String,
    pub user_id: String,
    pub role_id: i8,
    pub joined_at: DateTime<Utc>
}
