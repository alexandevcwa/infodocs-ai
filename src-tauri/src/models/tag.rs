use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct TagModel {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub color_hex: String,
    pub created_at: DateTime<Utc>,
}
