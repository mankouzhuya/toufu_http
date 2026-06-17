use axum::{
    extract::State,
    http::{header, StatusCode},
    response::Response,
    Json,
};
use std::path::Path;
use std::io::Cursor;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::error::{AppError, AppResult};
use crate::models::BatchDownloadRequest;
use crate::services::file_service::FileService;

/// Batch download files and folders as ZIP (optimized for performance)
pub async fn batch_download(
    State(service): State<FileService>,
    Json(request): Json<BatchDownloadRequest>,
) -> AppResult<Response> {
    if request.items.is_empty() {
        return Err(AppError::ValidationError("No items selected for download".to_string()));
    }

    // Estimate total size to optimize memory allocation
    let estimated_size = estimate_total_size(&service, &request.items)?;
    
    // Create ZIP with pre-allocated buffer for estimated size
    batch_download_memory(&service, request.items, estimated_size).await
}

/// Estimate total size of files to download
fn estimate_total_size(service: &FileService, items: &[crate::models::BatchDownloadItem]) -> AppResult<u64> {
    let mut total = 0u64;
    for item in items {
        let full_path = service.get_full_path(item.path.as_deref().unwrap_or(""), &item.name)?;
        if full_path.exists() {
            if item.is_dir {
                // Estimate directory size by walking it
                use walkdir::WalkDir;
                for entry in WalkDir::new(&full_path).into_iter().filter_map(|e| e.ok()) {
                    if entry.file_type().is_file() {
                        total += entry.metadata().ok().map(|m| m.len()).unwrap_or(0);
                    }
                }
            } else {
                total += std::fs::metadata(&full_path).ok().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    Ok(total)
}

/// Batch download using in-memory buffer (optimized for performance)
async fn batch_download_memory(
    service: &FileService,
    items: Vec<crate::models::BatchDownloadItem>,
    estimated_size: u64,
) -> AppResult<Response> {
    // Pre-allocate buffer with estimated size (add 10% overhead for ZIP metadata)
    let buffer_capacity = (estimated_size as f64 * 1.1) as usize;
    let mut buffer = Cursor::new(Vec::with_capacity(buffer_capacity));
    
    {
        let mut zip = ZipWriter::new(&mut buffer);
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        for item in items {
            let full_path = service.get_full_path(item.path.as_deref().unwrap_or(""), &item.name)?;

            if !full_path.exists() {
                continue;
            }

            if item.is_dir {
                // Add directory and all its contents
                add_directory_to_zip(&mut zip, full_path.as_path(), &item.name, options)?;
            } else {
                // Add single file
                add_file_to_zip(&mut zip, full_path.as_path(), &item.name, options)?;
            }
        }

        zip.finish().map_err(|e| AppError::InternalError(format!("Failed to create ZIP: {}", e)))?;
    }

    let zip_data = buffer.into_inner();

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/zip")
        .header(
            header::CONTENT_DISPOSITION,
            "attachment; filename=\"download.zip\"",
        )
        .header(header::CONTENT_LENGTH, zip_data.len())
        .body(zip_data.into())
        .unwrap())
}

fn add_file_to_zip<W: std::io::Write + std::io::Seek>(
    zip: &mut ZipWriter<W>,
    file_path: &Path,
    name_in_zip: &str,
    options: SimpleFileOptions,
) -> AppResult<()> {
    // Use buffered reading for better performance (256KB buffer)
    let file = std::fs::File::open(file_path)?;
    let mut reader = std::io::BufReader::with_capacity(256 * 1024, file);
    
    zip.start_file(name_in_zip, options)
        .map_err(|e| AppError::InternalError(format!("Failed to start ZIP entry: {}", e)))?;
    
    std::io::copy(&mut reader, zip)
        .map_err(|e| AppError::InternalError(format!("Failed to write to ZIP: {}", e)))?;
    
    Ok(())
}

fn add_directory_to_zip<W: std::io::Write + std::io::Seek>(
    zip: &mut ZipWriter<W>,
    dir_path: &Path,
    name_in_zip: &str,
    options: SimpleFileOptions,
) -> AppResult<()> {
    use walkdir::WalkDir;

    // Add directory entry
    zip.add_directory(name_in_zip.to_string() + "/", options)
        .map_err(|e| AppError::InternalError(format!("Failed to add directory to ZIP: {}", e)))?;

    // Add all files in directory
    for entry in WalkDir::new(dir_path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        let relative_path = path.strip_prefix(dir_path)
            .map_err(|e| AppError::InternalError(format!("Failed to get relative path: {}", e)))?;
        
        let name = format!("{}/{}", name_in_zip, relative_path.to_string_lossy());

        if path.is_dir() {
            zip.add_directory(name + "/", options)
                .map_err(|e| AppError::InternalError(format!("Failed to add directory to ZIP: {}", e)))?;
        } else {
            add_file_to_zip(zip, path, &name, options)?;
        }
    }

    Ok(())
}