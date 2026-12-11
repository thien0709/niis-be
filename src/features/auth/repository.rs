use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;
use crate::core::error::RepositoryError;

pub struct UserLoginRecord {
    pub id: Uuid,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub role: String,
    pub status: String,
    pub password_hash: Option<String>,
}

pub struct UserRegisterRecord {
    pub id: Uuid,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub role: String,
    pub status: String,
}

pub struct UserProfileRecord {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub role: String,
    pub status: String,
}

pub struct PublicUserRecord {
    pub id: Uuid,
    pub username: String,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub role: String,
    pub created_at: Option<DateTime<Utc>>,
    pub post_count: i64,
    pub total_likes: i64,
}

#[async_trait]
pub trait AuthRepository: Send + Sync {
    async fn create_user(&self, username: &str, display_name: Option<&str>, password_hash: &str) -> Result<UserRegisterRecord, RepositoryError>;
    async fn get_user_by_username(&self, username: &str) -> Result<Option<UserLoginRecord>, RepositoryError>;
    async fn get_user_by_id(&self, user_id: Uuid) -> Result<Option<UserProfileRecord>, RepositoryError>;
    async fn get_public_profile_by_username(&self, username: &str) -> Result<Option<PublicUserRecord>, RepositoryError>;
    async fn update_profile(
        &self,
        user_id: Uuid,
        display_name: Option<&str>,
        bio: Option<&str>,
        avatar_url: Option<&str>,
    ) -> Result<Option<UserProfileRecord>, RepositoryError>;
}

pub struct PostgresAuthRepository {
    pub pool: PgPool,
}

#[async_trait]
impl AuthRepository for PostgresAuthRepository {
    async fn create_user(&self, username: &str, display_name: Option<&str>, password_hash: &str) -> Result<UserRegisterRecord, RepositoryError> {
        let mut tx = self.pool.begin().await?;

        let user_record = sqlx::query!(
            "INSERT INTO users (username, display_name) VALUES ($1, $2) RETURNING id, display_name, avatar_url, bio, role, status",
            username, display_name
        )
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query!(
            "INSERT INTO auth_identities (user_id, provider, provider_user_id, password_hash) VALUES ($1, 'email', $2, $3)",
            user_record.id, username, password_hash
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(UserRegisterRecord {
            id: user_record.id,
            display_name: user_record.display_name,
            avatar_url: user_record.avatar_url,
            bio: user_record.bio,
            role: user_record.role,
            status: user_record.status,
        })
    }

    async fn get_user_by_username(&self, username: &str) -> Result<Option<UserLoginRecord>, RepositoryError> {
        let record = sqlx::query_as!(
            UserLoginRecord,
            "SELECT u.id, u.display_name, u.avatar_url, u.bio, u.role, u.status, ai.password_hash FROM users u JOIN auth_identities ai ON u.id = ai.user_id WHERE ai.provider = 'email' AND ai.provider_user_id = $1",
            username
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    async fn get_user_by_id(&self, user_id: Uuid) -> Result<Option<UserProfileRecord>, RepositoryError> {
        let record = sqlx::query_as!(
            UserProfileRecord,
            "SELECT id, username, display_name, avatar_url, bio, role, status FROM users WHERE id = $1",
            user_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    async fn get_public_profile_by_username(&self, username: &str) -> Result<Option<PublicUserRecord>, RepositoryError> {
        let record = sqlx::query_as!(
            PublicUserRecord,
            r#"
            SELECT u.id, u.username, u.display_name, u.avatar_url, u.bio, u.role, u.created_at,
                   COUNT(p.id) as "post_count!",
                   COALESCE(SUM(COALESCE(p.like_count, 0)), 0)::BIGINT as "total_likes!"
            FROM users u
            LEFT JOIN posts p ON p.author_id = u.id AND p.published = true
            WHERE u.username = $1 AND u.status != 'blocked'
            GROUP BY u.id
            "#,
            username
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }

    async fn update_profile(
        &self,
        user_id: Uuid,
        display_name: Option<&str>,
        bio: Option<&str>,
        avatar_url: Option<&str>,
    ) -> Result<Option<UserProfileRecord>, RepositoryError> {
        let record = sqlx::query_as!(
            UserProfileRecord,
            r#"
            UPDATE users
            SET display_name = COALESCE($1, display_name),
                bio = COALESCE($2, bio),
                avatar_url = COALESCE($3, avatar_url),
                updated_at = NOW()
            WHERE id = $4
            RETURNING id, username, display_name, avatar_url, bio, role, status
            "#,
            display_name,
            bio,
            avatar_url,
            user_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(record)
    }
}
