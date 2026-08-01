use std::sync::Arc;
use bcrypt::{DEFAULT_COST, hash, verify};

use super::repository::AuthRepository;
use super::models::{AuthResponse, LoginPayload, RegisterPayload, UserInfo};
use super::jwt;

#[derive(Clone)]
pub struct AuthService {
    repo: Arc<dyn AuthRepository>,
}

#[derive(Debug)]
pub enum AuthError {
    InvalidCredentials,
    UserBlocked,
    UserExists,
    PasswordMismatch, 
    InternalError,
}

impl AuthService {
    pub fn new(repo: Arc<dyn AuthRepository>) -> Self {
        Self { repo }
    }

    pub async fn register(&self, payload: RegisterPayload) -> Result<AuthResponse, AuthError> {
        // 1. Kiểm tra mật khẩu nhập lại có trùng khớp không
        if payload.password != payload.confirm_password {
            return Err(AuthError::PasswordMismatch);
        }

        // 2. Mã hóa mật khẩu bằng bcrypt
        let hashed_password = hash(&payload.password, DEFAULT_COST)
            .map_err(|_| AuthError::InternalError)?;

        // 3. Gọi repository lưu user và thông tin đăng nhập vào Database
        let user_record = self.repo
            .create_user(
                &payload.username, 
                payload.display_name.as_deref(), 
                &hashed_password
            )
            .await
            .map_err(|e| {
                eprintln!("🔥 LỖI TỪ REPOSITORY TRẢ VỀ SERVICE: {:?}", e);
                AuthError::UserExists
            })?;

        // 4. Tạo JWT Token
        let token = jwt::create_jwt(&user_record.id.to_string(), &user_record.role)
            .map_err(|_| AuthError::InternalError)?;

        // 5. Trả về AuthResponse
        Ok(AuthResponse {
            token,
            user: UserInfo {
                id: user_record.id.to_string(),
                username: payload.username,
                display_name: user_record.display_name,
                role: user_record.role,
                status: user_record.status,
            },
        })
    }

    pub async fn login(&self, payload: LoginPayload) -> Result<AuthResponse, AuthError> {
        // 1. Tìm user theo username
        let user_opt = self.repo
            .get_user_by_username(&payload.username)
            .await
            .map_err(|_| AuthError::InternalError)?;

        let user = match user_opt {
            Some(u) => u,
            None => return Err(AuthError::InvalidCredentials),
        };

        // 2. Kiểm tra xem tài khoản có bị khóa không
        if user.status == "blocked" {
            return Err(AuthError::UserBlocked);
        }

        // 3. Kiểm tra tính hợp lệ của mật khẩu
        let hash_in_db = user.password_hash.unwrap_or_default();
        let is_valid = verify(&payload.password, &hash_in_db).unwrap_or(false);

        if !is_valid {
            return Err(AuthError::InvalidCredentials);
        }

        // 4. Tạo JWT Token
        let token = jwt::create_jwt(&user.id.to_string(), &user.role)
            .map_err(|_| AuthError::InternalError)?;

        // 5. Trả về AuthResponse kèm tên hiển thị
        Ok(AuthResponse {
            token,
            user: UserInfo {
                id: user.id.to_string(),
                username: payload.username,
                display_name: user.display_name,
                role: user.role,
                status: user.status,
            },
        })
    }
}