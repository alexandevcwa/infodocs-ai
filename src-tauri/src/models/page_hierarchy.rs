use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PageHierarchyModel {
    pub ancestor_page_id: String,
    pub descendant_page_id: String,
    pub depth: i16,
}
