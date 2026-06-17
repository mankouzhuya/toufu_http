use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

use crate::models::auth::AuthConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Server port (80-65535)
    pub port: u16,
    /// Log level
    pub log_level: String,
    /// Shared directory path
    pub shared_dir: PathBuf,
    /// Authentication configuration
    pub auth: AuthConfig,
}

impl AppConfig {
    pub(crate) fn from_args(args: &crate::Args) -> Self {
        let shared_dir = args.shared_dir.clone().unwrap_or_else(|| {
            // 默认使用exe所在目录
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_else(|| PathBuf::from("."))
        });

        Self {
            port: args.port,
            log_level: args.log_level.clone(),
            shared_dir,
            auth: AuthConfig::default(),
        }
    }

    pub fn validate(&self) -> Result<()> {
        // Validate port
        if self.port < 80 {
            return Err(anyhow!("Port must be between 80 and 65535"));
        }

        // Validate log level
        let valid_levels = ["trace", "debug", "info", "warn", "error"];
        if !valid_levels.contains(&self.log_level.as_str()) {
            return Err(anyhow!(
                "Invalid log level: {}. Valid levels: {:?}",
                self.log_level,
                valid_levels
            ));
        }

        // Create shared directory if it doesn't exist
        if !self.shared_dir.exists() {
            fs::create_dir_all(&self.shared_dir)?;
            tracing::info!("Created shared directory: {:?}", self.shared_dir);
        }

        // Check if shared directory is readable and writable
        let metadata = fs::metadata(&self.shared_dir)?;
        if !metadata.is_dir() {
            return Err(anyhow!("Shared path is not a directory: {:?}", self.shared_dir));
        }

        // Try to create a test file to verify write permission
        let test_file = self.shared_dir.join(".write_test");
        fs::write(&test_file, "test")?;
        fs::remove_file(&test_file)?;

        // Validate auth config
        if !self.auth.allow_anonymous && self.auth.users.is_empty() {
            return Err(anyhow!("When anonymous access is disabled, at least one user must be configured"));
        }

        if self.auth.users.len() > 3 {
            return Err(anyhow!("Maximum 3 users allowed"));
        }

        // Validate each user
        for user in &self.auth.users {
            if user.username.trim().is_empty() {
                return Err(anyhow!("Username cannot be empty"));
            }
            if user.password.trim().is_empty() {
                return Err(anyhow!("Password cannot be empty"));
            }
        }

        Ok(())
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            port: 80,
            log_level: "info".to_string(),
            shared_dir: std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                .unwrap_or_else(|| PathBuf::from(".")),
            auth: AuthConfig::default(),
        }
    }
}