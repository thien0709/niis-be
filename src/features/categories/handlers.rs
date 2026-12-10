use axum::{extract::State, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;

use super::models::{Category, CreateCategoryPayload, UpdateCategoryPayload};
use crate::core::error::AppError;
use crate::core::extractors::{AppJson, AppPath};
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::Claims;

pub async fn create_category(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppJson(payload): AppJson<CreateCategoryPayload>,
) -> Result<(StatusCode, ApiResponse<Category>), AppError> {
    let category = state.category_service.create_category(&claims, payload).await?;
    Ok((StatusCode::CREATED, ApiResponse::success(category)))
}

pub async fn get_categories(
    State(state): State<Arc<AppState>>,
) -> Result<ApiResponse<Vec<Category>>, AppError> {
    let categories = state.category_service.get_categories().await?;
    Ok(ApiResponse::success(categories))
}

pub async fn update_category(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(category_id): AppPath<Uuid>,
    AppJson(payload): AppJson<UpdateCategoryPayload>,
) -> Result<ApiResponse<Category>, AppError> {
    let category = state.category_service.update_category(&claims, category_id, payload).await?;
    Ok(ApiResponse::success(category))
}

pub async fn delete_category(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(category_id): AppPath<Uuid>,
) -> Result<StatusCode, AppError> {
    state.category_service.delete_category(&claims, category_id).await?;
    Ok(StatusCode::NO_CONTENT)
}