use axum::{
    extract::{Query, State},
    Json,
};

use crate::error::{AppError, AppResult};
use crate::models::{ApiResponse, CreateFolderRequest, FileItem, PathQuery, RenameRequest};
use crate::services::file_service::FileService;

/// Create a new folder
pub async fn create_folder(
    State(service): State<FileService>,
    Json(request): Json<CreateFolderRequest>,
) -> AppResult<Json<ApiResponse<FileItem>>> {
    service.validate_filename(&request.name)?;

    let full_path = service.get_full_path(request.path.as_deref().unwrap_or(""), &request.name)?;

    if full_path.exists() {
        return Err(AppError::FileAlreadyExists(request.name));
    }

    tokio::fs::create_dir_all(&full_path).await?;

    let file_item = FileItem::from_path(&service.base_path, &full_path)?;

    Ok(Json(ApiResponse::success_with_message(
        file_item,
        "Folder created successfully",
    )))
}

/// Rename a folder
pub async fn rename_folder(
    State(service): State<FileService>,
    Json(request): Json<RenameRequest>,
) -> AppResult<Json<ApiResponse<FileItem>>> {
    service.validate_filename(&request.new_name)?;

    let old_path = service.get_full_path(request.path.as_deref().unwrap_or(""), &request.old_name)?;
    let new_path = service.get_full_path(request.path.as_deref().unwrap_or(""), &request.new_name)?;

    if !old_path.exists() {
        return Err(AppError::FileNotFound(request.old_name));
    }

    if !old_path.is_dir() {
        return Err(AppError::InvalidPath("Not a directory".to_string()));
    }

    if new_path.exists() {
        return Err(AppError::FileAlreadyExists(request.new_name));
    }

    tokio::fs::rename(&old_path, &new_path).await?;

    let file_item = FileItem::from_path(&service.base_path, &new_path)?;

    Ok(Json(ApiResponse::success_with_message(
        file_item,
        "Folder renamed successfully",
    )))
}

/// Delete a folder (recursively)
pub async fn delete_folder(
    State(service): State<FileService>,
    Query(query): Query<PathQuery>,
) -> AppResult<Json<ApiResponse<String>>> {
    let path = query.path.ok_or_else(|| AppError::InvalidPath("No path provided".to_string()))?;
    
    let full_path = service.get_full_path("", &path)?;

    if !full_path.exists() {
        return Err(AppError::FileNotFound(path));
    }

    if !full_path.is_dir() {
        return Err(AppError::InvalidPath("Not a directory".to_string()));
    }

    // Recursively delete folder and all contents
    tokio::fs::remove_dir_all(&full_path).await?;

    tracing::info!("Deleted folder: {:?}", full_path);

    Ok(Json(ApiResponse::success_with_message(
        path,
        "Folder deleted successfully",
    )))
}