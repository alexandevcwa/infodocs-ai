use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct UserOauthIdentityModel {
    pub id: String,
    pub user_id: String,
    pub provider_id: i8,
    pub provider_subject: String,
    pub provider_email: String,
    pub provider_email_verified: bool,
    pub linked_at: DateTime<Utc>,
    pub last_login: DateTime<Utc>,
}
