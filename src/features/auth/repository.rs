use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;
use crate::core::error::RepositoryError;

pub struct UserLoginRecord {
    pub id: Uuid,
    pub display_name: Option<String>, // Bổ sung display_name
    pub role: String,
    pub status: String,
    pub password_hash: Option<String>,
}

pub struct UserRegisterRecord {
    pub id: Uuid,
    pub display_name: Option<String>, // Bổ sung display_name
    pub role: String,
    pub status: String,
}

#[async_trait]
pub trait AuthRepository: Send + Sync {
    async fn create_user(&self, username: &str, display_name: Option<&str>, password_hash: &str) -> Result<UserRegisterRecord, RepositoryError>;
    async fn get_user_by_username(&self, username: &str) -> Result<Option<UserLoginRecord>, RepositoryError>;
}

pub struct PostgresAuthRepository {
    pub pool: PgPool,
}

#[async_trait]
impl AuthRepository for PostgresAuthRepository {
    async fn create_user(&self, username: &str, display_name: Option<&str>, password_hash: &str) -> Result<UserRegisterRecord, RepositoryError> {
        let mut tx = self.pool.begin().await?; // Chỉ cần dấu ?

        let user_record = sqlx::query!(
            "INSERT INTO users (username, display_name) VALUES ($1, $2) RETURNING id, display_name, role, status",
            username, display_name
        )
        .fetch_one(&mut *tx)
        .await?; 

        sqlx::query!(
            "INSERT INTO auth_identities (user_id, provider, provider_user_id, password_hash) VALUES ($1, 'email', $2, $3)",
            user_record.id, username, password_hash
        )
        .execute(&mut *tx)
        .await?; // Chỉ cần dấu ?

        tx.commit().await?; // Chỉ cần dấu ?

        Ok(UserRegisterRecord {
            id: user_record.id,
            display_name: user_record.display_name,
            role: user_record.role,
            status: user_record.status,
        })
    }

    async fn get_user_by_username(&self, username: &str) -> Result<Option<UserLoginRecord>, RepositoryError> {
        let record = sqlx::query_as!(
            UserLoginRecord,
            "SELECT u.id, u.display_name, u.role, u.status, ai.password_hash FROM users u JOIN auth_identities ai ON u.id = ai.user_id WHERE ai.provider = 'email' AND ai.provider_user_id = $1",
            username
        )
        .fetch_optional(&self.pool)
        .await?; // Chỉ cần dấu ?

        Ok(record)
    }
}