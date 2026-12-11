use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PagePropertyOptionModel {
    pub page_id: String,
    pub option_id: String,
    pub created_at: DateTime<Utc>,
}
