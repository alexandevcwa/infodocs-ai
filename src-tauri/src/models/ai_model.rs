use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;


#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct AiModelModel{
    pub id: String,
    pub privider: String,
    pub mode_code: String,
    pub model_type: String,
    pub vector_dimensions: i16,
    pub max_context_tokens: i16,
    pub is_active: bool
}
