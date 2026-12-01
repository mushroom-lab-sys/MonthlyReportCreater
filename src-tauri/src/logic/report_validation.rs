use crate::entities::setting_profile::SettingProfile;
use crate::errors::validation_error::ValidationError;
use crate::logic::setting_validation::SettingValidation;

/// 実行（機能16）前のバリデーションをまとめたクラス（クラス図のReportValidationに対応）。
pub struct ReportValidation;

impl ReportValidation {
    pub fn validate_execution(
        profile: &SettingProfile,
        zip_file_name: &str,
    ) -> Result<(), ValidationError> {
        if profile.templates.is_empty() {
            return Err(ValidationError::NoTemplatesRegistered);
        }
        if profile.output_folder.is_empty() {
            return Err(ValidationError::OutputFolderNotSet);
        }
        SettingValidation::validate_zip_file_name(zip_file_name)?;
        Ok(())
    }
}
