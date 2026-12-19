use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use slug::slugify;
use std::collections::HashSet;
use uuid::Uuid;

use crate::core::pagination::PaginationQuery;

pub const MAX_TOPICS_PER_POST: usize = 5;
pub const MAX_TOPIC_LEN: usize = 50;

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct Post {
    pub id: Uuid,
    pub author_id: Uuid,
    pub category_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub content_markdown: String,
    pub cover_image_url: Option<String>,
    pub published: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub like_count: Option<i32>,
    pub comment_count: Option<i32>,
    pub save_count: Option<i32>,
    pub author_name: String,
    pub author_username: String,
    pub is_liked: bool,
    pub is_saved: bool,
    pub topics: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::FromRow)]
pub struct PostSummary {
    pub id: Uuid,
    pub author_id: Uuid,
    pub category_id: Option<Uuid>,
    pub title: String,
    pub slug: String,
    pub cover_image_url: Option<String>,
    pub published: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub like_count: Option<i32>,
    pub comment_count: Option<i32>,
    pub save_count: Option<i32>,
    pub author_name: String,
    pub author_username: String,
    pub is_liked: bool,
    pub is_saved: bool,
    pub topics: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct LikeResponse {
    pub post_id: Uuid,
    pub liked: bool,
    pub like_count: i32,
}

#[derive(Debug, Serialize)]
pub struct SaveResponse {
    pub post_id: Uuid,
    pub saved: bool,
    pub save_count: i32,
}

#[derive(Debug, Deserialize)]
pub struct PostListQuery {
    pub page: Option<u64>,
    pub limit: Option<u64>,
    pub q: Option<String>,
    pub category: Option<String>,
    pub topic: Option<String>,
}

impl PostListQuery {
    pub fn pagination(&self) -> PaginationQuery {
        PaginationQuery {
            page: self.page,
            limit: self.limit,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct PostFilter {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub category_slug: Option<String>,
    pub topic_slug: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreatePostPayload {
    pub title: String,
    pub content_markdown: String,
    pub cover_image_url: Option<String>,
    pub category_id: Option<Uuid>,
    pub topics: Option<Vec<String>>,
}

impl CreatePostPayload {
    pub fn validate(&self) -> Result<(), String> {
        let title = self.title.trim();
        if title.is_empty() || title.len() > 255 {
            return Err("Title must be between 1 and 255 characters".to_string());
        }
        if self.content_markdown.trim().is_empty() {
            return Err("Content is required".to_string());
        }
        if let Some(ref topics) = self.topics {
            normalize_topics(topics)?;
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
pub struct UpdatePostPayload {
    pub title: Option<String>,
    pub content_markdown: Option<String>,
    pub category_id: Option<Uuid>,
    pub cover_image_url: Option<String>,
    pub published: Option<bool>,
    pub topics: Option<Vec<String>>,
}

impl UpdatePostPayload {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(ref title) = self.title {
            let trimmed = title.trim();
            if trimmed.is_empty() || trimmed.len() > 255 {
                return Err("Title must be between 1 and 255 characters".to_string());
            }
        }
        if let Some(ref content) = self.content_markdown {
            if content.trim().is_empty() {
                return Err("Content cannot be empty".to_string());
            }
        }
        if let Some(ref topics) = self.topics {
            normalize_topics(topics)?;
        }
        Ok(())
    }
}

/// Validates, cleans, and deduplicates raw topic strings into `(display_name, slug)` pairs.
pub fn normalize_topics(raw: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();

    for item in raw {
        let cleaned = item.trim().trim_start_matches('#').trim();
        if cleaned.is_empty() {
            continue;
        }
        if cleaned.chars().count() > MAX_TOPIC_LEN {
            return Err(format!(
                "Each topic must not exceed {} characters",
                MAX_TOPIC_LEN
            ));
        }
        let slug = slugify(cleaned);
        if slug.is_empty() {
            return Err(format!("Invalid topic name: '{}'", cleaned));
        }
        if seen.insert(slug.clone()) {
            result.push((cleaned.to_string(), slug));
        }
    }

    if result.len() > MAX_TOPICS_PER_POST {
        return Err(format!(
            "A post can have at most {} topics",
            MAX_TOPICS_PER_POST
        ));
    }

    Ok(result)
}
