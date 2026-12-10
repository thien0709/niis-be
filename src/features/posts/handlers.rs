use axum::{extract::{Path, Query, State}, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;

use crate::core::error::AppError;
use crate::core::extractors::AppJson;
use crate::core::pagination::{PaginatedResponse, PaginationQuery};
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::Claims;
use super::models::{Post, CreatePostPayload, UpdatePostPayload};

pub async fn create_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppJson(payload): AppJson<CreatePostPayload>,
) -> Result<(StatusCode, ApiResponse<Post>), AppError> {
    let post = state.post_service.create_post(&claims, payload).await?;
    Ok((StatusCode::CREATED, ApiResponse::success(post)))
}

pub async fn get_posts(
    State(state): State<Arc<AppState>>,
    Query(pagination): Query<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<Post>>, AppError> {
    let posts = state.post_service.get_all_posts(&pagination).await?;
    Ok(ApiResponse::success(posts))
}

pub async fn get_post_by_slug(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Result<ApiResponse<Post>, AppError> {
    let post = state.post_service.get_post_by_slug(&slug).await?;
    Ok(ApiResponse::success(post))
}

pub async fn get_posts_by_category(
    State(state): State<Arc<AppState>>,
    Path(category_id): Path<Uuid>,
    Query(pagination): Query<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<Post>>, AppError> {
    let posts = state
        .post_service
        .get_posts_by_category(category_id, &pagination)
        .await?;
    Ok(ApiResponse::success(posts))
}

pub async fn edit_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    Path(post_id): Path<Uuid>,
    AppJson(payload): AppJson<UpdatePostPayload>,
) -> Result<ApiResponse<Post>, AppError> {
    let post = state.post_service.edit_post(&claims, post_id, payload).await?;
    Ok(ApiResponse::success(post))
}

pub async fn delete_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    Path(post_id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    state.post_service.delete_post(&claims, post_id).await?;
    Ok(StatusCode::NO_CONTENT)
}