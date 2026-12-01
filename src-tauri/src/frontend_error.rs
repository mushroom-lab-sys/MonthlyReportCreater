use serde::Serialize;

use crate::errors::logic_error::LogicError;
use crate::errors::repository_error::RepositoryError;
use crate::errors::validation_error::ValidationError;

/// Tauriコマンド境界で、あらゆるRustのエラー型をこの形に変換してフロントへ返す。
/// フロントはこのid/name/messageだけを知っていればよく、Rust内部のエラー型を意識しない。
#[derive(Debug, Serialize)]
pub struct FrontendError {
    pub id: String,
    pub name: String,
    pub message: String,
}

impl From<RepositoryError> for FrontendError {
    fn from(e: RepositoryError) -> Self {
        FrontendError {
            id: e.id().to_string(),
            name: e.name().to_string(),
            message: e.to_string(),
        }
    }
}

impl From<ValidationError> for FrontendError {
    fn from(e: ValidationError) -> Self {
        FrontendError {
            id: e.id().to_string(),
            name: e.name().to_string(),
            message: e.to_string(),
        }
    }
}

impl From<LogicError> for FrontendError {
    fn from(e: LogicError) -> Self {
        FrontendError {
            id: e.id().to_string(),
            name: e.name().to_string(),
            message: e.to_string(),
        }
    }
}
