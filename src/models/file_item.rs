use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileItem {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: DateTime<Utc>,
    pub created: Option<DateTime<Utc>>,
    pub extension: Option<String>,
    pub mime_type: Option<String>,
}

impl FileItem {
    pub fn from_path(base_path: &Path, full_path: &Path) -> std::io::Result<Self> {
        let metadata = std::fs::metadata(full_path)?;
        let name = full_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        let relative_path = full_path
            .strip_prefix(base_path)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        let is_dir = metadata.is_dir();
        let size = if is_dir { 0 } else { metadata.len() };

        let modified: DateTime<Utc> = metadata.modified()?.into();
        let created = metadata.created().ok().map(|c| c.into());

        let extension = if is_dir {
            None
        } else {
            full_path
                .extension()
                .map(|e| e.to_string_lossy().to_string())
        };

        let mime_type = extension
            .as_ref()
            .map(|ext| mime_guess2::from_ext(ext).first_or_octet_stream().to_string());

        Ok(Self {
            name,
            path: relative_path,
            is_dir,
            size,
            modified,
            created,
            extension,
            mime_type,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileListResponse {
    pub items: Vec<FileItem>,
    pub current_path: String,
    pub parent_path: Option<String>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateFolderRequest {
    pub name: String,
    pub path: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RenameRequest {
    pub old_name: String,
    pub new_name: String,
    pub path: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteRequest {
    pub items: Vec<DeleteItem>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteItem {
    pub name: String,
    pub path: Option<String>,
    pub is_dir: bool,
}

#[derive(Debug, Deserialize)]
pub struct BatchDownloadRequest {
    pub items: Vec<BatchDownloadItem>,
}

#[derive(Debug, Deserialize)]
pub struct BatchDownloadItem {
    pub name: String,
    pub path: Option<String>,
    pub is_dir: bool,
}