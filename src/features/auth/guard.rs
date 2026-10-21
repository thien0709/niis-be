use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts, header::AUTHORIZATION},
};
use std::sync::Arc;
use crate::core::state::AppState;
use super::jwt;
use super::models::Claims;

impl FromRequestParts<Arc<AppState>> for Claims {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, state: &Arc<AppState>) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;

        if !auth_header.starts_with("Bearer ") {
            return Err(StatusCode::UNAUTHORIZED);
        }

        let token = &auth_header[7..];
        
        // Trích xuất secret từ config và truyền vào
        let secret = &state.config.jwt_secret;
        match jwt::verify_jwt(token, secret) {
            Ok(claims) => Ok(claims),
            Err(_) => Err(StatusCode::UNAUTHORIZED),
        }
    }
}