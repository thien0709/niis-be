use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey, errors::Error};
use std::env;
use chrono::{Utc, Duration}; // Sử dụng chrono cho đồng bộ với các module khác
use super::models::Claims;

// Hàm tạo Token
pub fn create_jwt(user_id: &str, role: &str) -> Result<String, Error> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set in .env");
    
    let now = Utc::now();
    let expiration = now + Duration::days(1); // Token có hạn 1 ngày

    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        exp: expiration.timestamp() as usize,
        iat: now.timestamp() as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

// Hàm giải mã Token (Dùng cho Guard)
pub fn verify_jwt(token: &str) -> Result<Claims, Error> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set in .env");
    
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;
    
    Ok(token_data.claims)
}