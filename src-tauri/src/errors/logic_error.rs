use std::fmt;

use super::repository_error::RepositoryError;
use super::validation_error::ValidationError;

/// Logic層（SettingClient・ReportCreaterなど）が、複数のInterfaceを呼び出す際に
/// 発生しうる複数のエラー型（RepositoryError / ValidationError）を1つにまとめる。
#[derive(Debug)]
pub enum LogicError {
    Repository(RepositoryError),
    Validation(ValidationError),
}

impl LogicError {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Repository(e) => e.id(),
            Self::Validation(e) => e.id(),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Repository(e) => e.name(),
            Self::Validation(e) => e.name(),
        }
    }
}

impl fmt::Display for LogicError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Repository(e) => write!(f, "{e}"),
            Self::Validation(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for LogicError {}

impl From<RepositoryError> for LogicError {
    fn from(e: RepositoryError) -> Self {
        LogicError::Repository(e)
    }
}

impl From<ValidationError> for LogicError {
    fn from(e: ValidationError) -> Self {
        LogicError::Validation(e)
    }
}
