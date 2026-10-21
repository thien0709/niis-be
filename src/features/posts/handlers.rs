use axum::{Json, extract::{Path, State}, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;

use crate::core::state::AppState;
use crate::core::error::AppError;
use crate::features::auth::Claims;
use super::models::{Post, CreatePostPayload, UpdatePostPayload};

pub async fn create_post(
    State(state): State<Arc<AppState>>,
    claims: Claims, 
    Json(payload): Json<CreatePostPayload>,
) -> Result<Json<Post>, AppError> {
    let post = state.post_service.create_post(&claims, payload).await?;
    Ok(Json(post))
}

pub async fn get_posts(
    State(state): State<Arc<AppState>>
) -> Result<Json<Vec<Post>>, AppError> {
    let posts = state.post_service.get_all_posts().await?;
    Ok(Json(posts))
}

pub async fn get_post_by_slug(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Result<Json<Post>, AppError> {
    let post = state.post_service.get_post_by_slug(&slug).await?;
    Ok(Json(post))
}

pub async fn get_posts_by_category(
    State(state): State<Arc<AppState>>,
    Path(category_id): Path<Uuid>, 
) -> Result<Json<Vec<Post>>, AppError> {
    let posts = state.post_service.get_posts_by_category(category_id).await?;
    Ok(Json(posts))
}

pub async fn edit_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    Path(post_id): Path<Uuid>, 
    Json(payload): Json<UpdatePostPayload>,
) -> Result<Json<Post>, AppError> {
    let post = state.post_service.edit_post(&claims, post_id, payload).await?;
    Ok(Json(post))
}

pub async fn delete_post(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    Path(post_id): Path<Uuid>, 
) -> Result<StatusCode, AppError> {
    state.post_service.delete_post(&claims, post_id).await?;
    Ok(StatusCode::NO_CONTENT)
}