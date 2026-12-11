use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")] 
pub enum Role {
    Admin,
    User,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub role: Role,
    pub exp: usize,
    pub iat: usize,
}

#[derive(Debug, Deserialize)]
pub struct RegisterPayload {
    pub username: String,
    pub display_name: Option<String>,
    pub password: String,
    pub confirm_password: String,
}

impl RegisterPayload {
    pub fn validate(&self) -> Result<(), String> {
        let username = self.username.trim();
        if username.len() < 3 || username.len() > 50 {
            return Err("Username must be between 3 and 50 characters".to_string());
        }
        if self.password.len() < 6 || self.password.len() > 128 {
            return Err("Password must be between 6 and 128 characters".to_string());
        }
        if let Some(ref display_name) = self.display_name {
            if display_name.trim().len() > 100 {
                return Err("Display name must not exceed 100 characters".to_string());
            }
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
}

impl LoginPayload {
    pub fn validate(&self) -> Result<(), String> {
        if self.username.trim().is_empty() {
            return Err("Username is required".to_string());
        }
        if self.password.is_empty() {
            return Err("Password is required".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub role: Role,
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProfilePayload {
    pub display_name: Option<String>,
    pub bio: Option<String>,
    pub avatar_url: Option<String>,
}

impl UpdateProfilePayload {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(ref display_name) = self.display_name {
            if display_name.trim().len() > 100 {
                return Err("Display name must not exceed 100 characters".to_string());
            }
        }
        if let Some(ref bio) = self.bio {
            if bio.trim().len() > 500 {
                return Err("Bio must not exceed 500 characters".to_string());
            }
        }
        if let Some(ref avatar_url) = self.avatar_url {
            let trimmed = avatar_url.trim();
            if !trimmed.is_empty()
                && (trimmed.len() > 2048
                    || (!trimmed.starts_with("https://") && !trimmed.starts_with("http://")))
            {
                return Err("Invalid avatar URL".to_string());
            }
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct PublicUserProfile {
    pub id: String,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub role: Role,
    pub created_at: Option<DateTime<Utc>>,
    pub post_count: i64,
    pub total_likes: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserInfo,
}