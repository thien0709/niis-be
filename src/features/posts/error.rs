use crate::core::error::AppError;

#[derive(Debug)]
pub enum PostError {
    InvalidToken,
    NotFound,
    DuplicateSlug,
    InvalidCategory,
    ValidationError(String),
    InternalError,
}

impl From<PostError> for AppError {
    fn from(err: PostError) -> Self {
        match err {
            PostError::InvalidToken => AppError::Unauthorized("Invalid or missing token".to_string()),
            PostError::NotFound => AppError::NotFound("Post not found".to_string()),
            PostError::DuplicateSlug => AppError::Conflict("A post with this title/slug already exists".to_string()),
            PostError::InvalidCategory => AppError::BadRequest("Category does not exist".to_string()),
            PostError::ValidationError(msg) => AppError::BadRequest(msg),
            PostError::InternalError => AppError::InternalServerError,
        }
    }
}