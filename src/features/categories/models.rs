use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCategoryPayload {
    pub name: String,
    pub description: Option<String>,
}

impl CreateCategoryPayload {
    pub fn validate(&self) -> Result<(), String> {
        let name = self.name.trim();
        if name.is_empty() || name.len() > 255 {
            return Err("Category name must be between 1 and 255 characters".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdateCategoryPayload {
    pub name: Option<String>,
    pub description: Option<String>,
}

impl UpdateCategoryPayload {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(ref name) = self.name {
            let trimmed = name.trim();
            if trimmed.is_empty() || trimmed.len() > 255 {
                return Err("Category name must be between 1 and 255 characters".to_string());
            }
        }
        Ok(())
    }
}