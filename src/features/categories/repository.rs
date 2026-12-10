use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;
use crate::core::error::RepositoryError;
use super::models::{Category, CreateCategoryPayload, UpdateCategoryPayload};

#[async_trait]
pub trait CategoryRepository: Send + Sync {
    async fn create(&self, payload: &CreateCategoryPayload, slug: &str) -> Result<Category, RepositoryError>;
    async fn get_all(&self) -> Result<Vec<Category>, RepositoryError>;
    async fn update(&self, id: Uuid, payload: &UpdateCategoryPayload, new_slug: Option<&String>) -> Result<Option<Category>, RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<u64, RepositoryError>;
}

pub struct PostgresCategoryRepository {
    pub pool: PgPool,
}

#[async_trait]
impl CategoryRepository for PostgresCategoryRepository {
    async fn create(&self, payload: &CreateCategoryPayload, slug: &str) -> Result<Category, RepositoryError> {
        let category = sqlx::query_as!(
            Category,
            r#"
            INSERT INTO categories (name, slug, description) 
            VALUES ($1, $2, $3)
            RETURNING id, name, slug, description, created_at
            "#,
            payload.name, slug, payload.description
        )
        .fetch_one(&self.pool)
        .await?; // Dùng dấu ? tự động chuyển sqlx::Error thành RepositoryError

        Ok(category)
    }

    async fn get_all(&self) -> Result<Vec<Category>, RepositoryError> {
        let categories = sqlx::query_as!(
            Category,
            "SELECT id, name, slug, description, created_at FROM categories ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(categories)
    }

    async fn update(&self, id: Uuid, payload: &UpdateCategoryPayload, new_slug: Option<&String>) -> Result<Option<Category>, RepositoryError> {
        let category = sqlx::query_as!(
            Category,
            r#"
            UPDATE categories 
            SET name = COALESCE($1, name), 
                slug = COALESCE($2, slug), 
                description = COALESCE($3, description)
            WHERE id = $4
            RETURNING id, name, slug, description, created_at
            "#,
            payload.name, new_slug, payload.description, id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(category)
    }

    async fn delete(&self, id: Uuid) -> Result<u64, RepositoryError> {
        let result = sqlx::query!("DELETE FROM categories WHERE id = $1", id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected())
    }
}