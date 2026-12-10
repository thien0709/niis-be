use crate::core::error::AppError;

#[derive(Debug)]
pub enum CategoryError {
    Forbidden,
    NotFound,
    AlreadyExists,
    ValidationError(String),
    InternalError,
}

impl From<CategoryError> for AppError {
    fn from(err: CategoryError) -> Self {
        match err {
            CategoryError::Forbidden => AppError::Forbidden("You do not have permission to manage categories".to_string()),
            CategoryError::NotFound => AppError::NotFound("The requested category was not found".to_string()),
            CategoryError::AlreadyExists => AppError::Conflict("Category with this name/slug already exists".to_string()),
            CategoryError::ValidationError(msg) => AppError::BadRequest(msg),
            CategoryError::InternalError => AppError::InternalServerError,
        }
    }
}