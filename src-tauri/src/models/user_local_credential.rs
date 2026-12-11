use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

/**
* Reserved for 2.0 version
*/
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct UserLocalCredentialModel {
    pub user_id: String,
    pub password_hash: String,
    pub password_updated_at: DateTime<Utc>,
}
