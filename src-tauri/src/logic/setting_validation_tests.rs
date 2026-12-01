//! 優先度1: 入力チェックのテスト(SettingValidation / ReportValidation)。

use super::*;
use crate::entities::setting_profile::{SettingInfo, SettingProfile, Template};
use crate::logic::report_validation::ReportValidation;
use crate::test_support::TempDir;

#[test]
fn profile_name_must_not_be_blank() {
    assert!(SettingValidation::validate_profile_name("月報").is_ok());
    for name in ["", "   ", "\t"] {
        assert!(matches!(
            SettingValidation::validate_profile_name(name),
            Err(ValidationError::EmptyProfileName)
        ));
    }
}

#[test]
fn output_folder_must_exist() {
    let dir = TempDir::new();
    assert!(SettingValidation::validate_output_folder(dir.path().to_str().unwrap()).is_ok());
    let missing = dir.file("存在しないフォルダ");
    assert!(matches!(
        SettingValidation::validate_output_folder(missing.to_str().unwrap()),
        Err(ValidationError::OutputFolderNotFound { .. })
    ));
    // ファイルはフォルダとして扱わない
    let file = dir.file("a.txt");
    std::fs::write(&file, "x").unwrap();
    assert!(SettingValidation::validate_output_folder(file.to_str().unwrap()).is_err());
}

#[test]
fn cell_reference_accepts_column_letters_then_row_digits() {
    for ok in ["A1", "B12", "AB100", "xfd1048576", "z9"] {
        assert!(
            SettingValidation::validate_cell_reference(ok).is_ok(),
            "{ok}"
        );
    }
    for ng in ["", "A", "1", "1A", "A1B", "A 1", "A-1", "Ａ１", "$A$1"] {
        assert!(
            matches!(
                SettingValidation::validate_cell_reference(ng),
                Err(ValidationError::InvalidCellReference { .. })
            ),
            "{ng}"
        );
    }
}

#[test]
fn day_must_be_between_1_and_31() {
    for ok in [1, 15, 31] {
        assert!(SettingValidation::validate_day(ok).is_ok());
    }
    for ng in [0, 32, 100] {
        assert!(matches!(
            SettingValidation::validate_day(ng),
            Err(ValidationError::DayOutOfRange { .. })
        ));
    }
}

#[test]
fn template_path_must_be_an_excel_file() {
    for ok in [r"C:\a.xlsx", r"C:\a.xls", r"C:\報告.XLSX", r"C:\b.XlS"] {
        assert!(
            SettingValidation::validate_template_path(ok).is_ok(),
            "{ok}"
        );
    }
    assert!(matches!(
        SettingValidation::validate_template_path(""),
        Err(ValidationError::NoTemplatePathSelected)
    ));
    for ng in [r"C:\a.csv", r"C:\a.xlsm", r"C:\xlsx", r"C:\a.xlsx.bak"] {
        assert!(
            matches!(
                SettingValidation::validate_template_path(ng),
                Err(ValidationError::UnsupportedTemplateExtension { .. })
            ),
            "{ng}"
        );
    }
}

#[test]
fn zip_file_name_rejects_characters_windows_does_not_allow() {
    for ok in ["2月の月報.zip", "report_202602", "月報 (2)"] {
        assert!(
            SettingValidation::validate_zip_file_name(ok).is_ok(),
            "{ok}"
        );
    }
    for ng in [
        "", "  ", r"a\b", "a/b", "a:b", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b",
    ] {
        assert!(
            matches!(
                SettingValidation::validate_zip_file_name(ng),
                Err(ValidationError::InvalidZipFileName { .. })
            ),
            "{ng}"
        );
    }
}

fn profile(templates: Vec<Template>, output_folder: &str) -> SettingProfile {
    SettingProfile::new(SettingInfo {
        name: "テスト".to_string(),
        templates,
        output_folder: output_folder.to_string(),
        zip_file_name_template: String::new(),
        zip_password_template: String::new(),
        created_at: String::new(),
        updated_at: String::new(),
    })
}

#[test]
fn execution_requires_templates_output_folder_and_valid_zip_name() {
    let one = || vec![Template::new(r"C:\a.xlsx".to_string(), vec![], false)];
    assert!(ReportValidation::validate_execution(&profile(one(), r"C:\out"), "x.zip").is_ok());
    assert!(matches!(
        ReportValidation::validate_execution(&profile(vec![], r"C:\out"), "x.zip"),
        Err(ValidationError::NoTemplatesRegistered)
    ));
    assert!(matches!(
        ReportValidation::validate_execution(&profile(one(), ""), "x.zip"),
        Err(ValidationError::OutputFolderNotSet)
    ));
    assert!(matches!(
        ReportValidation::validate_execution(&profile(one(), r"C:\out"), "a?.zip"),
        Err(ValidationError::InvalidZipFileName { .. })
    ));
}
