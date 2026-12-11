use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PageTagModel {
    pub page_id: String,
    pub tag_id: String,
    pub created_at: DateTime<Utc>,
}
