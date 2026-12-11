use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PageCurrenteVersionModel {
    pub page_id: String,
    pub page_version_id: String,
    pub updated_at: DateTime<Utc>
}
