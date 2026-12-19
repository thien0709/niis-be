use async_trait::async_trait;
use sqlx::PgPool;

use crate::core::error::RepositoryError;
use super::models::Topic;

#[async_trait]
pub trait TopicRepository: Send + Sync {
    async fn list(&self, search: Option<&str>, limit: i64) -> Result<Vec<Topic>, RepositoryError>;
}

pub struct PostgresTopicRepository {
    pub pool: PgPool,
}

#[async_trait]
impl TopicRepository for PostgresTopicRepository {
    async fn list(&self, search: Option<&str>, limit: i64) -> Result<Vec<Topic>, RepositoryError> {
        let pattern = search.map(|q| format!("%{}%", q));

        let topics = sqlx::query_as!(
            Topic,
            r#"
            SELECT t.id, t.name, t.slug,
                   COUNT(p.id) as "post_count!"
            FROM topics t
            LEFT JOIN post_topics pt ON pt.topic_id = t.id
            LEFT JOIN posts p ON p.id = pt.post_id AND p.published = true
            WHERE ($1::text IS NULL OR t.name ILIKE $1 OR t.slug ILIKE $1)
            GROUP BY t.id, t.name, t.slug
            ORDER BY COUNT(p.id) DESC, t.name ASC
            LIMIT $2
            "#,
            pattern,
            limit
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(topics)
    }
}
