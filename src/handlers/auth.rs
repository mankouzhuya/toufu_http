use axum::{
    debug_handler,
    extract::State,
    http::HeaderMap,
    Json,
    response::IntoResponse,
};
use serde_json::json;

use crate::models::auth::{AuthConfig, LoginRequest, LoginResponse, User};
use crate::services::AuthService;

/// Login handler
#[debug_handler]
pub async fn login(
    State(auth_service): State<AuthService>,
    headers: HeaderMap,
    Json(request): Json<LoginRequest>,
) -> Json<LoginResponse> {
    // Get client identifier (IP address or session ID)
    let client_id = headers
        .get("x-client-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("default");

    Json(auth_service.login(client_id, request).await)
}

/// Logout handler
#[debug_handler]
pub async fn logout(
    State(auth_service): State<AuthService>,
    headers: HeaderMap,
) -> Json<serde_json::Value> {
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    auth_service.logout(token).await;
    
    Json(json!({ "success": true, "message": "Logged out" }))
}

/// Get auth config handler
#[debug_handler]
pub async fn get_auth_config(
    State(auth_service): State<AuthService>,
) -> Json<AuthConfig> {
    let config = auth_service.get_config().await;
    
    // Don't return passwords in the response
    let safe_config = AuthConfig {
        allow_anonymous: config.allow_anonymous,
        users: config.users.iter().map(|u| User {
            username: u.username.clone(),
            password: "".to_string(), // Don't expose passwords
        }).collect(),
    };
    
    Json(safe_config)
}

/// Check auth status handler
#[debug_handler]
pub async fn check_auth(
    State(auth_service): State<AuthService>,
    headers: HeaderMap,
) -> Json<serde_json::Value> {
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let is_valid = auth_service.verify_token(token).await;
    let allow_anonymous = auth_service.allow_anonymous().await;
    
    Json(json!({
        "authenticated": is_valid,
        "allow_anonymous": allow_anonymous
    }))
}

/// Get captcha handler - returns captcha image
#[debug_handler]
pub async fn get_captcha(
    auth_service: State<AuthService>,
) -> impl IntoResponse {
    let response = auth_service.generate_captcha().await;
    Json(response)
}