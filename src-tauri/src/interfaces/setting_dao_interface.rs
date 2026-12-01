use crate::entities::setting_profile::SettingProfile;
use crate::errors::repository_error::RepositoryError;

/// 設定プロファイル情報（JSONファイル）の永続化を担うインターフェース。
/// IF定義書 v0.3 のシグネチャ通り。
pub trait SettingDaoInterface {
    fn select(&self, id: &str) -> Result<SettingProfile, RepositoryError>;
    fn select_all(&self) -> Result<Vec<SettingProfile>, RepositoryError>;
    fn regist(&self, profile: SettingProfile) -> Result<(), RepositoryError>;
    fn update(&self, profile: SettingProfile) -> Result<(), RepositoryError>;
    fn delete(&self, id: &str) -> Result<(), RepositoryError>;
}
