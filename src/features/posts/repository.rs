use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;
use crate::core::error::RepositoryError;
use super::models::{CreatePostPayload, Post, PostSummary, UpdatePostPayload};

#[async_trait]
pub trait PostRepository: Send + Sync {
    async fn create(&self, author_id: Uuid, slug: &str, payload: &CreatePostPayload) -> Result<Post, RepositoryError>;
    async fn get_all(&self, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError>;
    async fn get_by_author(&self, author_id: Uuid, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError>;
    async fn get_by_slug(&self, slug: &str) -> Result<Option<Post>, RepositoryError>;
    async fn get_by_category(&self, category_id: Uuid, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError>;
    async fn update(&self, post_id: Uuid, author_id: Uuid, payload: &UpdatePostPayload, new_slug: Option<String>) -> Result<Option<Post>, RepositoryError>;
    async fn delete(&self, post_id: Uuid, author_id: Uuid) -> Result<u64, RepositoryError>;
}

pub struct PostgresPostRepository {
    pub pool: PgPool,
}

#[async_trait]
impl PostRepository for PostgresPostRepository {
    async fn create(&self, author_id: Uuid, slug: &str, payload: &CreatePostPayload) -> Result<Post, RepositoryError> {
        let post = sqlx::query_as!(
            Post,
            r#"
            WITH inserted AS (
                INSERT INTO posts (author_id, category_id, title, slug, content_markdown, cover_image_url, published)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                RETURNING *
            )
            SELECT i.id, i.author_id, i.category_id, i.title, i.slug, i.content_markdown,
                    i.cover_image_url, i.published, i.created_at, i.updated_at,
                    i.like_count, i.comment_count, i.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!"
            FROM inserted i 
            LEFT JOIN users u ON i.author_id = u.id
            "#,
            author_id, payload.category_id, payload.title, slug, payload.content_markdown, payload.cover_image_url, false
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(post)
    }

    async fn get_all(&self, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
        let total = sqlx::query_scalar!(
            r#"SELECT COUNT(*) as "count!" FROM posts WHERE published = true"#
        )
        .fetch_one(&self.pool)
        .await?;

        let posts = sqlx::query_as!(
            PostSummary,
            r#"
            SELECT p.id, p.author_id, p.category_id, p.title, p.slug,
                    p.cover_image_url, p.published, p.created_at, p.updated_at,
                    p.like_count, p.comment_count, p.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!"
            FROM posts p 
            LEFT JOIN users u ON p.author_id = u.id 
            WHERE p.published = true
            ORDER BY p.created_at DESC
            LIMIT $1 OFFSET $2
            "#,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok((posts, total))
    }

    async fn get_by_author(&self, author_id: Uuid, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
        let total = sqlx::query_scalar!(
            r#"SELECT COUNT(*) as "count!" FROM posts WHERE author_id = $1"#,
            author_id
        )
        .fetch_one(&self.pool)
        .await?;

        let posts = sqlx::query_as!(
            PostSummary,
            r#"
            SELECT p.id, p.author_id, p.category_id, p.title, p.slug,
                    p.cover_image_url, p.published, p.created_at, p.updated_at,
                    p.like_count, p.comment_count, p.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!"
            FROM posts p
            LEFT JOIN users u ON p.author_id = u.id
            WHERE p.author_id = $1
            ORDER BY p.updated_at DESC, p.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            author_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok((posts, total))
    }

    async fn get_by_slug(&self, slug: &str) -> Result<Option<Post>, RepositoryError> {
        let post = sqlx::query_as!(
            Post,
            r#"
            SELECT p.id, p.author_id, p.category_id, p.title, p.slug, p.content_markdown,
                    p.cover_image_url, p.published, p.created_at, p.updated_at,
                    p.like_count, p.comment_count, p.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!"
            FROM posts p 
            LEFT JOIN users u ON p.author_id = u.id 
            WHERE p.slug = $1 AND p.published = true
            "#,
            slug
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(post)
    }

    async fn get_by_category(&self, category_id: Uuid, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
        let total = sqlx::query_scalar!(
            r#"SELECT COUNT(*) as "count!" FROM posts WHERE category_id = $1 AND published = true"#,
            category_id
        )
        .fetch_one(&self.pool)
        .await?;

        let posts = sqlx::query_as!(
            PostSummary,
            r#"
            SELECT p.id, p.author_id, p.category_id, p.title, p.slug,
                    p.cover_image_url, p.published, p.created_at, p.updated_at,
                    p.like_count, p.comment_count, p.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!"
            FROM posts p 
            LEFT JOIN users u ON p.author_id = u.id 
            WHERE p.category_id = $1 AND p.published = true
            ORDER BY p.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            category_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok((posts, total))
    }

    async fn update(&self, post_id: Uuid, author_id: Uuid, payload: &UpdatePostPayload, new_slug: Option<String>) -> Result<Option<Post>, RepositoryError> {
        let post = sqlx::query_as!(
            Post,
            r#"
            WITH updated AS (
                UPDATE posts 
                SET category_id = COALESCE($1, category_id),
                    title = COALESCE($2, title),
                    slug = COALESCE($3, slug),
                    content_markdown = COALESCE($4, content_markdown),
                    cover_image_url = COALESCE($5, cover_image_url),
                    published = COALESCE($6, published),
                    updated_at = NOW()
                WHERE id = $7 AND author_id = $8 
                RETURNING *
            )
            SELECT up.id, up.author_id, up.category_id, up.title, up.slug, up.content_markdown,
                    up.cover_image_url, up.published, up.created_at, up.updated_at,
                    up.like_count, up.comment_count, up.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!"
            FROM updated up 
            LEFT JOIN users u ON up.author_id = u.id
            "#,
            payload.category_id, payload.title, new_slug, payload.content_markdown, payload.cover_image_url, payload.published, post_id, author_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(post)
    }

    async fn delete(&self, post_id: Uuid, author_id: Uuid) -> Result<u64, RepositoryError> {
        let result = sqlx::query!("DELETE FROM posts WHERE id = $1 AND author_id = $2", post_id, author_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected())
    }
}