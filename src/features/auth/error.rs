use crate::core::error::AppError;

#[derive(Debug)]
pub enum AuthError {
    InvalidCredentials,
    UserBlocked,
    UserExists,
    UserNotFound,
    PasswordMismatch,
    ValidationError(String),
    InternalError,
}

impl From<AuthError> for AppError {
    fn from(err: AuthError) -> Self {
        match err {
            AuthError::InvalidCredentials => AppError::Unauthorized("Invalid username or password".to_string()),
            AuthError::UserBlocked => AppError::Forbidden("User account is blocked".to_string()),
            AuthError::UserExists => AppError::Conflict("Username already exists".to_string()),
            AuthError::UserNotFound => AppError::NotFound("User not found".to_string()),
            AuthError::PasswordMismatch => AppError::BadRequest("Passwords do not match".to_string()),
            AuthError::ValidationError(msg) => AppError::BadRequest(msg),
            AuthError::InternalError => AppError::InternalServerError,
        }
    }
}