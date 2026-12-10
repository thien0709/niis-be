use axum::{extract::State, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;

use crate::core::error::AppError;
use crate::core::extractors::{AppJson, AppPath, AppQuery};
use crate::core::pagination::{PaginatedResponse, PaginationQuery};
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::Claims;
use super::models::{CreatePostPayload, Post, PostSummary, UpdatePostPayload};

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
    AppQuery(pagination): AppQuery<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<PostSummary>>, AppError> {
    let posts = state.post_service.get_all_posts(&pagination).await?;
    Ok(ApiResponse::success(posts))
}

pub async fn get_my_posts(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppQuery(pagination): AppQuery<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<PostSummary>>, AppError> {
    let posts = state
        .post_service
        .get_my_posts(&claims, &pagination)
        .await?;
    Ok(ApiResponse::success(posts))
}

pub async fn get_post_by_slug(
    State(state): State<Arc<AppState>>,
    AppPath(slug): AppPath<String>,
) -> Result<ApiResponse<Post>, AppError> {
    let post = state.post_service.get_post_by_slug(&slug).await?;
    Ok(ApiResponse::success(post))
}

pub async fn get_posts_by_category(
    State(state): State<Arc<AppState>>,
    AppPath(category_id): AppPath<Uuid>,
    AppQuery(pagination): AppQuery<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<PostSummary>>, AppError> {
    let posts = state
        .post_service
        .get_posts_by_category(category_id, &pagination)
        .await?;
    Ok(ApiResponse::success(posts))
}

pub async fn edit_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(post_id): AppPath<Uuid>,
    AppJson(payload): AppJson<UpdatePostPayload>,
) -> Result<ApiResponse<Post>, AppError> {
    let post = state.post_service.edit_post(&claims, post_id, payload).await?;
    Ok(ApiResponse::success(post))
}

pub async fn delete_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(post_id): AppPath<Uuid>,
) -> Result<StatusCode, AppError> {
    state.post_service.delete_post(&claims, post_id).await?;
    Ok(StatusCode::NO_CONTENT)
}