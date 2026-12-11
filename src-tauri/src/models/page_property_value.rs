use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PagePropertyValueModel {
    pub page_id: String,
    pub property_id: String,
    pub value_text: String,
    pub value_number: f32,
    pub value_boolena: bool,
    pub value_date: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
