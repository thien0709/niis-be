use crate::core::error::AppError;

#[derive(Debug)]
pub enum CategoryError {
    Forbidden,
    NotFound,
    InternalError,
}

impl From<CategoryError> for AppError {
    fn from(err: CategoryError) -> Self {
        match err {
            CategoryError::Forbidden => AppError::Forbidden("You do not have permission to manage categories".to_string()),
            CategoryError::NotFound => AppError::NotFound("The requested category was not found".to_string()),
            CategoryError::InternalError => AppError::InternalServerError,
        }
    }
}