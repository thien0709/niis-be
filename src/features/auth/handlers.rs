use axum::{extract::State, http::StatusCode};
use std::sync::Arc;
use super::models::{
    AuthResponse, Claims, LoginPayload, PublicUserProfile, RegisterPayload, UpdateProfilePayload,
    UserInfo,
};
use crate::core::error::AppError;
use crate::core::extractors::{AppJson, AppPath};
use crate::core::response::ApiResponse;
use crate::core::state::AppState;

pub async fn register(
    State(state): State<Arc<AppState>>,
    AppJson(payload): AppJson<RegisterPayload>,
) -> Result<(StatusCode, ApiResponse<AuthResponse>), AppError> {
    let response = state
        .auth_service
        .register(payload, &state.config.jwt_secret)
        .await?;

    Ok((StatusCode::CREATED, ApiResponse::success(response)))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    AppJson(payload): AppJson<LoginPayload>,
) -> Result<ApiResponse<AuthResponse>, AppError> {
    let response = state
        .auth_service
        .login(payload, &state.config.jwt_secret)
        .await?;

    Ok(ApiResponse::success(response))
}

pub async fn get_me(
    State(state): State<Arc<AppState>>,
    claims: Claims,
) -> Result<ApiResponse<UserInfo>, AppError> {
    let user = state.auth_service.get_me(&claims).await?;
    Ok(ApiResponse::success(user))
}

pub async fn update_me(
    State(state): State<Arc<AppState>>,
    claims: Claims,
    AppJson(payload): AppJson<UpdateProfilePayload>,
) -> Result<ApiResponse<UserInfo>, AppError> {
    let user = state.auth_service.update_me(&claims, payload).await?;
    Ok(ApiResponse::success(user))
}

pub async fn get_public_profile(
    State(state): State<Arc<AppState>>,
    AppPath(username): AppPath<String>,
) -> Result<ApiResponse<PublicUserProfile>, AppError> {
    let profile = state.auth_service.get_public_profile(&username).await?;
    Ok(ApiResponse::success(profile))
}