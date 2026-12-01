use std::collections::HashSet;

use crate::entities::app_state::AppState;
use crate::entities::setting_profile::{SettingInfo, SettingProfile};
use crate::errors::logic_error::LogicError;
use crate::errors::validation_error::ValidationError;
use crate::interfaces::app_state_interface::AppStateInterface;
use crate::interfaces::setting_dao_interface::SettingDaoInterface;
use crate::logic::setting_validation::SettingValidation;

const DEFAULT_ZIP_FILE_NAME_TEMPLATE: &str = "{M}月の月報";
const DEFAULT_ZIP_PASSWORD_TEMPLATE: &str = "Report_{yyyyMM}";

fn current_timestamp() -> String {
    chrono::Local::now().to_rfc3339()
}

fn generate_unique_name(base: &str, existing: &[SettingProfile]) -> String {
    let names: HashSet<&str> = existing.iter().map(|p| p.name.as_str()).collect();
    if !names.contains(base) {
        return base.to_string();
    }
    let mut n = 2;
    loop {
        let candidate = format!("{base} ({n})");
        if !names.contains(candidate.as_str()) {
            return candidate;
        }
        n += 1;
    }
}

/// 設定プロファイル・アプリ状態に関する業務ロジックを担うクラス（クラス図のSettingClientに対応）。
/// SettingDaoInterface / AppStateInterface という「保存方法の契約」を呼び出す側であり、
/// 「常に1件以上」のような業務ルールはここで守る（Interface側には持たせない）。
pub struct SettingClient {
    setting_dao: Box<dyn SettingDaoInterface + Send + Sync>,
    app_state_dao: Box<dyn AppStateInterface + Send + Sync>,
}

impl SettingClient {
    pub fn new(
        setting_dao: Box<dyn SettingDaoInterface + Send + Sync>,
        app_state_dao: Box<dyn AppStateInterface + Send + Sync>,
    ) -> Self {
        Self {
            setting_dao,
            app_state_dao,
        }
    }

    pub fn get_current(&self) -> Result<SettingProfile, LogicError> {
        let state = self.app_state_dao.select()?;
        Ok(self.setting_dao.select(&state.current_setting_id)?)
    }

    pub fn get(&self, id: &str) -> Result<SettingProfile, LogicError> {
        Ok(self.setting_dao.select(id)?)
    }

    pub fn get_all(&self) -> Result<Vec<SettingProfile>, LogicError> {
        Ok(self.setting_dao.select_all()?)
    }

    /// 機能20: 新規作成（空のプロファイル、自動採番、作成後は自動的に選択中へ切替）
    pub fn regist_new(&self) -> Result<SettingProfile, LogicError> {
        let existing = self.setting_dao.select_all()?;
        let name = generate_unique_name("新しいプロファイル", &existing);
        let now = current_timestamp();
        let profile = SettingProfile::new(SettingInfo {
            name,
            templates: vec![],
            output_folder: String::new(),
            zip_file_name_template: DEFAULT_ZIP_FILE_NAME_TEMPLATE.to_string(),
            zip_password_template: DEFAULT_ZIP_PASSWORD_TEMPLATE.to_string(),
            created_at: now.clone(),
            updated_at: now,
        });
        self.setting_dao.regist(profile.clone())?;
        self.switch(profile.id())?;
        Ok(profile)
    }

    /// 機能12: プロファイルの複製（永続化済みデータを複製、自動採番、作成後は自動的に選択中へ切替）
    pub fn duplicate(&self, id: &str) -> Result<SettingProfile, LogicError> {
        let original = self.setting_dao.select(id)?;
        let existing = self.setting_dao.select_all()?;
        let base_name = format!("{} のコピー", original.name);
        let name = generate_unique_name(&base_name, &existing);
        let now = current_timestamp();
        let duplicated = SettingProfile::new(SettingInfo {
            name,
            templates: original.templates.clone(),
            output_folder: original.output_folder.clone(),
            zip_file_name_template: original.zip_file_name_template.clone(),
            zip_password_template: original.zip_password_template.clone(),
            created_at: now.clone(),
            updated_at: now,
        });
        self.setting_dao.regist(duplicated.clone())?;
        self.switch(duplicated.id())?;
        Ok(duplicated)
    }

    /// 機能11/19: S03の保存（確定）。プロファイル名・出力先・テンプレート一覧などをまとめて更新する。
    pub fn update(&self, mut profile: SettingProfile) -> Result<(), LogicError> {
        SettingValidation::validate_profile_name(&profile.name)?;
        if !profile.output_folder.is_empty() {
            SettingValidation::validate_output_folder(&profile.output_folder)?;
        }
        profile.updated_at = current_timestamp();
        Ok(self.setting_dao.update(profile)?)
    }

    /// 機能14: プロファイル切替（値のコピーは発生しない）
    pub fn switch(&self, id: &str) -> Result<(), LogicError> {
        Ok(self.app_state_dao.update(AppState::new(id.to_string()))?)
    }

    /// 機能15: プロファイル削除（最後の1件は削除不可。この制約はここで守る）
    pub fn delete(&self, id: &str) -> Result<(), LogicError> {
        let profiles = self.setting_dao.select_all()?;
        if profiles.len() <= 1 {
            return Err(LogicError::Validation(
                ValidationError::CannotDeleteLastProfile,
            ));
        }
        self.setting_dao.delete(id)?;

        let state = self.app_state_dao.select()?;
        if state.current_setting_id == id {
            if let Some(first) = self.setting_dao.select_all()?.first() {
                self.switch(first.id())?;
            }
        }
        Ok(())
    }

    /// 初回起動時のブートストラップ。saved_settings.jsonが空/未作成の場合、
    /// デフォルトプロファイルを1件作成し、app_state.jsonをそれに向ける。
    pub fn bootstrap_if_needed(&self) -> Result<(), LogicError> {
        let needs_bootstrap = match self.setting_dao.select_all() {
            Ok(profiles) => profiles.is_empty(),
            Err(_) => true,
        };

        if needs_bootstrap {
            let now = current_timestamp();
            let profile = SettingProfile::new(SettingInfo {
                name: "デフォルト".to_string(),
                templates: vec![],
                output_folder: String::new(),
                zip_file_name_template: DEFAULT_ZIP_FILE_NAME_TEMPLATE.to_string(),
                zip_password_template: DEFAULT_ZIP_PASSWORD_TEMPLATE.to_string(),
                created_at: now.clone(),
                updated_at: now,
            });
            self.setting_dao.regist(profile.clone())?;
            self.app_state_dao
                .update(AppState::new(profile.id().to_string()))?;
        } else if self.app_state_dao.select().is_err() {
            // saved_settings.jsonはあるがapp_state.jsonが無い/壊れている場合、先頭を選択中にする
            if let Some(first) = self.setting_dao.select_all()?.first() {
                self.app_state_dao
                    .update(AppState::new(first.id().to_string()))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "setting_client_tests.rs"]
mod tests;
