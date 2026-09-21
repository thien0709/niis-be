use axum::{Json, extract::State, http::StatusCode};

use super::models::{AuthResponse, LoginPayload, RegisterPayload};
use super::service::AuthError;
use crate::core::state::AppState;

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterPayload>,
) -> Result<Json<AuthResponse>, StatusCode> {
    match state.auth_service.register(payload).await {
        Ok(response) => Ok(Json(response)),
        // Mật khẩu xác nhận không khớp -> Trả về 400 Bad Request
        Err(AuthError::PasswordMismatch) => Err(StatusCode::BAD_REQUEST),
        // Tài khoản đã tồn tại -> Trả về 409 Conflict (chuẩn RESTful hơn 400)
        Err(AuthError::UserExists) => Err(StatusCode::CONFLICT),
        // Lỗi hệ thống -> Trả về 500 Internal Server Error
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<AuthResponse>, StatusCode> {
    match state.auth_service.login(payload).await {
        Ok(response) => Ok(Json(response)),
        // Sai tài khoản hoặc mật khẩu -> Trả về 401 Unauthorized
        Err(AuthError::InvalidCredentials) => Err(StatusCode::UNAUTHORIZED),
        // Tài khoản bị khóa -> Trả về 403 Forbidden
        Err(AuthError::UserBlocked) => Err(StatusCode::FORBIDDEN),
        // Lỗi hệ thống -> Trả về 500 Internal Server Error
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}