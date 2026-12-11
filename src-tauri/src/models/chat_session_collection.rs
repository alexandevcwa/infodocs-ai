use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ChatSessionCollectionModel {
    pub session_id: String,
    pub collection_id: String,
}
