use axum::{
    body::Body,
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "static"]
pub struct StaticAssets;

/// Serve static files
pub async fn serve_static(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches('/');

    // Handle root path
    let path = if path.is_empty() || path == "/" {
        "index.html"
    } else {
        path
    };

    // Try to get the file from embedded assets
    match StaticAssets::get(path) {
        Some(content) => {
            let mime_type = mime_guess2::from_path(path).first_or_octet_stream();
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime_type.as_ref())
                .body(Body::from(content.data.into_owned()))
                .unwrap()
        }
        None => {
            // Only return index.html for navigation routes (not for assets like JS, CSS, images)
            // Check if this is a static asset request
            let is_asset = path.starts_with("assets/")
                || path.ends_with(".js")
                || path.ends_with(".css")
                || path.ends_with(".svg")
                || path.ends_with(".png")
                || path.ends_with(".jpg")
                || path.ends_with(".gif")
                || path.ends_with(".ico")
                || path.ends_with(".woff")
                || path.ends_with(".woff2");
            
            // For SPA navigation routes (not API or assets), return index.html
            if !path.starts_with("api/") && !is_asset {
                if let Some(content) = StaticAssets::get("index.html") {
                    return Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "text/html")
                        .body(Body::from(content.data.into_owned()))
                        .unwrap();
                }
            }
            
            // Return 404 for assets or API routes that don't exist
            Response::builder()
                .status(StatusCode::NOT_FOUND)
                .header(header::CONTENT_TYPE, "text/plain")
                .body(Body::from("Not Found"))
                .unwrap()
        }
    }
}