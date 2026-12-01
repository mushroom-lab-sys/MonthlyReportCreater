use std::fs;
use std::path::PathBuf;

use crate::entities::setting_profile::SettingProfile;
use crate::errors::repository_error::RepositoryError;
use crate::interfaces::setting_dao_interface::SettingDaoInterface;

/// saved_settings.json（SettingProfileの配列）を読み書きするDao。
/// ファイルパスは生成時に外から渡す（テスト時は一時ディレクトリを指定できるようにするため）。
pub struct SettingDao {
    file_path: PathBuf,
}

impl SettingDao {
    pub fn new(file_path: PathBuf) -> Self {
        Self { file_path }
    }

    fn read_all(&self) -> Result<Vec<SettingProfile>, RepositoryError> {
        let content = fs::read_to_string(&self.file_path)?;
        let profiles: Vec<SettingProfile> = serde_json::from_str(&content)?;
        Ok(profiles)
    }

    fn write_all(&self, profiles: &[SettingProfile]) -> Result<(), RepositoryError> {
        let content = serde_json::to_string_pretty(profiles)
            .map_err(|e| RepositoryError::ParseError(e.to_string()))?;
        fs::write(&self.file_path, content)?;
        Ok(())
    }
}

impl SettingDaoInterface for SettingDao {
    fn select(&self, id: &str) -> Result<SettingProfile, RepositoryError> {
        self.read_all()?
            .into_iter()
            .find(|p| p.id() == id)
            .ok_or_else(|| RepositoryError::NotFound {
                resource: "設定プロファイル".to_string(),
                id: id.to_string(),
            })
    }

    fn select_all(&self) -> Result<Vec<SettingProfile>, RepositoryError> {
        self.read_all()
    }

    fn regist(&self, profile: SettingProfile) -> Result<(), RepositoryError> {
        let mut profiles = self.read_all()?;
        profiles.push(profile);
        self.write_all(&profiles)
    }

    fn update(&self, profile: SettingProfile) -> Result<(), RepositoryError> {
        let mut profiles = self.read_all()?;
        let index = profiles
            .iter()
            .position(|p| p.id() == profile.id())
            .ok_or_else(|| RepositoryError::NotFound {
                resource: "設定プロファイル".to_string(),
                id: profile.id().to_string(),
            })?;
        profiles[index] = profile;
        self.write_all(&profiles)
    }

    fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut profiles = self.read_all()?;
        let index = profiles.iter().position(|p| p.id() == id).ok_or_else(|| {
            RepositoryError::NotFound {
                resource: "設定プロファイル".to_string(),
                id: id.to_string(),
            }
        })?;
        // 「常に1件以上」の制約はここでは守らない（SettingClientの責務）。
        profiles.remove(index);
        self.write_all(&profiles)
    }
}
