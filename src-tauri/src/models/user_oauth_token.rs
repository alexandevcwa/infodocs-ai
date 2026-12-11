use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

/**
* Reserved for 2.0 version
*/
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct UserOauthTokenModel {
    pub identity_id: String,
    pub access_token_encrypted: String,
    pub refresh_token_encrypted: Option<String>,
    pub token_type: String,
    pub expires_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
