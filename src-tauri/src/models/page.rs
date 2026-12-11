use chrono::{DateTime, Utc};

pub struct PageModel{
    pub id: String,
    pub collection_id: String,
    pub slug: String,
    pub icon: String,
    pub status: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub deleted_at: DateTime<Utc>
}
