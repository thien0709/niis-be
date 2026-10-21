use crate::core::error::AppError;

#[derive(Debug)]
pub enum PostError {
    InvalidToken,
    NotFound,
    InternalError,
}

impl From<PostError> for AppError {
    fn from(err: PostError) -> Self {
        match err {
            PostError::InvalidToken => AppError::Unauthorized("Invalid or missing token".to_string()),
            PostError::NotFound => AppError::NotFound("Post not found".to_string()),
            PostError::InternalError => AppError::InternalServerError,
        }
    }
}