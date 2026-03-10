use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Post {
    pub id: i32,
    pub slug: String,
    pub post_type: String,
    pub sort_order: i32,
    pub meta_data: Option<serde_json::Value>,
    pub page_key: Option<String>,
    pub section_key: Option<String>,
    pub status: String,
    pub author_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PostTranslation {
    pub id: i32,
    pub post_id: i32,
    pub language_code: String,
    pub title: String,
    pub content: String,
}
