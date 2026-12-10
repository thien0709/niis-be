use std::sync::Arc;
use uuid::Uuid;
use slug::slugify;
use super::models::{Post, CreatePostPayload, UpdatePostPayload};
use super::repository::PostRepository;
use crate::core::error::RepositoryError;
use crate::core::pagination::{PaginatedResponse, PaginationQuery};
use crate::features::auth::Claims;
use super::error::PostError;

#[derive(Clone)]
pub struct PostService {
    repo: Arc<dyn PostRepository>,
}

impl PostService {
    pub fn new(repo: Arc<dyn PostRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_post(&self, claims: &Claims, mut payload: CreatePostPayload) -> Result<Post, PostError> {
        payload.validate().map_err(PostError::ValidationError)?;
        payload.title = payload.title.trim().to_string();

        let author_id = Uuid::parse_str(&claims.sub).map_err(|_| PostError::InvalidToken)?;
        let slug = slugify(&payload.title);

        self.repo.create(author_id, &slug, &payload).await.map_err(|e| match e {
            RepositoryError::DuplicateRecord => PostError::DuplicateSlug,
            RepositoryError::ForeignKeyViolation(constraint) => {
                if constraint.as_deref().is_some_and(|c| c.contains("author")) {
                    PostError::InvalidToken
                } else {
                    PostError::InvalidCategory
                }
            }
            other => {
                tracing::error!("Failed to create post in DB: {:?}", other);
                PostError::InternalError
            }
        })
    }

    pub async fn get_all_posts(&self, pagination: &PaginationQuery) -> Result<PaginatedResponse<Post>, PostError> {
        let (page, limit, sql_limit, sql_offset) = pagination.normalized();
        let (posts, total) = self.repo.get_all(sql_limit, sql_offset).await.map_err(|e| {
            tracing::error!("Failed to fetch posts from DB: {:?}", e);
            PostError::InternalError
        })?;

        Ok(PaginatedResponse::new(posts, total, page, limit))
    }

    pub async fn get_post_by_slug(&self, slug: &str) -> Result<Post, PostError> {
        match self.repo.get_by_slug(slug).await {
            Ok(Some(post)) => Ok(post),
            Ok(None) => Err(PostError::NotFound),
            Err(e) => {
                tracing::error!("Failed to fetch post by slug from DB: {:?}", e);
                Err(PostError::InternalError)
            }
        }
    }

    pub async fn get_posts_by_category(
        &self,
        category_id: Uuid,
        pagination: &PaginationQuery,
    ) -> Result<PaginatedResponse<Post>, PostError> {
        let (page, limit, sql_limit, sql_offset) = pagination.normalized();
        let (posts, total) = self
            .repo
            .get_by_category(category_id, sql_limit, sql_offset)
            .await
            .map_err(|e| {
                tracing::error!("Failed to fetch posts by category from DB: {:?}", e);
                PostError::InternalError
            })?;

        Ok(PaginatedResponse::new(posts, total, page, limit))
    }

    pub async fn edit_post(&self, claims: &Claims, post_id: Uuid, mut payload: UpdatePostPayload) -> Result<Post, PostError> {
        payload.validate().map_err(PostError::ValidationError)?;
        payload.title = payload.title.map(|t| t.trim().to_string());

        let author_id = Uuid::parse_str(&claims.sub).map_err(|_| PostError::InvalidToken)?;
        let new_slug = payload.title.as_ref().map(|t| slugify(t));

        match self.repo.update(post_id, author_id, &payload, new_slug).await {
            Ok(Some(post)) => Ok(post),
            Ok(None) => Err(PostError::NotFound),
            Err(RepositoryError::DuplicateRecord) => Err(PostError::DuplicateSlug),
            Err(RepositoryError::ForeignKeyViolation(_)) => Err(PostError::InvalidCategory),
            Err(e) => {
                tracing::error!("Failed to update post in DB: {:?}", e);
                Err(PostError::InternalError)
            }
        }
    }

    pub async fn delete_post(&self, claims: &Claims, post_id: Uuid) -> Result<(), PostError> {
        let author_id = Uuid::parse_str(&claims.sub).map_err(|_| PostError::InvalidToken)?;

        match self.repo.delete(post_id, author_id).await {
            Ok(0) => Err(PostError::NotFound),
            Ok(_) => Ok(()),
            Err(e) => {
                tracing::error!("Failed to delete post in DB: {:?}", e);
                Err(PostError::InternalError)
            }
        }
    }
}