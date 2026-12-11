use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Post {
    pub id: Uuid,
    pub author_id: Uuid,
    pub category_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub content_markdown: String,
    pub cover_image_url: Option<String>,
    pub published: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub like_count: Option<i32>,
    pub comment_count: Option<i32>,
    pub save_count: Option<i32>,
    pub author_name: String,
    pub author_username: String,
    pub is_liked: bool,
    pub is_saved: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct PostSummary {
    pub id: Uuid,
    pub author_id: Uuid,
    pub category_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub cover_image_url: Option<String>,
    pub published: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub like_count: Option<i32>,
    pub comment_count: Option<i32>,
    pub save_count: Option<i32>,
    pub author_name: String,
    pub author_username: String,
    pub is_liked: bool,
    pub is_saved: bool,
}

#[derive(Debug, Serialize)]
pub struct LikeResponse {
    pub post_id: Uuid,
    pub liked: bool,
    pub like_count: i32,
}

#[derive(Debug, Serialize)]
pub struct SaveResponse {
    pub post_id: Uuid,
    pub saved: bool,
    pub save_count: i32,
}

#[derive(Debug, Deserialize)]
pub struct CreatePostPayload {
    pub title: String,
    pub content_markdown: String,
    pub cover_image_url: Option<String>,
    pub category_id: Option<Uuid>,
}

impl CreatePostPayload {
    pub fn validate(&self) -> Result<(), String> {
        let title = self.title.trim();
        if title.is_empty() || title.len() > 255 {
            return Err("Title must be between 1 and 255 characters".to_string());
        }
        if self.content_markdown.trim().is_empty() {
            return Err("Content is required".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdatePostPayload {
    pub title: Option<String>,
    pub content_markdown: Option<String>,
    pub category_id: Option<Uuid>,
    pub cover_image_url: Option<String>,
    pub published: Option<bool>,
}

impl UpdatePostPayload {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(ref title) = self.title {
            let trimmed = title.trim();
            if trimmed.is_empty() || trimmed.len() > 255 {
                return Err("Title must be between 1 and 255 characters".to_string());
            }
        }
        if let Some(ref content) = self.content_markdown {
            if content.trim().is_empty() {
                return Err("Content cannot be empty".to_string());
            }
        }
        Ok(())
    }
}