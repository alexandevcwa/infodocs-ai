use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PropertySelectOptionModel {
    pub id: String,
    pub property_id: String,
    pub label: String,
    pub color_hex: String,
    pub display_order: i16,
}
