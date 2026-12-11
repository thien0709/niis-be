use crate::core::error::AppError;

#[derive(Debug)]
pub enum CommentError {
    InvalidToken,
    PostNotFound,
    NotFound,
    Forbidden,
    InvalidParent(String),
    ValidationError(String),
    InternalError,
}

impl From<CommentError> for AppError {
    fn from(err: CommentError) -> Self {
        match err {
            CommentError::InvalidToken => {
                AppError::Unauthorized("Invalid or missing token".to_string())
            }
            CommentError::PostNotFound => AppError::NotFound("Post not found".to_string()),
            CommentError::NotFound => AppError::NotFound("Comment not found".to_string()),
            CommentError::Forbidden => {
                AppError::Forbidden("You do not have permission to modify this comment".to_string())
            }
            CommentError::InvalidParent(msg) => AppError::BadRequest(msg),
            CommentError::ValidationError(msg) => AppError::BadRequest(msg),
            CommentError::InternalError => AppError::InternalServerError,
        }
    }
}
