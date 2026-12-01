//! 優先度1: 基準月・日付の計算のテスト。
//! 間違えると毎月の報告の中身が誤るため、年またぎ・うるう年・存在しない日付などの境界を重点的に確認する。

use super::*;

fn rule(detail: EditRuleDetail) -> EditRule {
    EditRule::new("項目".to_string(), String::new(), "A1".to_string(), detail)
}

fn date_of(value: CellValue) -> NaiveDate {
    match value {
        CellValue::Date(d) => d,
        CellValue::Text(t) => panic!("日付ではなく文字列でした: {t}"),
    }
}

fn text_of(value: CellValue) -> String {
    match value {
        CellValue::Text(t) => t,
        CellValue::Date(d) => panic!("文字列ではなく日付でした: {d}"),
    }
}

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn shift_month_crosses_year_boundaries() {
    assert_eq!(shift_month(2026, 1, -1), (2025, 12));
    assert_eq!(shift_month(2026, 12, 1), (2027, 1));
    assert_eq!(shift_month(2026, 6, 0), (2026, 6));
    assert_eq!(shift_month(2026, 3, -15), (2024, 12));
    assert_eq!(shift_month(2026, 11, 14), (2028, 1));
}

#[test]
fn last_day_of_month_handles_leap_years() {
    assert_eq!(last_day_of_month(2024, 2), 29); // うるう年
    assert_eq!(last_day_of_month(2026, 2), 28);
    assert_eq!(last_day_of_month(2000, 2), 29); // 400で割り切れる年はうるう年
    assert_eq!(last_day_of_month(2100, 2), 28); // 100で割り切れる年はうるう年ではない
    assert_eq!(last_day_of_month(2026, 4), 30);
    assert_eq!(last_day_of_month(2026, 12), 31);
}

#[test]
fn custom_month_is_used_as_is() {
    let selected = SelectedMonth::Custom {
        year: 2025,
        month: 7,
    };
    assert_eq!(resolve_year_month(&selected), (2025, 7));
}

#[test]
fn previous_and_next_are_one_month_from_current() {
    let (y, m) = resolve_year_month(&SelectedMonth::Current);
    assert_eq!(
        resolve_year_month(&SelectedMonth::Previous),
        shift_month(y, m, -1)
    );
    assert_eq!(
        resolve_year_month(&SelectedMonth::Next),
        shift_month(y, m, 1)
    );
}

#[test]
fn month_start_and_month_end() {
    let none = HashMap::new();
    let start = rule(EditRuleDetail::MonthStart);
    let end = rule(EditRuleDetail::MonthEnd);
    assert_eq!(
        date_of(resolve_value(&start, 2026, 2, &none).unwrap()),
        d(2026, 2, 1)
    );
    assert_eq!(
        date_of(resolve_value(&end, 2026, 2, &none).unwrap()),
        d(2026, 2, 28)
    );
    assert_eq!(
        date_of(resolve_value(&end, 2024, 2, &none).unwrap()),
        d(2024, 2, 29)
    );
    assert_eq!(
        date_of(resolve_value(&end, 2026, 12, &none).unwrap()),
        d(2026, 12, 31)
    );
}

#[test]
fn day_of_month_is_clamped_to_the_last_day() {
    let none = HashMap::new();
    let day = |n| rule(EditRuleDetail::DayOfMonth { day: n });
    assert_eq!(
        date_of(resolve_value(&day(15), 2026, 6, &none).unwrap()),
        d(2026, 6, 15)
    );
    // 存在しない日付は、その月の末日に丸める
    assert_eq!(
        date_of(resolve_value(&day(31), 2026, 2, &none).unwrap()),
        d(2026, 2, 28)
    );
    assert_eq!(
        date_of(resolve_value(&day(30), 2024, 2, &none).unwrap()),
        d(2024, 2, 29)
    );
    assert_eq!(
        date_of(resolve_value(&day(31), 2026, 4, &none).unwrap()),
        d(2026, 4, 30)
    );
    assert_eq!(
        date_of(resolve_value(&day(31), 2026, 5, &none).unwrap()),
        d(2026, 5, 31)
    );
}

#[test]
fn fixed_text_is_written_as_text() {
    let r = rule(EditRuleDetail::FixedText {
        text: "提出済み".to_string(),
    });
    assert_eq!(
        text_of(resolve_value(&r, 2026, 2, &HashMap::new()).unwrap()),
        "提出済み"
    );
}

#[test]
fn free_text_uses_the_value_entered_for_that_rule() {
    let r = rule(EditRuleDetail::FreeText);
    let values = HashMap::from([(r.id().to_string(), "特記事項なし".to_string())]);
    assert_eq!(
        text_of(resolve_value(&r, 2026, 2, &values).unwrap()),
        "特記事項なし"
    );
}

#[test]
fn free_text_without_a_value_is_an_error() {
    let r = rule(EditRuleDetail::FreeText);
    let err = resolve_value(&r, 2026, 2, &HashMap::new())
        .err()
        .expect("エラーになるはず");
    assert!(matches!(
        err,
        LogicError::Validation(ValidationError::MissingFreeTextValue { .. })
    ));
}
