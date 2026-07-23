use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts, header::AUTHORIZATION},
};
use super::jwt;    
use super::models::Claims; 

impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // 1. Lấy Header Authorization
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;

        // 2. Kiểm tra format "Bearer <token>"
        if !auth_header.starts_with("Bearer ") {
            return Err(StatusCode::UNAUTHORIZED);
        }

        // 3. Cắt lấy phần token phía sau
        let token = &auth_header[7..];

        // 4. Giải mã và verify bằng jwt.rs
        match jwt::verify_jwt(token) {
            Ok(claims) => Ok(claims),
            Err(_) => Err(StatusCode::UNAUTHORIZED),
        }
    }
}