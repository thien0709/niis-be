use axum::{extract::State, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;

use crate::core::error::AppError;
use crate::core::extractors::{AppJson, AppPath, AppQuery};
use crate::core::pagination::{PaginatedResponse, PaginationQuery};
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::{Claims, OptionalClaims};
use super::models::{
    CreatePostPayload, LikeResponse, Post, PostListQuery, PostSummary, SaveResponse,
    UpdatePostPayload,
};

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
    OptionalClaims(claims): OptionalClaims,
    AppQuery(query): AppQuery<PostListQuery>,
) -> Result<ApiResponse<PaginatedResponse<PostSummary>>, AppError> {
    let posts = state
        .post_service
        .get_all_posts(claims.as_ref(), &query)
        .await?;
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

pub async fn get_saved_posts(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppQuery(pagination): AppQuery<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<PostSummary>>, AppError> {
    let posts = state
        .post_service
        .get_saved_posts(&claims, &pagination)
        .await?;
    Ok(ApiResponse::success(posts))
}

pub async fn get_post_by_slug(
    State(state): State<Arc<AppState>>,
    OptionalClaims(claims): OptionalClaims,
    AppPath(slug): AppPath<String>,
) -> Result<ApiResponse<Post>, AppError> {
    let post = state
        .post_service
        .get_post_by_slug(&slug, claims.as_ref())
        .await?;
    Ok(ApiResponse::success(post))
}

pub async fn get_posts_by_category(
    State(state): State<Arc<AppState>>,
    OptionalClaims(claims): OptionalClaims,
    AppPath(category_id): AppPath<Uuid>,
    AppQuery(pagination): AppQuery<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<PostSummary>>, AppError> {
    let posts = state
        .post_service
        .get_posts_by_category(category_id, claims.as_ref(), &pagination)
        .await?;
    Ok(ApiResponse::success(posts))
}

pub async fn get_posts_by_username(
    State(state): State<Arc<AppState>>,
    OptionalClaims(claims): OptionalClaims,
    AppPath(username): AppPath<String>,
    AppQuery(pagination): AppQuery<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<PostSummary>>, AppError> {
    let posts = state
        .post_service
        .get_posts_by_username(&username, claims.as_ref(), &pagination)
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

pub async fn like_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(post_id): AppPath<Uuid>,
) -> Result<ApiResponse<LikeResponse>, AppError> {
    let res = state.post_service.like_post(&claims, post_id).await?;
    Ok(ApiResponse::success(res))
}

pub async fn unlike_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(post_id): AppPath<Uuid>,
) -> Result<ApiResponse<LikeResponse>, AppError> {
    let res = state.post_service.unlike_post(&claims, post_id).await?;
    Ok(ApiResponse::success(res))
}

pub async fn save_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(post_id): AppPath<Uuid>,
) -> Result<ApiResponse<SaveResponse>, AppError> {
    let res = state.post_service.save_post(&claims, post_id).await?;
    Ok(ApiResponse::success(res))
}

pub async fn unsave_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(post_id): AppPath<Uuid>,
) -> Result<ApiResponse<SaveResponse>, AppError> {
    let res = state.post_service.unsave_post(&claims, post_id).await?;
    Ok(ApiResponse::success(res))
}
