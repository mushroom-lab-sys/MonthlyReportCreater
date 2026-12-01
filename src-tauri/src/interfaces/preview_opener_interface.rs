use crate::errors::repository_error::RepositoryError;

/// 生成ファイルをOSの既定アプリでプレビュー表示するインターフェース（v1.4で追加）。
pub trait PreviewOpenerInterface {
    fn open(&self, path: &str) -> Result<(), RepositoryError>;
}
