use axum::{extract::State, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;

use crate::core::error::AppError;
use crate::core::extractors::{AppJson, AppPath, AppQuery};
use crate::core::pagination::{PaginatedResponse, PaginationQuery};
use crate::core::response::ApiResponse;
use crate::core::state::AppState;
use crate::features::auth::Claims;
use super::models::{Comment, CreateCommentPayload, UpdateCommentPayload};

pub async fn create_comment(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(post_id): AppPath<Uuid>,
    AppJson(payload): AppJson<CreateCommentPayload>,
) -> Result<(StatusCode, ApiResponse<Comment>), AppError> {
    let comment = state
        .comment_service
        .create_comment(&claims, post_id, payload)
        .await?;
    Ok((StatusCode::CREATED, ApiResponse::success(comment)))
}

pub async fn get_post_comments(
    State(state): State<Arc<AppState>>,
    AppPath(post_id): AppPath<Uuid>,
    AppQuery(pagination): AppQuery<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<Comment>>, AppError> {
    let comments = state
        .comment_service
        .get_post_comments(post_id, &pagination)
        .await?;
    Ok(ApiResponse::success(comments))
}

pub async fn get_comment_replies(
    State(state): State<Arc<AppState>>,
    AppPath(comment_id): AppPath<Uuid>,
    AppQuery(pagination): AppQuery<PaginationQuery>,
) -> Result<ApiResponse<PaginatedResponse<Comment>>, AppError> {
    let replies = state
        .comment_service
        .get_comment_replies(comment_id, &pagination)
        .await?;
    Ok(ApiResponse::success(replies))
}

pub async fn update_comment(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(comment_id): AppPath<Uuid>,
    AppJson(payload): AppJson<UpdateCommentPayload>,
) -> Result<ApiResponse<Comment>, AppError> {
    let comment = state
        .comment_service
        .update_comment(&claims, comment_id, payload)
        .await?;
    Ok(ApiResponse::success(comment))
}

pub async fn delete_comment(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppPath(comment_id): AppPath<Uuid>,
) -> Result<StatusCode, AppError> {
    state
        .comment_service
        .delete_comment(&claims, comment_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
