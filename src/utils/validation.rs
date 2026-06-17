use regex::Regex;
use std::sync::OnceLock;

// Regex patterns for validation
static FILENAME_REGEX: OnceLock<Regex> = OnceLock::new();

fn get_filename_regex() -> &'static Regex {
    FILENAME_REGEX.get_or_init(|| {
        Regex::new(r#"^[^<>:"/\\|?*]+$"#).unwrap()
    })
}

/// Validate a filename
pub fn validate_filename(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("Filename cannot be empty".to_string());
    }

    if name.len() > 255 {
        return Err("Filename too long (max 255 characters)".to_string());
    }

    if !get_filename_regex().is_match(name) {
        return Err("Filename contains invalid characters".to_string());
    }

    // Check for reserved names on Windows
    let reserved = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6",
        "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6",
        "LPT7", "LPT8", "LPT9",
    ];

    let name_upper = name.to_uppercase();
    for r in reserved {
        if name_upper == r || name_upper.starts_with(&format!("{}.", r)) {
            return Err(format!("Filename '{}' is reserved", r));
        }
    }

    // Check for leading/trailing spaces or dots
    if name.starts_with(' ') || name.ends_with(' ') {
        return Err("Filename cannot start or end with space".to_string());
    }

    if name == "." || name == ".." {
        return Err("Invalid filename".to_string());
    }

    Ok(())
}

/// Validate a port number
pub fn validate_port(port: u16) -> Result<(), String> {
    if port < 80 {
        return Err("Port must be 80 or higher".to_string());
    }
    Ok(())
}

/// Validate a directory path
pub fn validate_directory(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("Directory path cannot be empty".to_string());
    }

    let p = std::path::Path::new(path);
    if !p.exists() {
        return Err(format!("Directory '{}' does not exist", path));
    }

    if !p.is_dir() {
        return Err(format!("'{}' is not a directory", path));
    }

    Ok(())
}

/// Check if filename contains potentially dangerous script injection patterns
pub fn check_filename_security(name: &str) -> Result<(), String> {
    // Check for script injection patterns in filename
    let dangerous_patterns = [
        "<script", "</script", "javascript:", "onerror=", "onload=",
        "onclick=", "onmouseover=", "<iframe", "</iframe",
        "eval(", "document.cookie", "window.location",
    ];
    
    let name_lower = name.to_lowercase();
    for pattern in dangerous_patterns {
        if name_lower.contains(pattern) {
            return Err(format!("Filename contains potentially dangerous pattern: {}", pattern));
        }
    }
    
    Ok(())
}

/// Check for potentially dangerous file extensions (executable files)
/// Note: We warn about these but don't block them as user requested no restrictions
pub fn warn_dangerous_extension(name: &str) -> Option<String> {
    let dangerous_extensions = [
        "exe", "bat", "cmd", "ps1", "vbs", "js", "jar", "msi",
        "sh", "bash", "zsh", "ksh", "csh",
        "dll", "so", "dylib",
        "scr", "pif", "com",
    ];
    
    if let Some(ext) = std::path::Path::new(name).extension() {
        let ext_lower = ext.to_string_lossy().to_lowercase();
        if dangerous_extensions.contains(&ext_lower.as_str()) {
            return Some(format!(
                "Warning: File '{}' has executable extension '{}' - be cautious when downloading/running",
                name, ext_lower
            ));
        }
    }
    
    None
}