use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct CollectionPropertyModel {
    pub id: String,
    pub collection_id: String,
    pub name: String,
    pub data_type: String,
    pub display_order: i16,
    pub is_required: bool,
    pub created_at: DateTime<Utc>
}
