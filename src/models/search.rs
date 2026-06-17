use serde::{Deserialize, Serialize};
use crate::models::FileItem;

#[derive(Debug, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    pub path: Option<String>,
    #[serde(default)]
    pub search_type: SearchType,
    #[serde(default)]
    pub recursive: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SearchType {
    #[default]
    All,
    File,
    Folder,
}

#[derive(Debug, Serialize)]
pub struct SearchResult {
    pub items: Vec<FileItem>,
    pub query: String,
    pub total: usize,
}