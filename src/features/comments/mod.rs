pub mod error;
pub mod handlers;
pub mod models;
pub mod repository;
pub mod service;

use sqlx::PgPool;
use std::sync::Arc;
use repository::{CommentRepository, PostgresCommentRepository};
use service::CommentService;

pub fn create_comment_service(pool: &PgPool) -> CommentService {
    let repo = PostgresCommentRepository { pool: pool.clone() };
    let dyn_repo: Arc<dyn CommentRepository> = Arc::new(repo);
    CommentService::new(dyn_repo)
}
