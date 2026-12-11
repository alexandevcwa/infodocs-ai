use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ChatMessageModel {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub content: String,
    pub ai_model_id: String,
    pub promt_tokens: u32,
    pub completion_tokens: u32,
    pub created_at: DateTime<Utc>,
}
