use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub current_setting_id: String,
}

impl AppState {
    pub fn new(current_setting_id: String) -> Self {
        Self { current_setting_id }
    }
}
