use axum::{Json, extract::{Path, State}, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;

use super::models::{Category, CreateCategoryPayload, UpdateCategoryPayload};
use crate::features::auth::Claims;
use crate::core::state::AppState;
use crate::core::error::AppError;

pub async fn create_category(
    State(state): State<Arc<AppState>>,
    claims: Claims, 
    Json(payload): Json<CreateCategoryPayload>,
) -> Result<Json<Category>, AppError> {
    let category = state.category_service.create_category(&claims, payload).await?;
    Ok(Json(category))
}

pub async fn get_categories(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Category>>, AppError> {
    let categories = state.category_service.get_categories().await?;
    Ok(Json(categories))
}

pub async fn update_category(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    Path(category_id): Path<Uuid>,
    Json(payload): Json<UpdateCategoryPayload>,
) -> Result<Json<Category>, AppError> {
    let category = state.category_service.update_category(&claims, category_id, payload).await?;
    Ok(Json(category))
}

pub async fn delete_category(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    Path(category_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    state.category_service.delete_category(&claims, category_id).await?;
    Ok(StatusCode::NO_CONTENT)
}