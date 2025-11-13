use crate::domain::entities::user::User;
use thiserror::Error;

pub trait UserRepository: Send + Sync {
    fn save(&self, user: &User) -> Result<(), UserRepositoryError>;
    fn find_by_id(&self, id: &str) -> Result<Option<User>, UserRepositoryError>;
}

/// Errors that can occur during user creation.
#[derive(Debug, Clone, Error)]
pub enum UserRepositoryError {
    /// User with the specified ID was not found
    #[error("User not found with id: {id}")]
    UserNotFound { id: String },

    /// Database connection or query error
    #[error("Database error: {error}")]
    DatabaseError { error: String },

    /// User already exists with the same identifier
    #[error("User already exists with id: {id}")]
    UserAlreadyExists { id: String },

    /// Invalid user data provided
    #[error("Invalid user data: {reason}")]
    InvalidUserData { reason: String },

    /// Repository operation timed out
    #[error("Repository operation timed out")]
    Timeout,
}
