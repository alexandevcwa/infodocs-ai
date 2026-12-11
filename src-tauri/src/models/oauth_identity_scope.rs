use chrono::{DateTime, Utc};

pub struct OauthIdentityScopeModel {
    pub identity_id: String,
    pub scope: String,
    pub grated_at: DateTime<Utc>
}
