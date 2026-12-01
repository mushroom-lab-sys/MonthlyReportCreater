//! 優先度3: 設定の保存・切り替えのテスト。
//! 本物の SettingDao / AppStateDao で、一時フォルダの JSON ファイル(saved_settings.json / app_state.json)を読み書きする。

use super::*;
use crate::dao::app_state_dao::AppStateDao;
use crate::dao::setting_dao::SettingDao;
use crate::entities::setting_profile::{EditRule, EditRuleDetail, Template};
use crate::errors::repository_error::RepositoryError;
use crate::test_support::TempDir;

/// アプリの起動時(lib.rs)と同じ手順で、空の設定ファイルから SettingClient を作る
fn client(dir: &TempDir) -> SettingClient {
    let settings = dir.file("saved_settings.json");
    if !settings.exists() {
        std::fs::write(&settings, "[]").unwrap();
    }
    SettingClient::new(
        Box::new(SettingDao::new(settings)),
        Box::new(AppStateDao::new(dir.file("app_state.json"))),
    )
}

fn names(c: &SettingClient) -> Vec<String> {
    c.get_all().unwrap().into_iter().map(|p| p.name).collect()
}

#[test]
fn bootstrap_creates_a_default_profile_and_selects_it() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();

    let current = c.get_current().unwrap();
    assert_eq!(current.name, "デフォルト");
    assert_eq!(current.zip_file_name_template, "{M}月の月報");
    assert_eq!(current.zip_password_template, "Report_{yyyyMM}");
    assert_eq!(names(&c), vec!["デフォルト"]);

    // 2回目の起動では作り直さない
    c.bootstrap_if_needed().unwrap();
    assert_eq!(names(&c), vec!["デフォルト"]);
}

#[test]
fn bootstrap_selects_the_first_profile_when_app_state_is_missing() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    let first_id = c.get_current().unwrap().id().to_string();
    c.regist_new().unwrap();

    std::fs::remove_file(dir.file("app_state.json")).unwrap();
    c.bootstrap_if_needed().unwrap();
    assert_eq!(c.get_current().unwrap().id(), first_id);
}

#[test]
fn settings_survive_a_restart() {
    let dir = TempDir::new();
    let id = {
        let c = client(&dir);
        c.bootstrap_if_needed().unwrap();
        let mut p = c.get_current().unwrap();
        p.name = "月報用".to_string();
        p.templates = vec![Template::new(
            r"C:\tpl\点検表_{yyyyMM}.xlsx".to_string(),
            vec![EditRule::new(
                "提出日".to_string(),
                "Sheet1".to_string(),
                "B2".to_string(),
                EditRuleDetail::DayOfMonth { day: 25 },
            )],
            true,
        )];
        c.update(p.clone()).unwrap();
        p.id().to_string()
    };

    // 新しいインスタンス(=アプリの再起動)で読み直しても同じ内容
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    let p = c.get_current().unwrap();
    assert_eq!(p.id(), id);
    assert_eq!(p.name, "月報用");
    let t = &p.templates[0];
    assert_eq!(t.template_path, r"C:\tpl\点検表_{yyyyMM}.xlsx");
    assert!(t.preview_enabled);
    let r = &t.edit_rules[0];
    assert_eq!(
        (r.item_name.as_str(), r.sheet_name.as_str(), r.cell.as_str()),
        ("提出日", "Sheet1", "B2")
    );
    assert!(matches!(r.detail, EditRuleDetail::DayOfMonth { day: 25 }));
}

#[test]
fn regist_new_numbers_names_and_switches_to_the_new_profile() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();

    let a = c.regist_new().unwrap();
    let b = c.regist_new().unwrap();
    assert_eq!(a.name, "新しいプロファイル");
    assert_eq!(b.name, "新しいプロファイル (2)");
    assert_eq!(c.get_current().unwrap().id(), b.id());
    assert_eq!(
        names(&c),
        vec!["デフォルト", "新しいプロファイル", "新しいプロファイル (2)"]
    );
}

#[test]
fn duplicate_copies_contents_with_a_new_id_and_switches_to_it() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    let mut original = c.get_current().unwrap();
    original.zip_password_template = "Pass_{yyyyMM}".to_string();
    original.templates = vec![Template::new(r"C:\tpl\a.xlsx".to_string(), vec![], false)];
    c.update(original.clone()).unwrap();

    let copy1 = c.duplicate(original.id()).unwrap();
    let copy2 = c.duplicate(original.id()).unwrap();
    assert_eq!(copy1.name, "デフォルト のコピー");
    assert_eq!(copy2.name, "デフォルト のコピー (2)");
    assert_ne!(copy1.id(), original.id());
    assert_eq!(copy1.zip_password_template, "Pass_{yyyyMM}");
    assert_eq!(copy1.templates[0].template_path, r"C:\tpl\a.xlsx");
    assert_eq!(c.get_current().unwrap().id(), copy2.id());
    // 元の設定は変わらない
    assert_eq!(c.get(original.id()).unwrap().name, "デフォルト");
}

#[test]
fn update_validates_name_and_output_folder() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    let p = c.get_current().unwrap();

    let mut blank = p.clone();
    blank.name = "  ".to_string();
    assert!(matches!(
        c.update(blank),
        Err(LogicError::Validation(ValidationError::EmptyProfileName))
    ));

    let mut missing = p.clone();
    missing.output_folder = dir.file("ない").to_string_lossy().to_string();
    assert!(matches!(
        c.update(missing),
        Err(LogicError::Validation(
            ValidationError::OutputFolderNotFound { .. }
        ))
    ));

    // 存在するフォルダ、または未設定(空)なら保存でき、更新日時が新しくなる
    let mut ok = p.clone();
    ok.output_folder = dir.path().to_string_lossy().to_string();
    c.update(ok).unwrap();
    let saved = c.get(p.id()).unwrap();
    assert_eq!(saved.output_folder, dir.path().to_string_lossy());
    assert_ne!(saved.updated_at, p.updated_at);
    // 保存に失敗した内容は書き込まれていない
    assert_eq!(saved.name, "デフォルト");
}

#[test]
fn switch_changes_the_current_profile() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    let default_id = c.get_current().unwrap().id().to_string();
    c.regist_new().unwrap();

    c.switch(&default_id).unwrap();
    assert_eq!(c.get_current().unwrap().id(), default_id);
}

#[test]
fn the_last_profile_cannot_be_deleted() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    let id = c.get_current().unwrap().id().to_string();
    assert!(matches!(
        c.delete(&id),
        Err(LogicError::Validation(
            ValidationError::CannotDeleteLastProfile
        ))
    ));
    assert_eq!(names(&c), vec!["デフォルト"]);
}

#[test]
fn deleting_the_current_profile_selects_the_first_remaining_one() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    let default_id = c.get_current().unwrap().id().to_string();
    let new = c.regist_new().unwrap();

    c.delete(new.id()).unwrap();
    assert_eq!(c.get_current().unwrap().id(), default_id);
    assert_eq!(names(&c), vec!["デフォルト"]);
}

#[test]
fn deleting_another_profile_keeps_the_current_selection() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    let default_id = c.get_current().unwrap().id().to_string();
    let new = c.regist_new().unwrap();

    c.delete(&default_id).unwrap();
    assert_eq!(c.get_current().unwrap().id(), new.id());
}

#[test]
fn unknown_ids_are_reported_as_not_found() {
    let dir = TempDir::new();
    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    c.regist_new().unwrap();
    assert!(matches!(
        c.get("no-such-id"),
        Err(LogicError::Repository(RepositoryError::NotFound { .. }))
    ));
    assert!(matches!(
        c.duplicate("no-such-id"),
        Err(LogicError::Repository(RepositoryError::NotFound { .. }))
    ));
    assert!(matches!(
        c.delete("no-such-id"),
        Err(LogicError::Repository(RepositoryError::NotFound { .. }))
    ));
}

#[test]
fn settings_saved_by_older_versions_can_still_be_read() {
    // previewEnabled(v1.4)・itemName(v1.4)・sheetName(v1.5)が無い古い形式の JSON
    let dir = TempDir::new();
    std::fs::write(
        dir.file("saved_settings.json"),
        r#"[{
          "id": "old-1", "name": "旧形式", "outputFolder": "", "createdAt": "", "updatedAt": "",
          "zipFileNameTemplate": "{M}月の月報", "zipPasswordTemplate": "Report_{yyyyMM}",
          "templates": [{ "id": "t1", "templatePath": "C:\\a.xlsx",
            "editRules": [{ "id": "r1", "cell": "A1", "detail": { "type": "MonthEnd" } }] }]
        }]"#,
    )
    .unwrap();
    std::fs::write(
        dir.file("app_state.json"),
        r#"{ "currentSettingId": "old-1" }"#,
    )
    .unwrap();

    let c = client(&dir);
    c.bootstrap_if_needed().unwrap();
    let p = c.get_current().unwrap();
    assert_eq!(p.name, "旧形式");
    let t = &p.templates[0];
    assert!(!t.preview_enabled);
    assert_eq!(t.edit_rules[0].item_name, "");
    assert_eq!(t.edit_rules[0].sheet_name, "");
}

#[test]
fn a_broken_settings_file_is_reported_as_a_parse_error() {
    let dir = TempDir::new();
    std::fs::write(dir.file("saved_settings.json"), "{ 壊れたJSON").unwrap();
    let c = client(&dir);
    assert!(matches!(
        c.get_all(),
        Err(LogicError::Repository(RepositoryError::ParseError(_)))
    ));
}
