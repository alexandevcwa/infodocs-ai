use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

/**
* Reserved for 2.0 version
*/
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct AuthProviderModel {
    pub id: i8,
    pub code: String,
    pub display_name: String,
    pub issuer_url: String,
    pub is_active: bool
}
