use std::sync::Arc;
use uuid::Uuid;

use crate::core::error::RepositoryError;
use crate::core::pagination::{PaginatedResponse, PaginationQuery};
use crate::features::auth::{Claims, models::Role};
use super::error::CommentError;
use super::models::{Comment, CreateCommentPayload, UpdateCommentPayload};
use super::repository::CommentRepository;

#[derive(Clone)]
pub struct CommentService {
    repo: Arc<dyn CommentRepository>,
}

impl CommentService {
    pub fn new(repo: Arc<dyn CommentRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_comment(
        &self,
        claims: &Claims,
        post_id: Uuid,
        payload: CreateCommentPayload,
    ) -> Result<Comment, CommentError> {
        payload.validate().map_err(CommentError::ValidationError)?;
        let author_id = Uuid::parse_str(&claims.sub).map_err(|_| CommentError::InvalidToken)?;

        let post_exists = self.repo.post_exists_published(post_id).await.map_err(|e| {
            tracing::error!("Failed to check post existence: {:?}", e);
            CommentError::InternalError
        })?;

        if !post_exists {
            return Err(CommentError::PostNotFound);
        }

        let (root_id, depth) = match payload.parent_id {
            Some(parent_id) => {
                let parent = self.repo.get_parent_info(parent_id).await.map_err(|e| {
                    tracing::error!("Failed to fetch parent comment: {:?}", e);
                    CommentError::InternalError
                })?;

                let parent = parent.ok_or_else(|| {
                    CommentError::InvalidParent("Parent comment does not exist".to_string())
                })?;

                if parent.post_id != Some(post_id) {
                    return Err(CommentError::InvalidParent(
                        "Parent comment does not belong to this post".to_string(),
                    ));
                }

                if parent.is_deleted {
                    return Err(CommentError::InvalidParent(
                        "Cannot reply to a deleted comment".to_string(),
                    ));
                }

                let computed_root = parent.root_id.unwrap_or(parent.id);
                (Some(computed_root), parent.depth + 1)
            }
            None => (None, 0),
        };

        let content = payload.content.trim();
        let image_url = payload
            .image_url
            .as_deref()
            .map(str::trim)
            .filter(|u| !u.is_empty());

        self.repo
            .create(
                post_id,
                author_id,
                payload.parent_id,
                root_id,
                depth,
                content,
                image_url,
            )
            .await
            .map_err(|e| match e {
                RepositoryError::ForeignKeyViolation(_) => CommentError::InvalidToken,
                other => {
                    tracing::error!("Failed to create comment in DB: {:?}", other);
                    CommentError::InternalError
                }
            })
    }

    pub async fn get_post_comments(
        &self,
        post_id: Uuid,
        pagination: &PaginationQuery,
    ) -> Result<PaginatedResponse<Comment>, CommentError> {
        let post_exists = self.repo.post_exists_published(post_id).await.map_err(|e| {
            tracing::error!("Failed to check post existence: {:?}", e);
            CommentError::InternalError
        })?;

        if !post_exists {
            return Err(CommentError::PostNotFound);
        }

        let (page, limit, sql_limit, sql_offset) = pagination.normalized();
        let (comments, total) = self
            .repo
            .get_root_by_post(post_id, sql_limit, sql_offset)
            .await
            .map_err(|e| {
                tracing::error!("Failed to fetch root comments from DB: {:?}", e);
                CommentError::InternalError
            })?;

        Ok(PaginatedResponse::new(comments, total, page, limit))
    }

    pub async fn get_comment_replies(
        &self,
        comment_id: Uuid,
        pagination: &PaginationQuery,
    ) -> Result<PaginatedResponse<Comment>, CommentError> {
        let parent_exists = self.repo.get_parent_info(comment_id).await.map_err(|e| {
            tracing::error!("Failed to check comment existence: {:?}", e);
            CommentError::InternalError
        })?;

        if parent_exists.is_none() {
            return Err(CommentError::NotFound);
        }

        let (page, limit, sql_limit, sql_offset) = pagination.normalized();
        let (replies, total) = self
            .repo
            .get_replies(comment_id, sql_limit, sql_offset)
            .await
            .map_err(|e| {
                tracing::error!("Failed to fetch comment replies from DB: {:?}", e);
                CommentError::InternalError
            })?;

        Ok(PaginatedResponse::new(replies, total, page, limit))
    }

    pub async fn update_comment(
        &self,
        claims: &Claims,
        comment_id: Uuid,
        payload: UpdateCommentPayload,
    ) -> Result<Comment, CommentError> {
        payload.validate().map_err(CommentError::ValidationError)?;
        let author_id = Uuid::parse_str(&claims.sub).map_err(|_| CommentError::InvalidToken)?;

        let content = payload.content.trim();
        match self.repo.update(comment_id, author_id, content).await {
            Ok(Some(comment)) => Ok(comment),
            Ok(None) => Err(CommentError::NotFound),
            Err(e) => {
                tracing::error!("Failed to update comment in DB: {:?}", e);
                Err(CommentError::InternalError)
            }
        }
    }

    pub async fn delete_comment(&self, claims: &Claims, comment_id: Uuid) -> Result<(), CommentError> {
        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| CommentError::InvalidToken)?;

        let info = self
            .repo
            .get_delete_info(comment_id)
            .await
            .map_err(|e| {
                tracing::error!("Failed to fetch comment delete info: {:?}", e);
                CommentError::InternalError
            })?
            .ok_or(CommentError::NotFound)?;

        if info.is_deleted {
            return Err(CommentError::NotFound);
        }

        let is_owner = info.author_id == Some(user_id);
        let is_admin = claims.role == Role::Admin;
        if !is_owner && !is_admin {
            return Err(CommentError::Forbidden);
        }

        // Reddit-style: soft-delete if comment has replies to preserve the thread; hard-delete leaf comments
        let res = if info.reply_count > 0 {
            self.repo.soft_delete(comment_id).await
        } else {
            self.repo.hard_delete(comment_id).await
        };

        res.map_err(|e| {
            tracing::error!("Failed to delete comment in DB: {:?}", e);
            CommentError::InternalError
        })?;

        Ok(())
    }
}
