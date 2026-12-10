use axum::{extract::State, http::StatusCode};
use std::sync::Arc;
use super::models::{AuthResponse, LoginPayload, RegisterPayload};
use crate::core::error::AppError;
use crate::core::extractors::AppJson;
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