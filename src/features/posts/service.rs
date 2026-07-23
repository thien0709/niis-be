use std::sync::Arc;
use uuid::Uuid;
use slug::slugify;
use super::models::{Post, CreatePostPayload, UpdatePostPayload};
use super::repository::PostRepository;
use crate::features::auth::Claims;

#[derive(Clone)]
pub struct PostService {
    repo: Arc<dyn PostRepository>,
}

#[derive(Debug)]
pub enum PostError {
    InvalidToken,
    NotFound,
    InternalError,
}

impl PostService {
    pub fn new(repo: Arc<dyn PostRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_post(&self, claims: &Claims, payload: CreatePostPayload) -> Result<Post, PostError> {
        let author_id = Uuid::parse_str(&claims.sub).map_err(|_| PostError::InvalidToken)?;
        let slug = slugify(&payload.title);

        self.repo.create(author_id, &slug, &payload).await.map_err(|e| {
            eprintln!("🔥 Lỗi tạo Post trong DB: {:?}", e);
            PostError::InternalError
        })
    }

    pub async fn get_all_posts(&self) -> Result<Vec<Post>, PostError> {
        self.repo.get_all().await.map_err(|e| {
            eprintln!("🔥 Lỗi lấy danh sách Posts từ DB: {:?}", e);
            PostError::InternalError
        })
    }

    pub async fn get_post_by_slug(&self, slug: &str) -> Result<Post, PostError> {
        match self.repo.get_by_slug(slug).await {
            Ok(Some(post)) => Ok(post),
            Ok(None) => Err(PostError::NotFound),
            Err(e) => {
                eprintln!("🔥 Lỗi lấy Post theo slug từ DB: {:?}", e);
                Err(PostError::InternalError)
            }
        }
    }

    pub async fn get_posts_by_category(&self, category_id: Uuid) -> Result<Vec<Post>, PostError> {
        self.repo.get_by_category(category_id).await.map_err(|e| {
            eprintln!("🔥 Lỗi lấy Posts theo Category từ DB: {:?}", e);
            PostError::InternalError
        })
    }

    pub async fn edit_post(&self, claims: &Claims, post_id: Uuid, payload: UpdatePostPayload) -> Result<Post, PostError> {
        let author_id = Uuid::parse_str(&claims.sub).map_err(|_| PostError::InvalidToken)?;
        let new_slug = payload.title.as_ref().map(|t| slugify(t));

        match self.repo.update(post_id, author_id, &payload, new_slug).await {
            Ok(Some(post)) => Ok(post),
            Ok(None) => Err(PostError::NotFound),
            Err(e) => {
                eprintln!("🔥 Lỗi cập nhật Post trong DB: {:?}", e);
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
                eprintln!("🔥 Lỗi xóa Post trong DB: {:?}", e);
                Err(PostError::InternalError)
            }
        }
    }
}