use crate::entities::app_state::AppState;
use crate::errors::repository_error::RepositoryError;

/// アプリ状態（現在選択中の設定プロファイルID）を保持するインターフェース。
/// AppStateは常に1件のみのシングルトンのため、idによる検索は行わない。
pub trait AppStateInterface {
    fn select(&self) -> Result<AppState, RepositoryError>;
    fn update(&self, status: AppState) -> Result<(), RepositoryError>;
}
