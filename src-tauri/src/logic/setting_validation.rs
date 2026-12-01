use crate::errors::validation_error::ValidationError;

/// 入力チェックをまとめたクラス（クラス図のSettingValidationに対応）。
/// RepositoryErrorとは別の、予測可能な業務ルール違反を表すValidationErrorを返す。
/// cell/day/template_path系はフロント側でも同等のチェックを行っており、
/// v0.1時点ではRust側のコマンドからは未使用（将来Rust側バリデーションを
/// コマンド経由で公開する場合に備えて残している）。
pub struct SettingValidation;

#[allow(dead_code)]
impl SettingValidation {
    pub fn validate_profile_name(name: &str) -> Result<(), ValidationError> {
        if name.trim().is_empty() {
            return Err(ValidationError::EmptyProfileName);
        }
        Ok(())
    }

    pub fn validate_output_folder(path: &str) -> Result<(), ValidationError> {
        if !std::path::Path::new(path).is_dir() {
            return Err(ValidationError::OutputFolderNotFound {
                path: path.to_string(),
            });
        }
        Ok(())
    }

    pub fn validate_cell_reference(cell: &str) -> Result<(), ValidationError> {
        if Self::is_valid_cell_reference(cell) {
            Ok(())
        } else {
            Err(ValidationError::InvalidCellReference {
                cell: cell.to_string(),
            })
        }
    }

    fn is_valid_cell_reference(cell: &str) -> bool {
        let mut chars = cell.chars().peekable();
        let mut has_letter = false;
        while let Some(&c) = chars.peek() {
            if c.is_ascii_alphabetic() {
                has_letter = true;
                chars.next();
            } else {
                break;
            }
        }
        if !has_letter {
            return false;
        }
        let mut has_digit = false;
        for c in chars {
            if c.is_ascii_digit() {
                has_digit = true;
            } else {
                return false;
            }
        }
        has_digit
    }

    pub fn validate_day(day: u32) -> Result<(), ValidationError> {
        if (1..=31).contains(&day) {
            Ok(())
        } else {
            Err(ValidationError::DayOutOfRange { day })
        }
    }

    pub fn validate_template_path(path: &str) -> Result<(), ValidationError> {
        if path.is_empty() {
            return Err(ValidationError::NoTemplatePathSelected);
        }
        let lower = path.to_lowercase();
        if lower.ends_with(".xlsx") || lower.ends_with(".xls") {
            Ok(())
        } else {
            Err(ValidationError::UnsupportedTemplateExtension {
                path: path.to_string(),
            })
        }
    }

    pub fn validate_zip_file_name(name: &str) -> Result<(), ValidationError> {
        const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];
        if name.trim().is_empty() || name.chars().any(|c| FORBIDDEN.contains(&c)) {
            Err(ValidationError::InvalidZipFileName {
                name: name.to_string(),
            })
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
#[path = "setting_validation_tests.rs"]
mod tests;
