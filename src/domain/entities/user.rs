/// Complete Domain Entity and Validation following Hexagonal Architecture principles
use std::fmt::{Display, Formatter};
use thiserror::Error;
use uuid::Uuid;

/// A uniquely identifiable user within the domain.
/// This is a rich domain entity that encapsulates business rules and invariants.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct User {
    id: UserId,
    email: EmailAddress,
    name: UserName,
}

impl User {
    /// Creates a new User from validated domain objects.
    /// The ID should be provided by the domain service or repository.
    pub fn new(id: UserId, email: EmailAddress, name: UserName) -> Self {
        Self { id, email, name }
    }

    /// Creates a User from a creation request with a generated ID.
    /// This is typically used by domain services.
    pub fn from_request(request: CreateUserRequest) -> Self {
        Self {
            id: UserId::generate(),
            email: request.email,
            name: request.name,
        }
    }

    /// Updates the user's email address.
    /// Returns an error if the new email is the same as the current one.
    pub fn change_email(&mut self, new_email: EmailAddress) -> Result<(), UserError> {
        if self.email == new_email {
            return Err(UserError::EmailUnchanged);
        }
        self.email = new_email;
        Ok(())
    }

    /// Updates the user's name.
    /// Returns an error if the new name is the same as the current one.
    pub fn change_name(&mut self, new_name: UserName) -> Result<(), UserError> {
        if self.name == new_name {
            return Err(UserError::NameUnchanged);
        }
        self.name = new_name;
        Ok(())
    }

    /// Checks if the user has a specific email address.
    pub fn has_email(&self, email: &EmailAddress) -> bool {
        &self.email == email
    }

    // Getters
    pub fn id(&self) -> &UserId {
        &self.id
    }

    pub fn email(&self) -> &EmailAddress {
        &self.email
    }

    pub fn name(&self) -> &UserName {
        &self.name
    }
}

/// Domain-specific User ID value object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserId(Uuid);

impl UserId {
    /// Generates a new unique user ID.
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Creates a UserId from a string representation.
    pub fn from_string(id: &str) -> Result<Self, UserIdError> {
        Uuid::parse_str(id)
            .map(Self)
            .map_err(|_| UserIdError::INVALID_FORMAT)
    }

    /// Returns the string representation of the ID.
    pub fn to_string(&self) -> String {
        self.0.to_string()
    }

    /// Returns the inner UUID.
    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Display for UserId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Debug, Error)]
#[error("invalid user ID format")]
pub struct UserIdError {
    #[source]
    source: Option<uuid::Error>,
}

impl UserIdError {
    const INVALID_FORMAT: Self = Self { source: None };
}

/// A validated and formatted user name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UserName(String);

impl UserName {
    /// Creates a new UserName after validation.
    /// Trims whitespace and ensures the name is not empty.
    pub fn new(raw: &str) -> Result<Self, UserNameError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            Err(UserNameError::Empty)
        } else if trimmed.len() > 100 {
            Err(UserNameError::TooLong)
        } else if trimmed.len() < 2 {
            Err(UserNameError::TooShort)
        } else {
            Ok(Self(trimmed.to_string()))
        }
    }

    /// Returns the name as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the length of the name.
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl Display for UserName {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Debug, Error)]
pub enum UserNameError {
    #[error("user name cannot be empty")]
    Empty,
    #[error("user name cannot be longer than 100 characters")]
    TooLong,
    #[error("user name must be at least 2 characters long")]
    TooShort,
}

/// A valid email address value object.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EmailAddress(String);

impl EmailAddress {
    /// Creates a new EmailAddress after validation.
    pub fn new(raw: &str) -> Result<Self, EmailAddressError> {
        let trimmed = raw.trim().to_lowercase();
        Self::validate_email_address(&trimmed)?;
        Ok(Self(trimmed))
    }

    /// Returns the email address as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Validates the email address format.
    fn validate_email_address(email: &str) -> Result<(), EmailAddressError> {
        if email.is_empty() {
            return Err(EmailAddressError::Empty);
        }

        // Basic email validation - in production, use a proper email validation library
        if !email.contains('@') {
            return Err(EmailAddressError::InvalidFormat {
                invalid_email: email.to_string(),
            });
        }

        let parts: Vec<&str> = email.split('@').collect();
        if parts.len() != 2 {
            return Err(EmailAddressError::InvalidFormat {
                invalid_email: email.to_string(),
            });
        }

        let (local, domain) = (parts[0], parts[1]);
        if local.is_empty() || domain.is_empty() {
            return Err(EmailAddressError::InvalidFormat {
                invalid_email: email.to_string(),
            });
        }

        if !domain.contains('.') {
            return Err(EmailAddressError::InvalidFormat {
                invalid_email: email.to_string(),
            });
        }

        Ok(())
    }
}

impl Display for EmailAddress {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Debug, Error)]
pub enum EmailAddressError {
    #[error("email address cannot be empty")]
    Empty,
    #[error("'{invalid_email}' is not a valid email address")]
    InvalidFormat { invalid_email: String },
}

/// The fields required by the domain to create a User.
/// This represents the data transfer object for user creation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateUserRequest {
    pub email: EmailAddress,
    pub name: UserName,
}

impl CreateUserRequest {
    /// Creates a new user creation request.
    pub fn new(email: EmailAddress, name: UserName) -> Self {
        Self { email, name }
    }

    /// Creates a user creation request from raw strings with validation.
    pub fn from_raw(email: &str, name: &str) -> Result<Self, CreateUserRequestError> {
        let email = EmailAddress::new(email).map_err(CreateUserRequestError::InvalidEmail)?;
        let name = UserName::new(name).map_err(CreateUserRequestError::InvalidName)?;

        Ok(Self::new(email, name))
    }

    /// Returns the email address.
    pub fn email(&self) -> &EmailAddress {
        &self.email
    }

    /// Returns the user name.
    pub fn name(&self) -> &UserName {
        &self.name
    }
}

#[derive(Debug, Clone, Error)]
pub enum CreateUserRequestError {
    #[error("invalid email: {0}")]
    InvalidEmail(#[from] EmailAddressError),
    #[error("invalid name: {0}")]
    InvalidName(#[from] UserNameError),
}

/// Errors that can occur during user creation.
#[derive(Debug, Clone, Error)]
pub enum CreateUserError {
    #[error("user creation request is invalid: {0}")]
    InvalidRequest(#[from] CreateUserRequestError),
    #[error("user operation failed: {0}")]
    UserError(#[from] UserError),
}

/// Domain errors related to User operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UserError {
    #[error("user with email '{email}' already exists")]
    EmailAlreadyExists { email: String },
    #[error("user with ID '{id}' not found")]
    NotFound { id: String },
    #[error("new email address is the same as current email")]
    EmailUnchanged,
    #[error("new name is the same as current name")]
    NameUnchanged,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_creation() {
        let email = EmailAddress::new("test@example.com").unwrap();
        let name = UserName::new("John Doe").unwrap();
        let user_id = UserId::generate();

        let user = User::new(user_id.clone(), email.clone(), name.clone());

        assert_eq!(user.id(), &user_id);
        assert_eq!(user.email(), &email);
        assert_eq!(user.name(), &name);
    }

    #[test]
    fn test_user_from_request() {
        let email = EmailAddress::new("test@example.com").unwrap();
        let name = UserName::new("John Doe").unwrap();
        let request = CreateUserRequest::new(email.clone(), name.clone());

        let user = User::from_request(request);

        assert_eq!(user.email(), &email);
        assert_eq!(user.name(), &name);
    }

    #[test]
    fn test_email_validation() {
        assert!(EmailAddress::new("valid@example.com").is_ok());
        assert!(EmailAddress::new("invalid.email").is_err());
        assert!(EmailAddress::new("").is_err());
        assert!(EmailAddress::new("@example.com").is_err());
        assert!(EmailAddress::new("user@").is_err());
    }

    #[test]
    fn test_username_validation() {
        assert!(UserName::new("Valid Name").is_ok());
        assert!(UserName::new("").is_err());
        assert!(UserName::new("A").is_err()); // Too short
        assert!(UserName::new(&"A".repeat(101)).is_err()); // Too long
    }

    #[test]
    fn test_user_change_email() {
        let email = EmailAddress::new("test@example.com").unwrap();
        let name = UserName::new("John Doe").unwrap();
        let user_id = UserId::generate();
        let mut user = User::new(user_id, email, name);

        let new_email = EmailAddress::new("new@example.com").unwrap();
        assert!(user.change_email(new_email.clone()).is_ok());
        assert_eq!(user.email(), &new_email);

        // Changing to same email should fail
        assert!(user.change_email(new_email).is_err());
    }
}
