use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::errors::repository_error::RepositoryError;
use crate::interfaces::preview_opener_interface::PreviewOpenerInterface;

pub struct PreviewOpener {
    app_handle: AppHandle,
}

impl PreviewOpener {
    pub fn new(app_handle: AppHandle) -> Self {
        Self { app_handle }
    }
}

impl PreviewOpenerInterface for PreviewOpener {
    fn open(&self, path: &str) -> Result<(), RepositoryError> {
        self.app_handle
            .opener()
            .open_path(path, None::<&str>)
            .map_err(|e| RepositoryError::IoError(e.to_string()))
    }
}
