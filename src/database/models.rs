use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfMetadata {
    pub id: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub url: String,
    pub file_path: String,
    pub file_size: i64,
    pub hash: String,
    pub downloaded_at: DateTime<Utc>,
    pub extracted: bool,
    pub category: Option<String>,
    pub tags: Option<String>, // カンマ区切りのタグ
    pub page_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SortBy {
    Title,
    Author,
    Size,
    Date,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SortOrder {
    Asc,
    Desc,
}
