use std::sync::Arc;
use uuid::Uuid;
use slug::slugify;
use super::models::{Category, CreateCategoryPayload, UpdateCategoryPayload};
use super::repository::CategoryRepository;
use crate::features::auth::Claims;

#[derive(Clone)]
pub struct CategoryService {
    repo: Arc<dyn CategoryRepository>,
}

#[derive(Debug)]
pub enum CategoryError {
    Forbidden,
    NotFound,
    InternalError,
}

impl CategoryService {
    pub fn new(repo: Arc<dyn CategoryRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_category(&self, claims: &Claims, payload: CreateCategoryPayload) -> Result<Category, CategoryError> {
        // Chỉ admin mới có quyền tạo category
        if claims.role != "admin" { 
            return Err(CategoryError::Forbidden); 
        }

        let slug = slugify(&payload.name);
        
        self.repo.create(&payload, &slug).await.map_err(|e| {
            eprintln!("🔥 Lỗi tạo Category trong DB: {:?}", e);
            CategoryError::InternalError
        })
    }

    pub async fn get_categories(&self) -> Result<Vec<Category>, CategoryError> {
        self.repo.get_all().await.map_err(|e| {
            eprintln!("🔥 Lỗi lấy danh sách Category từ DB: {:?}", e);
            CategoryError::InternalError
        })
    }

    pub async fn update_category(&self, claims: &Claims, id: Uuid, payload: UpdateCategoryPayload) -> Result<Category, CategoryError> {
        // Chỉ admin mới có quyền sửa category
        if claims.role != "admin" { 
            return Err(CategoryError::Forbidden); 
        }

        let new_slug = payload.name.as_ref().map(|n| slugify(n));

        match self.repo.update(id, &payload, new_slug.as_ref()).await {
            Ok(Some(cat)) => Ok(cat),
            Ok(None) => Err(CategoryError::NotFound),
            Err(e) => {
                eprintln!("🔥 Lỗi cập nhật Category trong DB: {:?}", e);
                Err(CategoryError::InternalError)
            }
        }
    }

    pub async fn delete_category(&self, claims: &Claims, id: Uuid) -> Result<(), CategoryError> {
        // Chỉ admin mới có quyền xóa category
        if claims.role != "admin" { 
            return Err(CategoryError::Forbidden); 
        }

        match self.repo.delete(id).await {
            Ok(0) => Err(CategoryError::NotFound),
            Ok(_) => Ok(()),
            Err(e) => {
                eprintln!("🔥 Lỗi xóa Category trong DB: {:?}", e);
                Err(CategoryError::InternalError)
            }
        }
    }
}