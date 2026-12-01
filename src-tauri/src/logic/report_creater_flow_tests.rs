//! 優先度2: レポート生成の流れのテスト。
//! Excel 操作・ZIP 作成・プレビュー表示は偽物(test_support)に差し替え、呼ばれた手順と書き込む値を確認する。

use super::*;
use crate::entities::setting_profile::{SettingInfo, Template};
use crate::test_support::{CallLog, FakeExcel, FakePreview, FakeZipper};

const OUT: &str = r"C:\out";
const FEB_2026: SelectedMonth = SelectedMonth::Custom {
    year: 2026,
    month: 2,
};

fn creater(log: &CallLog, fail_copy_to: Option<&str>) -> ReportCreater {
    ReportCreater::new(
        Box::new(FakeExcel {
            log: log.clone(),
            fail_copy_to: fail_copy_to.map(str::to_string),
        }),
        Box::new(FakeZipper { log: log.clone() }),
        Box::new(FakePreview { log: log.clone() }),
    )
}

fn profile(templates: Vec<Template>, output_folder: &str) -> SettingProfile {
    SettingProfile::new(SettingInfo {
        name: "テスト".to_string(),
        templates,
        output_folder: output_folder.to_string(),
        zip_file_name_template: "{M}月の月報".to_string(),
        zip_password_template: "Report_{yyyyMM}".to_string(),
        created_at: String::new(),
        updated_at: String::new(),
    })
}

fn rule(cell: &str, detail: EditRuleDetail) -> EditRule {
    EditRule::new("項目".to_string(), String::new(), cell.to_string(), detail)
}

fn template(path: &str, rules: Vec<EditRule>, preview: bool) -> Template {
    Template::new(path.to_string(), rules, preview)
}

#[test]
fn generate_copies_each_template_and_applies_rules_in_order() {
    let log = CallLog::default();
    let t1 = template(
        r"C:\tpl\点検表_{yyyyMM}.xlsx",
        vec![
            rule("B2", EditRuleDetail::MonthEnd),
            rule(
                "C3",
                EditRuleDetail::FixedText {
                    text: "済".to_string(),
                },
            ),
        ],
        false,
    );
    let t2 = template(
        r"C:\tpl\週報.xlsx",
        vec![rule("A1", EditRuleDetail::MonthStart)],
        false,
    );

    let result = creater(&log, None)
        .generate(
            &profile(vec![t1, t2], OUT),
            &FEB_2026,
            "2月の月報.zip",
            &HashMap::new(),
        )
        .unwrap();

    assert_eq!(
        result.paths,
        vec![r"C:\out\点検表_202602.xlsx", r"C:\out\週報.xlsx"]
    );
    assert!(result.preview_paths.is_empty());
    assert_eq!(
        log.entries(),
        vec![
            r"copy C:\tpl\点検表_{yyyyMM}.xlsx -> C:\out\点検表_202602.xlsx",
            r"edit C:\out\点検表_202602.xlsx []B2 = date:2026-02-28",
            r"edit C:\out\点検表_202602.xlsx []C3 = text:済",
            r"copy C:\tpl\週報.xlsx -> C:\out\週報.xlsx",
            r"edit C:\out\週報.xlsx []A1 = date:2026-02-01",
        ]
    );
}

#[test]
fn free_text_values_are_written_to_the_matching_rule() {
    let log = CallLog::default();
    let free = rule("D4", EditRuleDetail::FreeText);
    let values = HashMap::from([(free.id().to_string(), "今月は特になし".to_string())]);
    let t = template(r"C:\tpl\a.xlsx", vec![free], false);

    creater(&log, None)
        .generate(&profile(vec![t], OUT), &FEB_2026, "x.zip", &values)
        .unwrap();

    assert!(log
        .entries()
        .contains(&r"edit C:\out\a.xlsx []D4 = text:今月は特になし".to_string()));
}

#[test]
fn preview_opens_a_disposable_copy_not_the_real_file() {
    let log = CallLog::default();
    let t = template(r"C:\tpl\月報.xlsx", vec![], true);
    let result = creater(&log, None)
        .generate(&profile(vec![t], OUT), &FEB_2026, "x.zip", &HashMap::new())
        .unwrap();

    assert_eq!(result.paths, vec![r"C:\out\月報.xlsx"]);
    assert_eq!(result.preview_paths, vec![r"C:\out\preview_月報.xlsx"]);
    let entries = log.entries();
    assert!(entries.contains(&r"copy C:\out\月報.xlsx -> C:\out\preview_月報.xlsx".to_string()));
    assert!(entries.contains(&r"open C:\out\preview_月報.xlsx".to_string()));
    assert!(
        !entries.contains(&r"open C:\out\月報.xlsx".to_string()),
        "実ファイルは開かない"
    );
}

#[test]
fn invalid_settings_stop_before_any_file_operation() {
    let one = || vec![template(r"C:\tpl\a.xlsx", vec![], false)];
    let cases: Vec<(SettingProfile, &str)> = vec![
        (profile(vec![], OUT), "x.zip"),  // テンプレートなし
        (profile(one(), ""), "x.zip"),    // 出力フォルダなし
        (profile(one(), OUT), "a/b.zip"), // ZIPファイル名に使えない文字
    ];
    for (p, zip_name) in cases {
        let log = CallLog::default();
        let err = creater(&log, None)
            .generate(&p, &FEB_2026, zip_name, &HashMap::new())
            .expect_err("エラーになるはず");
        assert!(matches!(err, LogicError::Validation(_)));
        assert!(
            log.entries().is_empty(),
            "ファイル操作は行わない: {:?}",
            log.entries()
        );
    }
}

#[test]
fn missing_free_text_value_stops_generation() {
    let log = CallLog::default();
    let t = template(
        r"C:\tpl\a.xlsx",
        vec![rule("A1", EditRuleDetail::FreeText)],
        false,
    );
    let err = creater(&log, None)
        .generate(&profile(vec![t], OUT), &FEB_2026, "x.zip", &HashMap::new())
        .expect_err("エラーになるはず");
    assert!(matches!(
        err,
        LogicError::Validation(ValidationError::MissingFreeTextValue { .. })
    ));
}

#[test]
fn copy_failure_is_reported() {
    let log = CallLog::default();
    let t = template(r"C:\tpl\a.xlsx", vec![], false);
    let err = creater(&log, Some(r"C:\out\a.xlsx"))
        .generate(&profile(vec![t], OUT), &FEB_2026, "x.zip", &HashMap::new())
        .expect_err("エラーになるはず");
    assert!(matches!(err, LogicError::Repository(_)));
}

#[test]
fn finalize_zips_then_deletes_intermediate_and_preview_files() {
    let log = CallLog::default();
    let paths = vec![r"C:\out\a.xlsx".to_string(), r"C:\out\b.xlsx".to_string()];
    let previews = vec![r"C:\out\preview_a.xlsx".to_string()];
    let zip_path = creater(&log, None)
        .finalize(&paths, &previews, OUT, "2月の月報.zip", "Report_202602")
        .unwrap();

    assert_eq!(zip_path, r"C:\out\2月の月報.zip");
    assert_eq!(
        log.entries(),
        vec![
            r"zip [C:\out\a.xlsx, C:\out\b.xlsx] -> C:\out\2月の月報.zip (pass=Report_202602)",
            r"delete C:\out\a.xlsx",
            r"delete C:\out\b.xlsx",
            r"delete C:\out\preview_a.xlsx",
        ]
    );
}

#[test]
fn cancel_deletes_files_without_creating_a_zip() {
    let log = CallLog::default();
    let paths = vec![r"C:\out\a.xlsx".to_string()];
    let previews = vec![r"C:\out\preview_a.xlsx".to_string()];
    creater(&log, None).cancel(&paths, &previews).unwrap();
    let entries = log.entries();
    assert_eq!(
        entries,
        vec![r"delete C:\out\a.xlsx", r"delete C:\out\preview_a.xlsx"]
    );
    assert!(!entries.iter().any(|e| e.starts_with("zip")));
}
