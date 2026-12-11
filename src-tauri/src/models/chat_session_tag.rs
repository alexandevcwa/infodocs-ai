use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ChatSessionTagModel {
    pub session_id: String,
    pub tag_id: String,
}
