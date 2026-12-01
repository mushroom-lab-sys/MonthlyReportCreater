use tauri::State;

use crate::entities::setting_profile::SettingProfile;
use crate::frontend_error::FrontendError;
use crate::AppContext;

#[tauri::command]
pub fn get_all_settings(ctx: State<AppContext>) -> Result<Vec<SettingProfile>, FrontendError> {
    Ok(ctx.setting_client.get_all()?)
}

#[tauri::command]
pub fn regist_setting(ctx: State<AppContext>) -> Result<SettingProfile, FrontendError> {
    Ok(ctx.setting_client.regist_new()?)
}

#[tauri::command]
pub fn copy_setting(ctx: State<AppContext>, id: String) -> Result<SettingProfile, FrontendError> {
    Ok(ctx.setting_client.duplicate(&id)?)
}

#[tauri::command]
pub fn update_setting(
    ctx: State<AppContext>,
    profile: SettingProfile,
) -> Result<(), FrontendError> {
    Ok(ctx.setting_client.update(profile)?)
}

#[tauri::command]
pub fn switch_setting(ctx: State<AppContext>, id: String) -> Result<(), FrontendError> {
    Ok(ctx.setting_client.switch(&id)?)
}

#[tauri::command]
pub fn delete_setting(ctx: State<AppContext>, id: String) -> Result<(), FrontendError> {
    Ok(ctx.setting_client.delete(&id)?)
}
