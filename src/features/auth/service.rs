use std::sync::Arc;
use uuid::Uuid;
use crate::utils::hash::{hash_password, verify_password};
use crate::core::error::RepositoryError;

use super::repository::AuthRepository;
use super::models::{
    AuthResponse, Claims, LoginPayload, PublicUserProfile, RegisterPayload, Role,
    UpdateProfilePayload, UserInfo,
};
use super::jwt;
use super::error::AuthError;

#[derive(Clone)]
pub struct AuthService {
    repo: Arc<dyn AuthRepository>,
}

impl AuthService {
    pub fn new(repo: Arc<dyn AuthRepository>) -> Self {
        Self { repo }
    }

    pub async fn register(&self, mut payload: RegisterPayload, jwt_secret: &str) -> Result<AuthResponse, AuthError> {
        payload.validate().map_err(AuthError::ValidationError)?;
        payload.username = payload.username.trim().to_string();
        payload.display_name = payload.display_name.map(|d| d.trim().to_string()).filter(|d| !d.is_empty());

        if payload.password != payload.confirm_password {
            return Err(AuthError::PasswordMismatch);
        }

        let hashed_password = hash_password(payload.password.clone())
            .await
            .map_err(|_| AuthError::InternalError)?;

        // BẮT LỖI RÕ RÀNG BẰNG MATCH VÀ BÓC TÁCH BIẾN msg
        let user_record = match self.repo.create_user(&payload.username, payload.display_name.as_deref(), &hashed_password).await {
            Ok(record) => record,
            // Nếu đúng là lỗi trùng lặp dữ liệu -> Báo UserExists (HTTP 409)
            Err(RepositoryError::DuplicateRecord) => return Err(AuthError::UserExists),
            // Bóc tách trực tiếp chuỗi lỗi ra qua biến msg để sử dụng
            Err(RepositoryError::Unknown(msg)) => {
                tracing::error!("Lỗi không xác định từ DB khi đăng ký user: {}", msg);
                return Err(AuthError::InternalError);
            }
            // Các lỗi hạ tầng còn lại (ConnectionFailed, NotFound, v.v.)
            Err(e) => {
                tracing::error!("Lỗi cơ sở dữ liệu khác khi đăng ký user: {:?}", e);
                return Err(AuthError::InternalError);
            }
        };

        let user_role = match user_record.role.as_str() {
            "admin" => Role::Admin,
            _ => Role::User,
        };

        let token = jwt::create_jwt(&user_record.id.to_string(), user_role.clone(), jwt_secret)
            .map_err(|_| AuthError::InternalError)?;

        Ok(AuthResponse {
            token,
            user: UserInfo {
                id: user_record.id.to_string(),
                username: payload.username,
                display_name: user_record.display_name,
                avatar_url: user_record.avatar_url,
                bio: user_record.bio,
                role: user_role,
                status: user_record.status,
            },
        })
    }

    pub async fn login(&self, mut payload: LoginPayload, jwt_secret: &str) -> Result<AuthResponse, AuthError> {
        payload.validate().map_err(AuthError::ValidationError)?;
        payload.username = payload.username.trim().to_string();

        // BẮT LỖI RÕ RÀNG BẰNG MATCH
        let user_opt = match self.repo.get_user_by_username(&payload.username).await {
            Ok(record) => record,
            Err(e) => {
                tracing::error!("Lỗi DB khi lấy thông tin user: {:?}", e);
                return Err(AuthError::InternalError);
            }
        };

        let user = match user_opt {
            Some(u) => u,
            None => return Err(AuthError::InvalidCredentials),
        };

        let user_role = match user.role.as_str() {
            "admin" => Role::Admin,
            _ => Role::User,
        };

        if user.status == "blocked" {
            return Err(AuthError::UserBlocked);
        }

        let hash_in_db = user.password_hash.unwrap_or_default();
        
        let is_valid = verify_password(payload.password.clone(), hash_in_db)
            .await
            .map_err(|_| AuthError::InternalError)?;

        if !is_valid {
            return Err(AuthError::InvalidCredentials);
        }

        let token = jwt::create_jwt(&user.id.to_string(), user_role.clone(), jwt_secret)
            .map_err(|_| AuthError::InternalError)?;

        Ok(AuthResponse {
            token,
            user: UserInfo {
                id: user.id.to_string(),
                username: payload.username,
                display_name: user.display_name,
                avatar_url: user.avatar_url,
                bio: user.bio,
                role: user_role,
                status: user.status,
            },
        })
    }

    pub async fn get_me(&self, claims: &Claims) -> Result<UserInfo, AuthError> {
        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AuthError::InvalidCredentials)?;
        let record = self
            .repo
            .get_user_by_id(user_id)
            .await
            .map_err(|e| {
                tracing::error!("Failed to fetch user profile: {:?}", e);
                AuthError::InternalError
            })?
            .ok_or(AuthError::InvalidCredentials)?;

        let role = match record.role.as_str() {
            "admin" => Role::Admin,
            _ => Role::User,
        };

        Ok(UserInfo {
            id: record.id.to_string(),
            username: record.username,
            display_name: record.display_name,
            avatar_url: record.avatar_url,
            bio: record.bio,
            role,
            status: record.status,
        })
    }

    pub async fn update_me(
        &self,
        claims: &Claims,
        payload: UpdateProfilePayload,
    ) -> Result<UserInfo, AuthError> {
        payload.validate().map_err(AuthError::ValidationError)?;
        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| AuthError::InvalidCredentials)?;

        let display_name = payload.display_name.as_deref().map(str::trim);
        let bio = payload.bio.as_deref().map(str::trim);
        let avatar_url = payload
            .avatar_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let record = self
            .repo
            .update_profile(user_id, display_name, bio, avatar_url)
            .await
            .map_err(|e| {
                tracing::error!("Failed to update user profile: {:?}", e);
                AuthError::InternalError
            })?
            .ok_or(AuthError::InvalidCredentials)?;

        let role = match record.role.as_str() {
            "admin" => Role::Admin,
            _ => Role::User,
        };

        Ok(UserInfo {
            id: record.id.to_string(),
            username: record.username,
            display_name: record.display_name,
            avatar_url: record.avatar_url,
            bio: record.bio,
            role,
            status: record.status,
        })
    }

    pub async fn get_public_profile(&self, username: &str) -> Result<PublicUserProfile, AuthError> {
        let record = self
            .repo
            .get_public_profile_by_username(username.trim())
            .await
            .map_err(|e| {
                tracing::error!("Failed to fetch public user profile: {:?}", e);
                AuthError::InternalError
            })?
            .ok_or(AuthError::UserNotFound)?;

        let role = match record.role.as_str() {
            "admin" => Role::Admin,
            _ => Role::User,
        };

        Ok(PublicUserProfile {
            id: record.id.to_string(),
            username: record.username,
            display_name: record.display_name,
            avatar_url: record.avatar_url,
            bio: record.bio,
            role,
            created_at: record.created_at,
            post_count: record.post_count,
            total_likes: record.total_likes,
        })
    }
}