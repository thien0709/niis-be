use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const MAX_COMMENT_LENGTH: usize = 5000;
const MAX_IMAGE_URL_LENGTH: usize = 2048;

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Comment {
    pub id: Uuid,
    pub post_id: Option<Uuid>,
    pub author_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    pub root_id: Option<Uuid>,
    pub depth: i32,
    pub reply_count: i32,
    pub is_deleted: bool,
    pub content: String,
    pub image_url: Option<String>,
    pub author_name: String,
    pub author_username: String,
    pub author_avatar_url: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub struct CommentParentInfo {
    pub id: Uuid,
    pub post_id: Option<Uuid>,
    pub root_id: Option<Uuid>,
    pub depth: i32,
    pub is_deleted: bool,
}

#[derive(Debug, Clone)]
pub struct CommentDeleteInfo {
    pub author_id: Option<Uuid>,
    pub reply_count: i32,
    pub is_deleted: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateCommentPayload {
    #[serde(default)]
    pub content: String,
    pub parent_id: Option<Uuid>,
    pub image_url: Option<String>,
}

impl CreateCommentPayload {
    pub fn validate(&self) -> Result<(), String> {
        let content = self.content.trim();
        let image_url = self
            .image_url
            .as_deref()
            .map(str::trim)
            .filter(|u| !u.is_empty());

        if content.is_empty() && image_url.is_none() {
            return Err("Comment must have content or an image".to_string());
        }
        if content.len() > MAX_COMMENT_LENGTH {
            return Err(format!(
                "Comment content must not exceed {} characters",
                MAX_COMMENT_LENGTH
            ));
        }
        if let Some(url) = image_url {
            if url.len() > MAX_IMAGE_URL_LENGTH
                || (!url.starts_with("https://") && !url.starts_with("http://"))
            {
                return Err("Invalid image URL".to_string());
            }
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateCommentPayload {
    pub content: String,
}

impl UpdateCommentPayload {
    pub fn validate(&self) -> Result<(), String> {
        let content = self.content.trim();
        if content.is_empty() || content.len() > MAX_COMMENT_LENGTH {
            return Err(format!(
                "Comment content must be between 1 and {} characters",
                MAX_COMMENT_LENGTH
            ));
        }
        Ok(())
    }
}
