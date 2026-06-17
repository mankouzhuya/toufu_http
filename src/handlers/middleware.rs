use axum::{
    body::Body,
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};

use crate::services::auth_service::AuthService;

/// Authentication middleware for API routes
pub async fn auth_middleware(
    State(auth_service): State<AuthService>,
    request: Request<Body>,
    next: Next,
) -> Response {
    // Check if anonymous access is allowed
    if auth_service.allow_anonymous().await {
        // Anonymous access allowed, proceed without authentication
        return next.run(request).await;
    }
    
    // Check for authorization header first
    let header_token = request
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    
    // If header token is valid, proceed
    if auth_service.verify_token(header_token).await {
        return next.run(request).await;
    }
    
    // Check for token in query parameter (for video/image preview and download)
    // Parse the URI to get query parameters
    let uri = request.uri().to_string();
    let query_token = extract_token_from_query(&uri);
    
    // Verify query token
    if let Some(token) = query_token {
        if auth_service.verify_token(&token).await {
            return next.run(request).await;
        }
    }
    
    // Token is invalid or missing, return 401
    Response::builder()
        .status(StatusCode::UNAUTHORIZED)
        .header("Content-Type", "application/json")
        .body(Body::from("{\"success\":false,\"message\":\"Unauthorized - Please login first\"}"))
        .unwrap()
}

/// Extract token from URL query parameters
fn extract_token_from_query(uri: &str) -> Option<String> {
    // Find the query part of the URI
    let query_start = uri.find('?')?;
    let query = &uri[query_start + 1..];
    
    // Parse query parameters
    for param in query.split('&') {
        if let Some(value) = param.strip_prefix("token=") {
            // URL decode the token
            return Some(urlencoding_decode(value));
        }
    }
    
    None
}

/// Simple URL decoding for token
fn urlencoding_decode(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    
    while let Some(c) = chars.next() {
        if c == '%' {
            // Try to read two hex digits
            let hex = chars.by_ref().take(2).collect::<String>();
            if hex.len() == 2 {
                if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                    result.push(byte as char);
                } else {
                    result.push('%');
                    result.push_str(&hex);
                }
            } else {
                result.push('%');
                result.push_str(&hex);
            }
        } else if c == '+' {
            result.push(' ');
        } else {
            result.push(c);
        }
    }
    
    result
}