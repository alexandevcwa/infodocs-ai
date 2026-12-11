use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;


#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PageVersionModel {
    pub id: String,
    pub page_id: String,
    pub version_number: u16,
    pub title: String,
    pub content_markdown: String,
    pub content_hash: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>
}
