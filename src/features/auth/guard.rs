use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use std::sync::Arc;
use crate::core::error::AppError;
use crate::core::state::AppState;
use super::jwt;
use super::models::Claims;

impl FromRequestParts<Arc<AppState>> for Claims {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &Arc<AppState>) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing Authorization header".to_string()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Invalid Authorization header format".to_string()))?;

        // Trích xuất secret từ config và truyền vào
        let secret = &state.config.jwt_secret;
        jwt::verify_jwt(token, secret)
            .map_err(|_| AppError::Unauthorized("Invalid or expired token".to_string()))
    }
}

pub struct OptionalClaims(pub Option<Claims>);

impl FromRequestParts<Arc<AppState>> for OptionalClaims {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &Arc<AppState>) -> Result<Self, Self::Rejection> {
        let Some(header_val) = parts.headers.get(AUTHORIZATION) else {
            return Ok(OptionalClaims(None));
        };

        let auth_header = header_val
            .to_str()
            .map_err(|_| AppError::Unauthorized("Invalid Authorization header".to_string()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Invalid Authorization header format".to_string()))?;

        let claims = jwt::verify_jwt(token, &state.config.jwt_secret)
            .map_err(|_| AppError::Unauthorized("Invalid or expired token".to_string()))?;

        Ok(OptionalClaims(Some(claims)))
    }
}