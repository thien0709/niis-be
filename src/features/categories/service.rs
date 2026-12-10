use std::sync::Arc;
use uuid::Uuid;
use slug::slugify;
use super::models::{Category, CreateCategoryPayload, UpdateCategoryPayload};
use super::repository::CategoryRepository;
use crate::core::error::RepositoryError;
use crate::features::auth::Claims;
use super::error::CategoryError;
use crate::features::auth::models::Role;

#[derive(Clone)]
pub struct CategoryService {
    repo: Arc<dyn CategoryRepository>,
}


impl CategoryService {
    pub fn new(repo: Arc<dyn CategoryRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_category(&self, claims: &Claims, mut payload: CreateCategoryPayload) -> Result<Category, CategoryError> {
        // Chỉ admin mới có quyền tạo category
        if claims.role != Role::Admin { 
            return Err(CategoryError::Forbidden); 
        }

        payload.validate().map_err(CategoryError::ValidationError)?;
        payload.name = payload.name.trim().to_string();

        let slug = slugify(&payload.name);
        
        self.repo.create(&payload, &slug).await.map_err(|e| match e {
            RepositoryError::DuplicateRecord => CategoryError::AlreadyExists,
            other => {
                tracing::error!("Failed to create category in DB: {:?}", other);
                CategoryError::InternalError
            }
        })
    }

    pub async fn get_categories(&self) -> Result<Vec<Category>, CategoryError> {
        self.repo.get_all().await.map_err(|e| {
            tracing::error!("Failed to fetch categories from DB: {:?}", e);
            CategoryError::InternalError
        })
    }

    pub async fn update_category(&self, claims: &Claims, id: Uuid, mut payload: UpdateCategoryPayload) -> Result<Category, CategoryError> {
        // Chỉ admin mới có quyền sửa category
        if claims.role != Role::Admin { 
            return Err(CategoryError::Forbidden); 
        }

        payload.validate().map_err(CategoryError::ValidationError)?;
        payload.name = payload.name.map(|n| n.trim().to_string());

        let new_slug = payload.name.as_ref().map(|n| slugify(n));

        match self.repo.update(id, &payload, new_slug.as_ref()).await {
            Ok(Some(cat)) => Ok(cat),
            Ok(None) => Err(CategoryError::NotFound),
            Err(RepositoryError::DuplicateRecord) => Err(CategoryError::AlreadyExists),
            Err(e) => {
                tracing::error!("Failed to update category in DB: {:?}", e);
                Err(CategoryError::InternalError)
            }
        }
    }

    pub async fn delete_category(&self, claims: &Claims, id: Uuid) -> Result<(), CategoryError> {
        // Chỉ admin mới có quyền xóa category
        if claims.role != Role::Admin { 
            return Err(CategoryError::Forbidden); 
        }

        match self.repo.delete(id).await {
            Ok(0) => Err(CategoryError::NotFound),
            Ok(_) => Ok(()),
            Err(e) => {
                tracing::error!("Failed to delete category in DB: {:?}", e);
                Err(CategoryError::InternalError)
            }
        }
    }
}