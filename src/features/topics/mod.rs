pub mod handlers;
pub mod models;
pub mod repository;
pub mod service;

use sqlx::PgPool;
use std::sync::Arc;

use repository::{PostgresTopicRepository, TopicRepository};
use service::TopicService;

pub fn create_topic_service(pool: &PgPool) -> TopicService {
    let repo = PostgresTopicRepository { pool: pool.clone() };
    let dyn_repo: Arc<dyn TopicRepository> = Arc::new(repo);
    TopicService::new(dyn_repo)
}
