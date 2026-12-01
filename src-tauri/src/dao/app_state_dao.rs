use std::fs;
use std::path::PathBuf;

use crate::entities::app_state::AppState;
use crate::errors::repository_error::RepositoryError;
use crate::interfaces::app_state_interface::AppStateInterface;

/// app_state.json（AppState 1件のみ）を読み書きするDao。
pub struct AppStateDao {
    file_path: PathBuf,
}

impl AppStateDao {
    pub fn new(file_path: PathBuf) -> Self {
        Self { file_path }
    }
}

impl AppStateInterface for AppStateDao {
    fn select(&self) -> Result<AppState, RepositoryError> {
        let content = fs::read_to_string(&self.file_path)?;
        let state: AppState = serde_json::from_str(&content)?;
        Ok(state)
    }

    fn update(&self, status: AppState) -> Result<(), RepositoryError> {
        let content = serde_json::to_string_pretty(&status)
            .map_err(|e| RepositoryError::ParseError(e.to_string()))?;
        fs::write(&self.file_path, content)?;
        Ok(())
    }
}
