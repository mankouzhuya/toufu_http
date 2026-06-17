pub mod file;
pub mod folder;
pub mod search;
pub mod download;
pub mod static_files;
pub mod auth;
pub mod middleware;

use axum::{
    routing::{get, post, put, delete},
    Router,
    middleware as axum_middleware,
    extract::DefaultBodyLimit,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::services::file_service::FileService;
use crate::services::auth_service::AuthService;

pub fn create_router(file_service: FileService, auth_service: AuthService) -> Router {
    // CORS configuration
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Create auth routes (no authentication required for these)
    let auth_routes = Router::new()
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/check", get(auth::check_auth))
        .route("/auth/config", get(auth::get_auth_config))
        .route("/auth/captcha", get(auth::get_captcha))
        .with_state(auth_service.clone());

    // Create API routes with authentication middleware
    let api_routes = Router::new()
        // File operations
        .route("/files", get(file::list_files))
        .route("/files/upload", post(file::upload_file))
        .route("/files/download", get(file::download_file))
        .route("/files/rename", put(file::rename_file))
        .route("/files/delete", delete(file::delete_files))
        .route("/files/preview", get(file::preview_file))
        // Folder operations
        .route("/folders", post(folder::create_folder))
        .route("/folders/rename", put(folder::rename_folder))
        .route("/folders/delete", delete(folder::delete_folder))
        // Search
        .route("/search", get(search::search))
        // Batch download
        .route("/download/batch", post(download::batch_download))
        .route_layer(axum_middleware::from_fn_with_state(
            auth_service.clone(),
            middleware::auth_middleware,
        ))
        .with_state(file_service);

    // Create main router - no body limit for file uploads (unlimited file size)
    Router::new()
        .nest("/api", api_routes)
        .nest("/api", auth_routes)
        .fallback(static_files::serve_static)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .layer(DefaultBodyLimit::max(1024 * 1024 * 1024)) // 1GB limit for large file uploads
}