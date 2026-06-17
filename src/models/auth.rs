use serde::{Deserialize, Serialize};

/// User credentials
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    pub password: String,
}

/// Login request
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub captcha_id: Option<String>,
    pub captcha: Option<String>,
}

/// Login response
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub success: bool,
    pub token: Option<String>,
    pub message: String,
    pub require_captcha: bool,
    pub username: Option<String>,  // 新增：返回登录的用户名
}

/// Captcha response
#[derive(Debug, Clone, Serialize)]
pub struct CaptchaResponse {
    pub captcha_id: String,
    pub captcha_image: String, // Base64 encoded image
}

/// Auth configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub allow_anonymous: bool,
    pub users: Vec<User>,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            allow_anonymous: true,
            users: Vec::new(),
        }
    }
}

impl AuthConfig {
    pub fn validate(&self) -> bool {
        if self.allow_anonymous {
            return true;
        }
        // If not allowing anonymous, must have at least one user
        !self.users.is_empty() && self.users.len() <= 3
    }
}