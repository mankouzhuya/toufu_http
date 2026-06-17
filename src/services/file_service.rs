use std::path::PathBuf;

use crate::error::{AppError, AppResult};
use crate::models::FileItem;

#[derive(Debug, Clone)]
pub struct FileService {
    pub base_path: PathBuf,
}

impl FileService {
    pub fn new(base_path: PathBuf) -> Self {
        // Canonicalize the base path to ensure proper path comparison
        let canonical_base = base_path
            .canonicalize()
            .unwrap_or(base_path);
        Self { base_path: canonical_base }
    }

    /// Get the full path for a relative path and filename
    pub fn get_full_path(&self, relative_path: &str, filename: &str) -> AppResult<PathBuf> {
        let path = if relative_path.is_empty() {
            self.base_path.join(filename)
        } else {
            self.base_path.join(relative_path).join(filename)
        };

        // Security check: ensure the path is within the base directory
        // If path exists, use canonicalize; otherwise, check the constructed path
        if path.exists() {
            let canonical_path = path
                .canonicalize()
                .map_err(|_| AppError::InvalidPath("Invalid path".to_string()))?;

            if !canonical_path.starts_with(&self.base_path) {
                return Err(AppError::PermissionDenied("Access denied".to_string()));
            }

            Ok(canonical_path)
        } else {
            // For non-existing paths, check if the constructed path is within base_path
            // by checking the components
            let normalized = path
                .components()
                .fold(PathBuf::new(), |mut acc, comp| {
                    match comp {
                        std::path::Component::ParentDir => {
                            if acc.pop() {
                                acc
                            } else {
                                acc
                            }
                        }
                        std::path::Component::CurDir => acc,
                        comp => {
                            acc.push(comp);
                            acc
                        }
                    }
                });

            if !normalized.starts_with(&self.base_path) {
                return Err(AppError::PermissionDenied("Access denied".to_string()));
            }

            Ok(path)
        }
    }

    /// Validate a filename
    pub fn validate_filename(&self, name: &str) -> AppResult<()> {
        if name.is_empty() {
            return Err(AppError::InvalidFileName("Filename cannot be empty".to_string()));
        }

        // Check for invalid characters
        let invalid_chars = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
        for c in invalid_chars {
            if name.contains(c) {
                return Err(AppError::InvalidFileName(format!(
                    "Filename contains invalid character: '{}'",
                    c
                )));
            }
        }

        // Check for reserved names on Windows
        #[cfg(windows)]
        {
            let reserved = [
                "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6",
                "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6",
                "LPT7", "LPT8", "LPT9",
            ];
            let name_upper = name.to_uppercase();
            for r in reserved {
                if name_upper == r || name_upper.starts_with(&format!("{}.", r)) {
                    return Err(AppError::InvalidFileName(format!(
                        "Filename is reserved: '{}'",
                        r
                    )));
                }
            }
        }

        // Check for leading/trailing spaces or dots
        if name.starts_with(' ') || name.ends_with(' ') || name.starts_with('.') || name.ends_with('.')
        {
            return Err(AppError::InvalidFileName(
                "Filename cannot start or end with space or dot".to_string(),
            ));
        }

        Ok(())
    }

    /// List files and folders in a directory
    pub fn list_directory(&self, relative_path: &str) -> AppResult<Vec<FileItem>> {
        let full_path = if relative_path.is_empty() {
            self.base_path.clone()
        } else {
            let path = self.base_path.join(relative_path);
            let canonical = path
                .canonicalize()
                .map_err(|_| AppError::FileNotFound(relative_path.to_string()))?;
            
            if !canonical.starts_with(&self.base_path) {
                return Err(AppError::PermissionDenied("Access denied".to_string()));
            }
            canonical
        };

        if !full_path.exists() {
            return Err(AppError::FileNotFound(relative_path.to_string()));
        }

        if !full_path.is_dir() {
            return Err(AppError::InvalidPath("Not a directory".to_string()));
        }

        let mut items = Vec::new();

        for entry in std::fs::read_dir(&full_path)? {
            let entry = entry?;
            let path = entry.path();

            if let Ok(file_item) = FileItem::from_path(&self.base_path, &path) {
                items.push(file_item);
            }
        }

        // Sort: folders first, then files, both alphabetically
        items.sort_by(|a, b| {
            if a.is_dir == b.is_dir {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            } else if a.is_dir {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        });

        Ok(items)
    }
}