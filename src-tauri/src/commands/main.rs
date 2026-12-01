use std::collections::HashMap;

use tauri::State;

use crate::entities::selected_month::SelectedMonth;
use crate::entities::setting_profile::SettingProfile;
use crate::frontend_error::FrontendError;
use crate::logic::report_creater::GeneratedFiles;
use crate::AppContext;

#[tauri::command]
pub fn get_current_setting(ctx: State<AppContext>) -> Result<SettingProfile, FrontendError> {
    Ok(ctx.setting_client.get_current()?)
}

#[tauri::command]
pub fn generate_report(
    ctx: State<AppContext>,
    profile: SettingProfile,
    selected_month: SelectedMonth,
    zip_name: String,
    free_text_values: HashMap<String, String>,
) -> Result<GeneratedFiles, FrontendError> {
    Ok(ctx
        .report_creater
        .generate(&profile, &selected_month, &zip_name, &free_text_values)?)
}

#[tauri::command]
pub fn finalize_report(
    ctx: State<AppContext>,
    paths: Vec<String>,
    preview_paths: Vec<String>,
    output_folder: String,
    zip_name: String,
    zip_pass: String,
) -> Result<String, FrontendError> {
    Ok(ctx
        .report_creater
        .finalize(&paths, &preview_paths, &output_folder, &zip_name, &zip_pass)?)
}

#[tauri::command]
pub fn cancel_report(
    ctx: State<AppContext>,
    paths: Vec<String>,
    preview_paths: Vec<String>,
) -> Result<(), FrontendError> {
    Ok(ctx.report_creater.cancel(&paths, &preview_paths)?)
}
