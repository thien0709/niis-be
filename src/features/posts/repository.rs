use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;
use crate::core::error::RepositoryError;
use super::models::{
    CreatePostPayload, Post, PostFilter, PostSummary, UpdatePostPayload,
};

#[async_trait]
pub trait PostRepository: Send + Sync {
    async fn create(
        &self,
        author_id: Uuid,
        slug: &str,
        payload: &CreatePostPayload,
        topics: &[(String, String)],
    ) -> Result<Post, RepositoryError>;
    async fn get_all(
        &self,
        viewer_id: Option<Uuid>,
        filter: &PostFilter,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<PostSummary>, i64), RepositoryError>;
    async fn get_by_author(&self, author_id: Uuid, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError>;
    async fn get_published_by_username(&self, username: &str, viewer_id: Option<Uuid>, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError>;
    async fn get_saved(&self, user_id: Uuid, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError>;
    async fn get_by_slug(&self, slug: &str, viewer_id: Option<Uuid>) -> Result<Option<Post>, RepositoryError>;
    async fn get_by_category(&self, category_id: Uuid, viewer_id: Option<Uuid>, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError>;
    async fn update(
        &self,
        post_id: Uuid,
        author_id: Uuid,
        payload: &UpdatePostPayload,
        new_slug: Option<String>,
        topics: Option<&[(String, String)]>,
    ) -> Result<Option<Post>, RepositoryError>;
    async fn delete(&self, post_id: Uuid, author_id: Uuid) -> Result<u64, RepositoryError>;
    async fn like_post(&self, post_id: Uuid, user_id: Uuid) -> Result<Option<i32>, RepositoryError>;
    async fn unlike_post(&self, post_id: Uuid, user_id: Uuid) -> Result<Option<i32>, RepositoryError>;
    async fn save_post(&self, post_id: Uuid, user_id: Uuid) -> Result<Option<i32>, RepositoryError>;
    async fn unsave_post(&self, post_id: Uuid, user_id: Uuid) -> Result<Option<i32>, RepositoryError>;
}

pub struct PostgresPostRepository {
    pub pool: PgPool,
}

impl PostgresPostRepository {
    async fn sync_post_topics(
        &self,
        post_id: Uuid,
        topics: &[(String, String)],
    ) -> Result<Vec<String>, RepositoryError> {
        sqlx::query!("DELETE FROM post_topics WHERE post_id = $1", post_id)
            .execute(&self.pool)
            .await?;

        let mut names = Vec::with_capacity(topics.len());
        for (name, slug) in topics {
            let row = sqlx::query!(
                r#"
                INSERT INTO topics (name, slug)
                VALUES ($1, $2)
                ON CONFLICT (slug) DO UPDATE SET name = topics.name
                RETURNING id, name
                "#,
                name,
                slug
            )
            .fetch_one(&self.pool)
            .await?;

            sqlx::query!(
                r#"
                INSERT INTO post_topics (post_id, topic_id)
                VALUES ($1, $2)
                ON CONFLICT (post_id, topic_id) DO NOTHING
                "#,
                post_id,
                row.id
            )
            .execute(&self.pool)
            .await?;

            names.push(row.name);
        }

        names.sort();
        Ok(names)
    }
}

#[async_trait]
impl PostRepository for PostgresPostRepository {
    async fn create(
        &self,
        author_id: Uuid,
        slug: &str,
        payload: &CreatePostPayload,
        topics: &[(String, String)],
    ) -> Result<Post, RepositoryError> {
        let mut post = sqlx::query_as!(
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
                   COALESCE(u.display_name, u.username) as "author_name!",
                   COALESCE(u.username, '') as "author_username!",
                   false as "is_liked!",
                   false as "is_saved!",
                   ARRAY[]::text[] as "topics!"
            FROM inserted i
            LEFT JOIN users u ON i.author_id = u.id
            "#,
            author_id, payload.category_id, payload.title, slug, payload.content_markdown, payload.cover_image_url, false
        )
        .fetch_one(&self.pool)
        .await?;

        if !topics.is_empty() {
            post.topics = self.sync_post_topics(post.id, topics).await?;
        }

        Ok(post)
    }

    async fn get_all(
        &self,
        viewer_id: Option<Uuid>,
        filter: &PostFilter,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
        let search_pattern = filter.search.as_ref().map(|q| format!("%{}%", q));

        let total = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as "count!"
            FROM posts p
            LEFT JOIN users u ON p.author_id = u.id
            LEFT JOIN categories c ON p.category_id = c.id
            WHERE p.published = true
              AND ($1::uuid IS NULL OR p.category_id = $1)
              AND ($2::text IS NULL OR c.slug = $2)
              AND (
                $3::text IS NULL OR EXISTS(
                  SELECT 1 FROM post_topics pt
                  JOIN topics t ON t.id = pt.topic_id
                  WHERE pt.post_id = p.id AND t.slug = $3
                )
              )
              AND (
                $4::text IS NULL
                OR p.title ILIKE $4
                OR COALESCE(u.display_name, u.username) ILIKE $4
                OR u.username ILIKE $4
                OR COALESCE(c.name, '') ILIKE $4
                OR COALESCE(c.slug, '') ILIKE $4
                OR EXISTS(
                  SELECT 1 FROM post_topics pt
                  JOIN topics t ON t.id = pt.topic_id
                  WHERE pt.post_id = p.id
                    AND (t.name ILIKE $4 OR t.slug ILIKE $4)
                )
              )
            "#,
            filter.category_id,
            filter.category_slug,
            filter.topic_slug,
            search_pattern
        )
        .fetch_one(&self.pool)
        .await?;

        let posts = sqlx::query_as!(
            PostSummary,
            r#"
            SELECT p.id, p.author_id, p.category_id, p.title, p.slug,
                    p.cover_image_url, p.published, p.created_at, p.updated_at,
                    p.like_count, p.comment_count, p.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!",
                   COALESCE(u.username, '') as "author_username!",
                   EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $1) as "is_liked!",
                   EXISTS(SELECT 1 FROM post_saves ps WHERE ps.post_id = p.id AND ps.user_id = $1) as "is_saved!",
                   COALESCE(
                     ARRAY(
                       SELECT t.name
                       FROM post_topics pt
                       JOIN topics t ON t.id = pt.topic_id
                       WHERE pt.post_id = p.id
                       ORDER BY t.name ASC
                     ),
                     ARRAY[]::text[]
                   ) as "topics!"
            FROM posts p
            LEFT JOIN users u ON p.author_id = u.id
            LEFT JOIN categories c ON p.category_id = c.id
            WHERE p.published = true
              AND ($2::uuid IS NULL OR p.category_id = $2)
              AND ($3::text IS NULL OR c.slug = $3)
              AND (
                $4::text IS NULL OR EXISTS(
                  SELECT 1 FROM post_topics pt
                  JOIN topics t ON t.id = pt.topic_id
                  WHERE pt.post_id = p.id AND t.slug = $4
                )
              )
              AND (
                $5::text IS NULL
                OR p.title ILIKE $5
                OR COALESCE(u.display_name, u.username) ILIKE $5
                OR u.username ILIKE $5
                OR COALESCE(c.name, '') ILIKE $5
                OR COALESCE(c.slug, '') ILIKE $5
                OR EXISTS(
                  SELECT 1 FROM post_topics pt
                  JOIN topics t ON t.id = pt.topic_id
                  WHERE pt.post_id = p.id
                    AND (t.name ILIKE $5 OR t.slug ILIKE $5)
                )
              )
            ORDER BY p.created_at DESC
            LIMIT $6 OFFSET $7
            "#,
            viewer_id,
            filter.category_id,
            filter.category_slug,
            filter.topic_slug,
            search_pattern,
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
                   COALESCE(u.display_name, u.username) as "author_name!",
                   COALESCE(u.username, '') as "author_username!",
                   EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $1) as "is_liked!",
                   EXISTS(SELECT 1 FROM post_saves ps WHERE ps.post_id = p.id AND ps.user_id = $1) as "is_saved!",
                   COALESCE(
                     ARRAY(
                       SELECT t.name
                       FROM post_topics pt
                       JOIN topics t ON t.id = pt.topic_id
                       WHERE pt.post_id = p.id
                       ORDER BY t.name ASC
                     ),
                     ARRAY[]::text[]
                   ) as "topics!"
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

    async fn get_published_by_username(&self, username: &str, viewer_id: Option<Uuid>, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
        let total = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as "count!"
            FROM posts p
            JOIN users u ON p.author_id = u.id
            WHERE u.username = $1 AND p.published = true
            "#,
            username
        )
        .fetch_one(&self.pool)
        .await?;

        let posts = sqlx::query_as!(
            PostSummary,
            r#"
            SELECT p.id, p.author_id, p.category_id, p.title, p.slug,
                    p.cover_image_url, p.published, p.created_at, p.updated_at,
                    p.like_count, p.comment_count, p.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!",
                   u.username as "author_username!",
                   EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $2) as "is_liked!",
                   EXISTS(SELECT 1 FROM post_saves ps WHERE ps.post_id = p.id AND ps.user_id = $2) as "is_saved!",
                   COALESCE(
                     ARRAY(
                       SELECT t.name
                       FROM post_topics pt
                       JOIN topics t ON t.id = pt.topic_id
                       WHERE pt.post_id = p.id
                       ORDER BY t.name ASC
                     ),
                     ARRAY[]::text[]
                   ) as "topics!"
            FROM posts p
            JOIN users u ON p.author_id = u.id
            WHERE u.username = $1 AND p.published = true
            ORDER BY p.created_at DESC
            LIMIT $3 OFFSET $4
            "#,
            username,
            viewer_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok((posts, total))
    }

    async fn get_saved(&self, user_id: Uuid, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
        let total = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*) as "count!"
            FROM post_saves ps
            JOIN posts p ON p.id = ps.post_id
            WHERE ps.user_id = $1 AND p.published = true
            "#,
            user_id
        )
        .fetch_one(&self.pool)
        .await?;

        let posts = sqlx::query_as!(
            PostSummary,
            r#"
            SELECT p.id, p.author_id, p.category_id, p.title, p.slug,
                    p.cover_image_url, p.published, p.created_at, p.updated_at,
                    p.like_count, p.comment_count, p.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!",
                   COALESCE(u.username, '') as "author_username!",
                   EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $1) as "is_liked!",
                   true as "is_saved!",
                   COALESCE(
                     ARRAY(
                       SELECT t.name
                       FROM post_topics pt
                       JOIN topics t ON t.id = pt.topic_id
                       WHERE pt.post_id = p.id
                       ORDER BY t.name ASC
                     ),
                     ARRAY[]::text[]
                   ) as "topics!"
            FROM post_saves ps
            JOIN posts p ON p.id = ps.post_id
            LEFT JOIN users u ON p.author_id = u.id
            WHERE ps.user_id = $1 AND p.published = true
            ORDER BY ps.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            user_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok((posts, total))
    }

    async fn get_by_slug(&self, slug: &str, viewer_id: Option<Uuid>) -> Result<Option<Post>, RepositoryError> {
        let post = sqlx::query_as!(
            Post,
            r#"
            SELECT p.id, p.author_id, p.category_id, p.title, p.slug, p.content_markdown,
                    p.cover_image_url, p.published, p.created_at, p.updated_at,
                    p.like_count, p.comment_count, p.save_count,
                   COALESCE(u.display_name, u.username) as "author_name!",
                   COALESCE(u.username, '') as "author_username!",
                   EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $2) as "is_liked!",
                   EXISTS(SELECT 1 FROM post_saves ps WHERE ps.post_id = p.id AND ps.user_id = $2) as "is_saved!",
                   COALESCE(
                     ARRAY(
                       SELECT t.name
                       FROM post_topics pt
                       JOIN topics t ON t.id = pt.topic_id
                       WHERE pt.post_id = p.id
                       ORDER BY t.name ASC
                     ),
                     ARRAY[]::text[]
                   ) as "topics!"
            FROM posts p
            LEFT JOIN users u ON p.author_id = u.id
            WHERE p.slug = $1 AND p.published = true
            "#,
            slug,
            viewer_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(post)
    }

    async fn get_by_category(&self, category_id: Uuid, viewer_id: Option<Uuid>, limit: i64, offset: i64) -> Result<(Vec<PostSummary>, i64), RepositoryError> {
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
                   COALESCE(u.display_name, u.username) as "author_name!",
                   COALESCE(u.username, '') as "author_username!",
                   EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = p.id AND pl.user_id = $2) as "is_liked!",
                   EXISTS(SELECT 1 FROM post_saves ps WHERE ps.post_id = p.id AND ps.user_id = $2) as "is_saved!",
                   COALESCE(
                     ARRAY(
                       SELECT t.name
                       FROM post_topics pt
                       JOIN topics t ON t.id = pt.topic_id
                       WHERE pt.post_id = p.id
                       ORDER BY t.name ASC
                     ),
                     ARRAY[]::text[]
                   ) as "topics!"
            FROM posts p
            LEFT JOIN users u ON p.author_id = u.id
            WHERE p.category_id = $1 AND p.published = true
            ORDER BY p.created_at DESC
            LIMIT $3 OFFSET $4
            "#,
            category_id,
            viewer_id,
            limit,
            offset
        )
        .fetch_all(&self.pool)
        .await?;

        Ok((posts, total))
    }

    async fn update(
        &self,
        post_id: Uuid,
        author_id: Uuid,
        payload: &UpdatePostPayload,
        new_slug: Option<String>,
        topics: Option<&[(String, String)]>,
    ) -> Result<Option<Post>, RepositoryError> {
        let mut post = sqlx::query_as!(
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
                   COALESCE(u.display_name, u.username) as "author_name!",
                   COALESCE(u.username, '') as "author_username!",
                   EXISTS(SELECT 1 FROM post_likes pl WHERE pl.post_id = up.id AND pl.user_id = $8) as "is_liked!",
                   EXISTS(SELECT 1 FROM post_saves ps WHERE ps.post_id = up.id AND ps.user_id = $8) as "is_saved!",
                   COALESCE(
                     ARRAY(
                       SELECT t.name
                       FROM post_topics pt
                       JOIN topics t ON t.id = pt.topic_id
                       WHERE pt.post_id = up.id
                       ORDER BY t.name ASC
                     ),
                     ARRAY[]::text[]
                   ) as "topics!"
            FROM updated up
            LEFT JOIN users u ON up.author_id = u.id
            "#,
            payload.category_id, payload.title, new_slug, payload.content_markdown, payload.cover_image_url, payload.published, post_id, author_id
        )
        .fetch_optional(&self.pool)
        .await?;

        if let (Some(updated_post), Some(topic_pairs)) = (post.as_mut(), topics) {
            updated_post.topics = self.sync_post_topics(updated_post.id, topic_pairs).await?;
        }

        Ok(post)
    }

    async fn delete(&self, post_id: Uuid, author_id: Uuid) -> Result<u64, RepositoryError> {
        let result = sqlx::query!("DELETE FROM posts WHERE id = $1 AND author_id = $2", post_id, author_id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected())
    }

    async fn like_post(&self, post_id: Uuid, user_id: Uuid) -> Result<Option<i32>, RepositoryError> {
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM posts WHERE id = $1 AND published = true) as "exists!""#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        if !exists {
            return Ok(None);
        }

        sqlx::query!(
            "INSERT INTO post_likes (post_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            post_id,
            user_id
        )
        .execute(&self.pool)
        .await?;

        let count = sqlx::query_scalar!(
            r#"SELECT COALESCE(like_count, 0) as "count!" FROM posts WHERE id = $1"#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(Some(count))
    }

    async fn unlike_post(&self, post_id: Uuid, user_id: Uuid) -> Result<Option<i32>, RepositoryError> {
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM posts WHERE id = $1 AND published = true) as "exists!""#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        if !exists {
            return Ok(None);
        }

        sqlx::query!(
            "DELETE FROM post_likes WHERE post_id = $1 AND user_id = $2",
            post_id,
            user_id
        )
        .execute(&self.pool)
        .await?;

        let count = sqlx::query_scalar!(
            r#"SELECT COALESCE(like_count, 0) as "count!" FROM posts WHERE id = $1"#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(Some(count))
    }

    async fn save_post(&self, post_id: Uuid, user_id: Uuid) -> Result<Option<i32>, RepositoryError> {
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM posts WHERE id = $1 AND published = true) as "exists!""#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        if !exists {
            return Ok(None);
        }

        sqlx::query!(
            "INSERT INTO post_saves (post_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            post_id,
            user_id
        )
        .execute(&self.pool)
        .await?;

        let count = sqlx::query_scalar!(
            r#"SELECT COALESCE(save_count, 0) as "count!" FROM posts WHERE id = $1"#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(Some(count))
    }

    async fn unsave_post(&self, post_id: Uuid, user_id: Uuid) -> Result<Option<i32>, RepositoryError> {
        let exists = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM posts WHERE id = $1 AND published = true) as "exists!""#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        if !exists {
            return Ok(None);
        }

        sqlx::query!(
            "DELETE FROM post_saves WHERE post_id = $1 AND user_id = $2",
            post_id,
            user_id
        )
        .execute(&self.pool)
        .await?;

        let count = sqlx::query_scalar!(
            r#"SELECT COALESCE(save_count, 0) as "count!" FROM posts WHERE id = $1"#,
            post_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(Some(count))
    }
}
