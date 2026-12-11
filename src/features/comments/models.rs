use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const MAX_COMMENT_LENGTH: usize = 5000;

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
    pub author_name: String,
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
    pub content: String,
    pub parent_id: Option<Uuid>,
}

impl CreateCommentPayload {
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
