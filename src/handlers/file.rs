use axum::{
    extract::{Multipart, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::Response,
    Json,
};
use std::path::PathBuf;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio_util::io::ReaderStream;

use crate::error::{AppError, AppResult};
use crate::models::{ApiResponse, FileItem, FileListResponse, PathQuery, RenameRequest, DeleteRequest};
use crate::services::file_service::FileService;

/// List files and folders in a directory
pub async fn list_files(
    State(service): State<FileService>,
    Query(query): Query<PathQuery>,
) -> AppResult<Json<ApiResponse<FileListResponse>>> {
    let path = query.path.unwrap_or_default();
    let items = service.list_directory(&path)?;
    
    let parent_path = if path.is_empty() {
        None
    } else {
        Some(
            PathBuf::from(&path)
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
        )
    };

    let response = FileListResponse {
        total: items.len(),
        items,
        current_path: path,
        parent_path,
    };

    Ok(Json(ApiResponse::success(response)))
}

/// Upload a file
pub async fn upload_file(
    State(service): State<FileService>,
    Query(query): Query<PathQuery>,
    mut multipart: Multipart,
) -> AppResult<Json<ApiResponse<Vec<FileItem>>>> {
    let base_path = query.path.unwrap_or_default();
    let mut uploaded_files = Vec::new();

    tracing::info!("Starting file upload to path: {}", base_path);

    while let Some(mut field) = multipart.next_field().await.map_err(|e| {
        tracing::error!("Failed to read multipart field: {}", e);
        AppError::UploadError(format!("Failed to read multipart field: {}", e))
    })? {
        let filename = field
            .file_name()
            .ok_or_else(|| AppError::UploadError("No filename provided".to_string()))?
            .to_string();

        tracing::info!("Processing file: {}", filename);

        // Validate filename for security
        service.validate_filename(&filename)?;
        
        // Additional security check for script injection patterns
        crate::utils::validation::check_filename_security(&filename)
            .map_err(|e| AppError::ValidationError(e))?;
        
        // Log warning for potentially dangerous file extensions
        if let Some(warning) = crate::utils::validation::warn_dangerous_extension(&filename) {
            tracing::warn!("{}", warning);
        }

        let full_path = service.get_full_path(&base_path, &filename)?;

        // Create parent directories if needed
        if let Some(parent) = full_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        // Write file with optimized buffered writes (1MB buffer for better performance)
        let mut file = tokio::fs::File::create(&full_path).await?;
        let mut total_size = 0u64;
        // Use 1MB buffer for better I/O performance on large files
        const BUFFER_SIZE: usize = 1024 * 1024; // 1MB
        let mut buffer = Vec::with_capacity(BUFFER_SIZE);

        // Read chunks and write to file
        loop {
            let chunk = field.chunk().await.map_err(|e| {
                tracing::error!("Failed to read chunk for {}: {}", filename, e);
                AppError::UploadError(format!("Failed to read chunk: {}", e))
            })?;
            
            match chunk {
                Some(data) => {
                    buffer.extend_from_slice(&data);
                    total_size += data.len() as u64;
                    
                    // Flush buffer when it reaches capacity (1MB)
                    if buffer.len() >= BUFFER_SIZE {
                        file.write_all(&buffer).await.map_err(|e| {
                            tracing::error!("Failed to write to file {}: {}", filename, e);
                            AppError::UploadError(format!("Failed to write to file: {}", e))
                        })?;
                        buffer.clear();
                    }
                    
                    tracing::debug!("Received {} bytes for {}, total: {}", data.len(), filename, total_size);
                }
                None => {
                    // Write remaining buffer
                    if !buffer.is_empty() {
                        file.write_all(&buffer).await.map_err(|e| {
                            tracing::error!("Failed to write final buffer for {}: {}", filename, e);
                            AppError::UploadError(format!("Failed to write to file: {}", e))
                        })?;
                    }
                    break;
                }
            }
        }

        // Flush file to ensure all data is written
        file.flush().await?;
        // Sync file to disk only at the end for better performance
        file.sync_all().await?;

        tracing::info!("Uploaded file: {} ({} bytes)", filename, total_size);

        // Get file item info
        let file_item = FileItem::from_path(&service.base_path, &full_path)?;
        uploaded_files.push(file_item);
    }

    tracing::info!("Upload complete: {} files", uploaded_files.len());

    Ok(Json(ApiResponse::success_with_message(
        uploaded_files,
        "Files uploaded successfully",
    )))
}

/// Download a file
pub async fn download_file(
    State(service): State<FileService>,
    Query(query): Query<PathQuery>,
) -> AppResult<Response> {
    let path = query.path.ok_or_else(|| AppError::InvalidPath("No path provided".to_string()))?;
    
    let full_path = service.get_full_path("", &path)?;
    
    if !full_path.exists() {
        return Err(AppError::FileNotFound(path));
    }

    if full_path.is_dir() {
        return Err(AppError::InvalidPath("Cannot download a directory".to_string()));
    }

    let filename = full_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "download".to_string());

    let mime_type = mime_guess2::from_path(&full_path)
        .first_or_octet_stream();

    let file = tokio::fs::File::open(&full_path).await?;
    let stream = tokio_util::io::ReaderStream::new(file);
    let body = axum::body::Body::from_stream(stream);

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime_type.to_string())
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", filename),
        )
        .body(body)
        .unwrap())
}

/// Rename a file or folder
pub async fn rename_file(
    State(service): State<FileService>,
    Json(request): Json<RenameRequest>,
) -> AppResult<Json<ApiResponse<FileItem>>> {
    service.validate_filename(&request.new_name)?;

    let old_path = service.get_full_path(request.path.as_deref().unwrap_or(""), &request.old_name)?;
    let new_path = service.get_full_path(request.path.as_deref().unwrap_or(""), &request.new_name)?;

    if !old_path.exists() {
        return Err(AppError::FileNotFound(request.old_name));
    }

    if new_path.exists() {
        return Err(AppError::FileAlreadyExists(request.new_name));
    }

    tokio::fs::rename(&old_path, &new_path).await?;

    let file_item = FileItem::from_path(&service.base_path, &new_path)?;

    Ok(Json(ApiResponse::success_with_message(
        file_item,
        "Renamed successfully",
    )))
}

/// Delete files or folders
pub async fn delete_files(
    State(service): State<FileService>,
    Json(request): Json<DeleteRequest>,
) -> AppResult<Json<ApiResponse<Vec<String>>>> {
    let mut deleted = Vec::new();

    for item in request.items {
        let full_path = service.get_full_path(item.path.as_deref().unwrap_or(""), &item.name)?;

        if !full_path.exists() {
            continue;
        }

        if item.is_dir {
            tokio::fs::remove_dir_all(&full_path).await?;
        } else {
            tokio::fs::remove_file(&full_path).await?;
        }

        deleted.push(item.name);
        tracing::info!("Deleted: {:?}", full_path);
    }

    let count = deleted.len();
    Ok(Json(ApiResponse::success_with_message(
        deleted,
        &format!("{} items deleted successfully", count),
    )))
}

/// Preview a file with Range support for video streaming
pub async fn preview_file(
    State(service): State<FileService>,
    Query(query): Query<PathQuery>,
    headers: HeaderMap,
) -> AppResult<Response> {
    let path = query.path.ok_or_else(|| AppError::InvalidPath("No path provided".to_string()))?;
    
    let full_path = service.get_full_path("", &path)?;
    
    if !full_path.exists() {
        return Err(AppError::FileNotFound(path));
    }

    if full_path.is_dir() {
        return Err(AppError::InvalidPath("Cannot preview a directory".to_string()));
    }

    // Get file metadata
    let metadata = tokio::fs::metadata(&full_path).await?;
    let file_size = metadata.len();
    
    let mime_type = mime_guess2::from_path(&full_path).first_or_octet_stream();
    let mime_str = mime_type.to_string();

    // Check for Range header
    let range_header = headers.get(header::RANGE);
    
    if let Some(range) = range_header {
        // Parse Range header (e.g., "bytes=0-1023" or "bytes=1024-")
        let range_str = range.to_str().unwrap_or("");
        
        if let Some(range_spec) = parse_range_header(range_str, file_size) {
            // Open file and seek to start position
            let mut file = tokio::fs::File::open(&full_path).await?;
            file.seek(std::io::SeekFrom::Start(range_spec.start)).await?;
            
            // Create a limited reader for the requested range
            let take_reader = file.take(range_spec.length);
            let stream = ReaderStream::new(take_reader);
            let body = axum::body::Body::from_stream(stream);
            
            return Ok(Response::builder()
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, mime_str)
                .header(header::CONTENT_LENGTH, range_spec.length.to_string())
                .header(
                    header::CONTENT_RANGE,
                    format!("bytes {}-{}/{}", range_spec.start, range_spec.end, file_size),
                )
                .header(header::ACCEPT_RANGES, "bytes")
                .body(body)
                .unwrap());
        }
    }

    // No Range header or invalid Range - return full file as stream
    let file = tokio::fs::File::open(&full_path).await?;
    let stream = ReaderStream::new(file);
    let body = axum::body::Body::from_stream(stream);

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime_str)
        .header(header::CONTENT_LENGTH, file_size.to_string())
        .header(header::ACCEPT_RANGES, "bytes")
        .body(body)
        .unwrap())
}

/// Parse Range header and return start, end, and length
fn parse_range_header(range_str: &str, file_size: u64) -> Option<RangeSpec> {
    // Expected format: "bytes=start-end" or "bytes=start-"
    if !range_str.starts_with("bytes=") {
        return None;
    }
    
    let range_part = &range_str[6..]; // Remove "bytes="
    
    // Handle multiple ranges (we only support single range for simplicity)
    if range_part.contains(',') {
        // For multiple ranges, just return the first one
        let first_range = range_part.split(',').next().unwrap_or("");
        return parse_single_range(first_range, file_size);
    }
    
    parse_single_range(range_part, file_size)
}

fn parse_single_range(range_part: &str, file_size: u64) -> Option<RangeSpec> {
    let parts: Vec<&str> = range_part.split('-').collect();
    
    if parts.len() != 2 {
        return None;
    }
    
    let start: u64 = parts[0].parse().ok()?;
    let end: u64 = if parts[1].is_empty() {
        // "bytes=start-" means from start to end of file
        file_size - 1
    } else {
        parts[1].parse().ok()?
    };
    
    // Validate range
    if start > end || start >= file_size {
        return None;
    }
    
    // Clamp end to file size
    let end = std::cmp::min(end, file_size - 1);
    let length = end - start + 1;
    
    Some(RangeSpec { start, end, length })
}

struct RangeSpec {
    start: u64,
    end: u64,
    length: u64,
}