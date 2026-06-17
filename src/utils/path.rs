use std::path::Path;

/// Check if a path is safe (doesn't try to escape the base directory)
pub fn is_path_safe(base: &Path, target: &Path) -> bool {
    if let Ok(canonical_base) = base.canonicalize() {
        if let Ok(canonical_target) = target.canonicalize() {
            return canonical_target.starts_with(&canonical_base);
        }
    }
    false
}

/// Get file extension from path
pub fn get_extension(path: &Path) -> Option<String> {
    path.extension().map(|e| e.to_string_lossy().to_string())
}

/// Get file name from path
pub fn get_filename(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Format file size to human readable string
pub fn format_size(size: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if size >= TB {
        format!("{:.2} TB", size as f64 / TB as f64)
    } else if size >= GB {
        format!("{:.2} GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:.2} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.2} KB", size as f64 / KB as f64)
    } else {
        format!("{} B", size)
    }
}