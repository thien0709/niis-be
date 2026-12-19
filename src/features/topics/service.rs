use std::sync::Arc;

use crate::core::error::AppError;
use super::models::{Topic, TopicQuery};
use super::repository::TopicRepository;

#[derive(Clone)]
pub struct TopicService {
    repo: Arc<dyn TopicRepository>,
}

impl TopicService {
    pub fn new(repo: Arc<dyn TopicRepository>) -> Self {
        Self { repo }
    }

    pub async fn list_topics(&self, query: &TopicQuery) -> Result<Vec<Topic>, AppError> {
        let search = query
            .q
            .as_deref()
            .map(str::trim)
            .map(|s| s.trim_start_matches('#'))
            .filter(|s| !s.is_empty());

        let limit = query.limit.unwrap_or(30).clamp(1, 100);

        self.repo.list(search, limit).await.map_err(|e| {
            tracing::error!("Failed to fetch topics from DB: {:?}", e);
            AppError::InternalServerError
        })
    }
}
