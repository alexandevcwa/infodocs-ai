use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

/**
* Reserved for 2.0 version
*/
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RoleMode {
    pub id: i8,
    pub code: String,
    pub description: String,
}
