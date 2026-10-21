use axum::{Json, extract::State, http::StatusCode};
use std::sync::Arc;
use super::models::{AuthResponse, LoginPayload, RegisterPayload};
use crate::core::state::AppState;
use crate::core::error::AppError;
use crate::core::response::ApiResponse; // Import ApiResponse

pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterPayload>,
) -> Result<(StatusCode, Json<ApiResponse<AuthResponse>>), AppError> {
    let response = state
        .auth_service
        .register(payload, &state.config.jwt_secret)
        .await?;

    Ok((StatusCode::CREATED, Json(ApiResponse::success(response))))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<ApiResponse<AuthResponse>>, AppError> {
    let response = state
        .auth_service
        .login(payload, &state.config.jwt_secret)
        .await?;

    Ok(Json(ApiResponse::success(response)))
}