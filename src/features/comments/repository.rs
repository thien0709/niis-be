use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::core::error::RepositoryError;
use super::models::{Comment, CommentDeleteInfo, CommentParentInfo};

#[async_trait]
pub trait CommentRepository: Send + Sync {
    async fn post_exists_published(&self, post_id: Uuid) -> Result<bool, RepositoryError>;
    async fn get_parent_info(&self, comment_id: Uuid) -> Result<Option<CommentParentInfo>, RepositoryError>;
    async fn get_delete_info(&self, comment_id: Uuid) -> Result<Option<CommentDeleteInfo>, RepositoryError>;
    async fn create(
        &self,
        post_id: Uuid,
        author_id: Uuid,
        parent_id: Option<Uuid>,
        root_id: Option<Uuid>,
        depth: i32,
        content: &str,
        image_url: Option<&str>,
    ) -> Result<Comment, RepositoryError>;
    async fn get_root_by_post(
        &self,
        post_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Comment>, i64), RepositoryError>;
    async fn get_replies(
        &self,
        parent_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Comment>, i64), RepositoryError>;
    async fn update(
        &self,
        comment_id: Uuid,
        author_id: Uuid,
        content: &str,
    ) -> Result<Option<Comment>, RepositoryError>;
    async fn soft_delete(&self, comment_id: Uuid) -> Result<u64, RepositoryError>;
    async fn hard_delete(&self, comment_id: Uuid) -> Result<u64, RepositoryError>;
}

pub struct PostgresCommentRepository {
    pub pool: PgPool,
}

#[async_trait]
impl CommentRepository for PostgresCommentRepository {
    async fn post_exists_published(&self, post_id: Uuid) -> Result<bool, RepositoryError> {
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM posts WHERE id = $1 AND published = true) as "exists!""#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(exists)
    }

    async fn get_parent_info(&self, comment_id: Uuid) -> Result<Option<CommentParentInfo>, RepositoryError> {
        let info = sqlx::query_as!(
            CommentParentInfo,
            r#"
            SELECT id, post_id, root_id, depth, is_deleted
            FROM comments
            WHERE id = $1
            "#,
            comment_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(info)
    }

    async fn get_delete_info(&self, comment_id: Uuid) -> Result<Option<CommentDeleteInfo>, RepositoryError> {
        let info = sqlx::query_as!(
            CommentDeleteInfo,
            r#"
            SELECT author_id, reply_count, is_deleted
            FROM comments
            WHERE id = $1
            "#,
            comment_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(info)
    }

    async fn create(
        &self,
        post_id: Uuid,
        author_id: Uuid,
        parent_id: Option<Uuid>,
        root_id: Option<Uuid>,
        depth: i32,
        content: &str,
        image_url: Option<&str>,
    ) -> Result<Comment, RepositoryError> {
        let comment = sqlx::query_as!(
            Comment,
            r#"
            WITH inserted AS (
                INSERT INTO comments (post_id, author_id, parent_id, root_id, depth, content, image_url)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                RETURNING *
            )
            SELECT i.id, i.post_id, i.author_id, i.parent_id, i.root_id,
                   i.depth, i.reply_count, i.is_deleted, i.content, i.image_url,
                   COALESCE(u.display_name, u.username) as "author_name!",
                   COALESCE(u.username, '') as "author_username!",
                   u.avatar_url as author_avatar_url,
                   i.created_at, i.updated_at
            FROM inserted i
            LEFT JOIN users u ON i.author_id = u.id
            "#,
            post_id,
            author_id,
            parent_id,
            root_id,
            depth,
            content,
            image_url
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(comment)
    }

    async fn get_root_by_post(
        &self,
        post_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Comment>, i64), RepositoryError> {
        let total = sqlx::query_scalar!(
            r#"SELECT COUNT(*) as "count!" FROM comments WHERE post_id = $1 AND parent_id IS NULL"#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        let comments = sqlx::query_as!(
            Comment,
            r#"
            SELECT c.id, c.post_id, c.author_id, c.parent_id, c.root_id,
                   c.depth, c.reply_count, c.is_deleted,
                   CASE WHEN c.is_deleted THEN '[Bình luận đã bị xóa]' ELSE c.content END as "content!",
                   CASE WHEN c.is_deleted THEN NULL ELSE c.image_url END as image_url,
                   CASE WHEN c.is_deleted THEN '[deleted]' ELSE COALESCE(u.display_name, u.username) END as "author_name!",
                   CASE WHEN c.is_deleted THEN '' ELSE COALESCE(u.username, '') END as "author_username!",
                   CASE WHEN c.is_deleted THEN NULL ELSE u.avatar_url END as author_avatar_url,
                   c.created_at, c.updated_at
            FROM comments c
            LEFT JOIN users u ON c.author_id = u.id
            WHERE c.post_id = $1 AND c.parent_id IS NULL
            ORDER BY c.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            post_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok((comments, total))
    }

    async fn get_replies(
        &self,
        parent_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Comment>, i64), RepositoryError> {
        let total = sqlx::query_scalar!(
            r#"SELECT COUNT(*) as "count!" FROM comments WHERE parent_id = $1"#,
            parent_id
        )
        .fetch_one(&self.pool)
        .await?;

        let replies = sqlx::query_as!(
            Comment,
            r#"
            SELECT c.id, c.post_id, c.author_id, c.parent_id, c.root_id,
                   c.depth, c.reply_count, c.is_deleted,
                   CASE WHEN c.is_deleted THEN '[Bình luận đã bị xóa]' ELSE c.content END as "content!",
                   CASE WHEN c.is_deleted THEN NULL ELSE c.image_url END as image_url,
                   CASE WHEN c.is_deleted THEN '[deleted]' ELSE COALESCE(u.display_name, u.username) END as "author_name!",
                   CASE WHEN c.is_deleted THEN '' ELSE COALESCE(u.username, '') END as "author_username!",
                   CASE WHEN c.is_deleted THEN NULL ELSE u.avatar_url END as author_avatar_url,
                   c.created_at, c.updated_at
            FROM comments c
            LEFT JOIN users u ON c.author_id = u.id
            WHERE c.parent_id = $1
            ORDER BY c.created_at ASC
            LIMIT $2 OFFSET $3
            "#,
            parent_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok((replies, total))
    }

    async fn update(
        &self,
        comment_id: Uuid,
        author_id: Uuid,
        content: &str,
    ) -> Result<Option<Comment>, RepositoryError> {
        let comment = sqlx::query_as!(
            Comment,
            r#"
            WITH updated AS (
                UPDATE comments
                SET content = $1, updated_at = NOW()
                WHERE id = $2 AND author_id = $3 AND is_deleted = false
                RETURNING *
            )
            SELECT up.id, up.post_id, up.author_id, up.parent_id, up.root_id,
                   up.depth, up.reply_count, up.is_deleted, up.content, up.image_url,
                   COALESCE(u.display_name, u.username) as "author_name!",
                   COALESCE(u.username, '') as "author_username!",
                   u.avatar_url as author_avatar_url,
                   up.created_at, up.updated_at
            FROM updated up
            LEFT JOIN users u ON up.author_id = u.id
            "#,
            content,
            comment_id,
            author_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(comment)
    }

    async fn soft_delete(&self, comment_id: Uuid) -> Result<u64, RepositoryError> {
        let result = sqlx::query!(
            "UPDATE comments SET is_deleted = true, content = '', image_url = NULL, updated_at = NOW() WHERE id = $1",
            comment_id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }

    async fn hard_delete(&self, comment_id: Uuid) -> Result<u64, RepositoryError> {
        let result = sqlx::query!("DELETE FROM comments WHERE id = $1", comment_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected())
    }
}
