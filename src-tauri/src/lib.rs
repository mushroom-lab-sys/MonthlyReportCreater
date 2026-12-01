mod clients;
mod commands;
mod dao;
mod entities;
mod errors;
mod frontend_error;
mod interfaces;
mod logic;
#[cfg(test)]
mod test_support;

use std::path::PathBuf;

use clients::excel_client::ExcelClient;
use clients::file_zipper::FileZipper;
use clients::preview_opener::PreviewOpener;
use dao::app_state_dao::AppStateDao;
use dao::setting_dao::SettingDao;
use logic::report_creater::ReportCreater;
use logic::setting_client::SettingClient;
use tauri::Manager;

/// アプリ全体で共有する、Logic層のインスタンス一式。
pub struct AppContext {
    pub setting_client: SettingClient,
    pub report_creater: ReportCreater,
}

fn settings_dir() -> PathBuf {
    let local_app_data = std::env::var("LOCALAPPDATA").expect("LOCALAPPDATA が見つかりません");
    PathBuf::from(local_app_data).join("MonthlyReportCreater")
}

/// PreviewOpenerの生成にAppHandleが必要なため、.setup()内（AppHandleが取得できるタイミング）で呼ぶ。
fn build_app_context(app_handle: tauri::AppHandle) -> AppContext {
    let dir = settings_dir();
    std::fs::create_dir_all(&dir).expect("設定ディレクトリの作成に失敗しました");

    let saved_settings_path = dir.join("saved_settings.json");
    if !saved_settings_path.exists() {
        std::fs::write(&saved_settings_path, "[]")
            .expect("saved_settings.json の初期化に失敗しました");
    }

    let setting_dao = SettingDao::new(saved_settings_path);
    let app_state_dao = AppStateDao::new(dir.join("app_state.json"));
    let setting_client = SettingClient::new(Box::new(setting_dao), Box::new(app_state_dao));
    setting_client
        .bootstrap_if_needed()
        .expect("初回起動時のブートストラップに失敗しました");

    let excel_client = ExcelClient::new();
    let file_zipper = FileZipper::new();
    let preview_opener = PreviewOpener::new(app_handle);
    let report_creater = ReportCreater::new(
        Box::new(excel_client),
        Box::new(file_zipper),
        Box::new(preview_opener),
    );

    AppContext {
        setting_client,
        report_creater,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(build_app_context(handle));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::main::get_current_setting,
            commands::main::generate_report,
            commands::main::finalize_report,
            commands::main::cancel_report,
            commands::setting::get_all_settings,
            commands::setting::regist_setting,
            commands::setting::copy_setting,
            commands::setting::update_setting,
            commands::setting::switch_setting,
            commands::setting::delete_setting,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
