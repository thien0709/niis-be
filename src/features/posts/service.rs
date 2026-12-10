use std::sync::Arc;
use uuid::Uuid;
use slug::slugify;
use super::models::{CreatePostPayload, Post, PostSummary, UpdatePostPayload};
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

    pub async fn get_all_posts(&self, pagination: &PaginationQuery) -> Result<PaginatedResponse<PostSummary>, PostError> {
        let (page, limit, sql_limit, sql_offset) = pagination.normalized();
        let (posts, total) = self.repo.get_all(sql_limit, sql_offset).await.map_err(|e| {
            tracing::error!("Failed to fetch posts from DB: {:?}", e);
            PostError::InternalError
        })?;

        Ok(PaginatedResponse::new(posts, total, page, limit))
    }

    pub async fn get_my_posts(
        &self,
        claims: &Claims,
        pagination: &PaginationQuery,
    ) -> Result<PaginatedResponse<PostSummary>, PostError> {
        let author_id = Uuid::parse_str(&claims.sub).map_err(|_| PostError::InvalidToken)?;
        let (page, limit, sql_limit, sql_offset) = pagination.normalized();
        let (posts, total) = self
            .repo
            .get_by_author(author_id, sql_limit, sql_offset)
            .await
            .map_err(|e| {
                tracing::error!("Failed to fetch author's posts from DB: {:?}", e);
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
    ) -> Result<PaginatedResponse<PostSummary>, PostError> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use crate::features::auth::models::Role;

    struct MockPostRepo {
        create_err: Option<fn() -> RepositoryError>,
    }

    #[async_trait]
    impl PostRepository for MockPostRepo {
        async fn create(&self, author_id: Uuid, slug: &str, payload: &CreatePostPayload) -> Result<Post, RepositoryError> {
            if let Some(err_fn) = self.create_err {
                return Err(err_fn());
            }
            Ok(Post {
                id: Uuid::new_v4(),
                author_id,
                category_id: payload.category_id,
                title: payload.title.clone(),
                slug: slug.to_string(),
                content_markdown: payload.content_markdown.clone(),
                cover_image_url: payload.cover_image_url.clone(),
                published: Some(false),
                created_at: None,
                updated_at: None,
                like_count: Some(0),
                comment_count: Some(0),
                save_count: Some(0),
                author_name: "Tester".to_string(),
            })
        }

        async fn get_all(&self, _limit: i64, _offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
            Ok((vec![], 25))
        }

        async fn get_by_author(&self, _author_id: Uuid, _limit: i64, _offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
            Ok((vec![], 0))
        }

        async fn get_by_slug(&self, _slug: &str) -> Result<Option<Post>, RepositoryError> {
            Ok(None)
        }

        async fn get_by_category(&self, _category_id: Uuid, _limit: i64, _offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
            Ok((vec![], 0))
        }

        async fn update(&self, _post_id: Uuid, _author_id: Uuid, _payload: &UpdatePostPayload, _new_slug: Option<String>) -> Result<Option<Post>, RepositoryError> {
            Ok(None)
        }

        async fn delete(&self, _post_id: Uuid, _author_id: Uuid) -> Result<u64, RepositoryError> {
            Ok(0)
        }
    }

    fn sample_claims() -> Claims {
        Claims {
            sub: Uuid::new_v4().to_string(),
            role: Role::User,
            exp: 9999999999,
            iat: 0,
        }
    }

    #[tokio::test]
    async fn create_post_rejects_empty_title() {
        let service = PostService::new(Arc::new(MockPostRepo { create_err: None }));
        let payload = CreatePostPayload {
            title: "   ".to_string(),
            content_markdown: "Hello".to_string(),
            cover_image_url: None,
            category_id: None,
        };
        let result = service.create_post(&sample_claims(), payload).await;
        assert!(matches!(result, Err(PostError::ValidationError(_))));
    }

    #[tokio::test]
    async fn create_post_maps_duplicate_slug() {
        let service = PostService::new(Arc::new(MockPostRepo {
            create_err: Some(|| RepositoryError::DuplicateRecord),
        }));
        let payload = CreatePostPayload {
            title: "Test Post".to_string(),
            content_markdown: "Content".to_string(),
            cover_image_url: None,
            category_id: None,
        };
        let result = service.create_post(&sample_claims(), payload).await;
        assert!(matches!(result, Err(PostError::DuplicateSlug)));
    }

    #[tokio::test]
    async fn create_post_maps_invalid_category() {
        let service = PostService::new(Arc::new(MockPostRepo {
            create_err: Some(|| RepositoryError::ForeignKeyViolation(Some("posts_category_id_fkey".to_string()))),
        }));
        let payload = CreatePostPayload {
            title: "Test Post".to_string(),
            content_markdown: "Content".to_string(),
            cover_image_url: None,
            category_id: Some(Uuid::new_v4()),
        };
        let result = service.create_post(&sample_claims(), payload).await;
        assert!(matches!(result, Err(PostError::InvalidCategory)));
    }

    #[tokio::test]
    async fn get_all_posts_calculates_pagination() {
        let service = PostService::new(Arc::new(MockPostRepo { create_err: None }));
        let query = PaginationQuery { page: Some(2), limit: Some(10) };
        let res = service.get_all_posts(&query).await.unwrap();
        assert_eq!(res.page, 2);
        assert_eq!(res.limit, 10);
        assert_eq!(res.total, 25);
        assert_eq!(res.total_pages, 3);
    }
}