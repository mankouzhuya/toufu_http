use axum::{
    extract::{Query, State},
    Json,
};
use walkdir::WalkDir;

use crate::error::{AppError, AppResult};
use crate::models::{ApiResponse, FileItem, SearchRequest, SearchResult, SearchType};
use crate::services::file_service::FileService;

/// Search for files and folders
pub async fn search(
    State(service): State<FileService>,
    Query(request): Query<SearchRequest>,
) -> AppResult<Json<ApiResponse<SearchResult>>> {
    if request.query.is_empty() {
        return Err(AppError::ValidationError("搜索关键词不能为空".to_string()));
    }

    let base_search_path = if let Some(path) = &request.path {
        service.get_full_path("", path)?
    } else {
        service.base_path.clone()
    };

    if !base_search_path.exists() {
        let path_str = request.path.clone().unwrap_or_default();
        return Err(AppError::ValidationError(
            if path_str.is_empty() {
                "共享目录不存在".to_string()
            } else {
                format!("目录 '{}' 不存在", path_str)
            }
        ));
    }

    let query_lower = request.query.to_lowercase();
    let mut items = Vec::new();

    let walk = if request.recursive {
        WalkDir::new(&base_search_path).into_iter()
    } else {
        WalkDir::new(&base_search_path).max_depth(1).into_iter()
    };

    for entry in walk.filter_map(|e| e.ok()) {
        let path = entry.path();
        
        // Skip the base path itself
        if path == base_search_path {
            continue;
        }

        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        // Check if name matches query
        if !name.to_lowercase().contains(&query_lower) {
            continue;
        }

        let is_dir = path.is_dir();

        // Filter by search type
        match request.search_type {
            SearchType::File => {
                if is_dir {
                    continue;
                }
            }
            SearchType::Folder => {
                if !is_dir {
                    continue;
                }
            }
            SearchType::All => {}
        }

        // Create file item
        if let Ok(file_item) = FileItem::from_path(&service.base_path, path) {
            items.push(file_item);
        }
    }

    let total = items.len();

    Ok(Json(ApiResponse::success(SearchResult {
        items,
        query: request.query,
        total,
    })))
}