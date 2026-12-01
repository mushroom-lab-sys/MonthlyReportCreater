use std::collections::HashMap;
use std::path::Path;

use chrono::{Datelike, Local, NaiveDate};
use serde::Serialize;

use crate::entities::selected_month::SelectedMonth;
use crate::entities::setting_profile::{EditRule, EditRuleDetail, SettingProfile};
use crate::errors::logic_error::LogicError;
use crate::errors::validation_error::ValidationError;
use crate::interfaces::excel_client_interface::{CellValue, ExcelClientInterface};
use crate::interfaces::file_zipper_interface::FileZipperInterface;
use crate::interfaces::preview_opener_interface::PreviewOpenerInterface;
use crate::logic::report_validation::ReportValidation;

/// 基準月選択から、実際の対象年月(year, month)を求める。
fn resolve_year_month(selected_month: &SelectedMonth) -> (i32, u32) {
    let today = Local::now().date_naive();
    match selected_month {
        SelectedMonth::Current => (today.year(), today.month()),
        SelectedMonth::Previous => shift_month(today.year(), today.month(), -1),
        SelectedMonth::Next => shift_month(today.year(), today.month(), 1),
        SelectedMonth::Custom { year, month } => (*year as i32, *month),
    }
}

fn shift_month(year: i32, month: u32, delta: i32) -> (i32, u32) {
    let zero_based = month as i32 - 1 + delta;
    let new_year = year + zero_based.div_euclid(12);
    let new_month = zero_based.rem_euclid(12) + 1;
    (new_year, new_month as u32)
}

/// その年月の末日を返す。
fn last_day_of_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = shift_month(year, month, 1);
    let first_of_next = NaiveDate::from_ymd_opt(next_year, next_month, 1).expect("valid date");
    first_of_next.pred_opt().expect("valid date").day()
}

/// 編集ルール1件から、セルに書き込む値を求める。
/// 「毎月○日」で存在しない日付（例: 2月31日）の場合は、その月の末日に丸める。
/// 「自由文字列」は、実行時にS04で入力された値（free_text_values、ルールidがキー）を使う。
fn resolve_value(
    rule: &EditRule,
    year: i32,
    month: u32,
    free_text_values: &HashMap<String, String>,
) -> Result<CellValue, LogicError> {
    match &rule.detail {
        EditRuleDetail::MonthStart => Ok(CellValue::Date(
            NaiveDate::from_ymd_opt(year, month, 1).expect("valid date"),
        )),
        EditRuleDetail::MonthEnd => {
            let day = last_day_of_month(year, month);
            Ok(CellValue::Date(
                NaiveDate::from_ymd_opt(year, month, day).expect("valid date"),
            ))
        }
        EditRuleDetail::DayOfMonth { day } => {
            let clamped = (*day).min(last_day_of_month(year, month));
            Ok(CellValue::Date(
                NaiveDate::from_ymd_opt(year, month, clamped).expect("valid date"),
            ))
        }
        EditRuleDetail::FixedText { text } => Ok(CellValue::Text(text.clone())),
        EditRuleDetail::FreeText => free_text_values
            .get(rule.id())
            .cloned()
            .map(CellValue::Text)
            .ok_or_else(|| {
                LogicError::Validation(ValidationError::MissingFreeTextValue {
                    item_name: rule.item_name.clone(),
                })
            }),
    }
}

/// テンプレートの元ファイル名に含まれる"{yyyyMM}"を、基準月の年月に置換する。
/// ZIPファイル名・ZIPパスワードのプレースホルダと同じく波括弧付きで表記する。
fn apply_yyyymm_to_file_name(file_name: &str, year: i32, month: u32) -> String {
    let yyyymm = format!("{year:04}{month:02}");
    file_name.replace("{yyyyMM}", &yyyymm)
}

/// generate()の結果。プレビュー確認後にfinalize()またはcancel()へ引き継ぐ。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedFiles {
    /// 生成された中間ファイルの絶対パス一覧（ZIP対象。finalize/cancelへそのまま渡す）
    pub paths: Vec<String>,
    /// プレビューのために開いた、使い捨てコピーの絶対パス一覧（ZIP対象ではない。
    /// 0件ならプレビュー確認は不要。finalize/cancelのどちらでも削除する必要があるため、
    /// 続けてfinalize/cancelへそのまま渡すこと）
    pub preview_paths: Vec<String>,
}

/// レポート作成の一連処理を担うクラス（クラス図のReportCreaterに対応）。
/// 生成→プレビュー確認→確定(ZIP圧縮＋中間ファイル削除) or 取消(中間ファイル削除のみ)の
/// 3段階に分かれている（v1.6で変更。プレビューを開く処理が非同期のため、ZIP圧縮・削除の前に
/// ユーザーがプレビューを確認できるよう、確定操作を挟む必要があったため）。
pub struct ReportCreater {
    excel_client: Box<dyn ExcelClientInterface + Send + Sync>,
    file_zipper: Box<dyn FileZipperInterface + Send + Sync>,
    preview_opener: Box<dyn PreviewOpenerInterface + Send + Sync>,
}

impl ReportCreater {
    pub fn new(
        excel_client: Box<dyn ExcelClientInterface + Send + Sync>,
        file_zipper: Box<dyn FileZipperInterface + Send + Sync>,
        preview_opener: Box<dyn PreviewOpenerInterface + Send + Sync>,
    ) -> Self {
        Self {
            excel_client,
            file_zipper,
            preview_opener,
        }
    }

    /// 各テンプレートをコピー・編集ルール適用する。プレビュー対象のテンプレートは、
    /// 実ファイルとは別の使い捨てコピーをこの時点で開く（実ファイルを誤って上書き保存されないため）。
    /// （ZIP圧縮・削除はまだ行わない。続けてfinalize()またはcancel()を呼ぶこと）。
    pub fn generate(
        &self,
        profile: &SettingProfile,
        selected_month: &SelectedMonth,
        zip_name: &str,
        free_text_values: &HashMap<String, String>,
    ) -> Result<GeneratedFiles, LogicError> {
        ReportValidation::validate_execution(profile, zip_name)?;

        let (year, month) = resolve_year_month(selected_month);
        let mut paths = Vec::new();
        let mut preview_paths = Vec::new();

        for template in &profile.templates {
            let original_name = Path::new(&template.template_path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| format!("{}.xlsx", template.id()));
            let file_name = apply_yyyymm_to_file_name(&original_name, year, month);
            let output_path = format!("{}\\{}", profile.output_folder, file_name);

            self.excel_client
                .copy(&template.template_path, &output_path)?;
            for rule in &template.edit_rules {
                let value = resolve_value(rule, year, month, free_text_values)?;
                self.excel_client
                    .edit(&output_path, &rule.sheet_name, &rule.cell, &value)?;
            }

            if template.preview_enabled {
                // 実ファイル（ZIP対象）を直接開くと、Excel上でうっかり上書き保存されてしまう恐れがある。
                // 別名の使い捨てコピーを開くことで、実ファイルを常に未編集のまま保つ（v1.7で変更）。
                let preview_path = format!("{}\\preview_{}", profile.output_folder, file_name);
                if self.excel_client.copy(&output_path, &preview_path).is_ok() {
                    let _ = self.preview_opener.open(&preview_path);
                    preview_paths.push(preview_path);
                }
            }

            paths.push(output_path);
        }

        Ok(GeneratedFiles {
            paths,
            preview_paths,
        })
    }

    /// プレビュー確認後、「完了」でZIP圧縮し、中間ファイル・プレビュー用コピーを削除する。
    /// 戻り値: 生成したZIPファイルの絶対パス
    pub fn finalize(
        &self,
        paths: &[String],
        preview_paths: &[String],
        output_folder: &str,
        zip_name: &str,
        zip_pass: &str,
    ) -> Result<String, LogicError> {
        let zip_output_path = format!("{output_folder}\\{zip_name}");
        self.file_zipper.zip(paths, &zip_output_path, zip_pass)?;
        for path in paths.iter().chain(preview_paths) {
            self.excel_client.delete(path)?;
        }
        Ok(zip_output_path)
    }

    /// プレビュー確認後、「取消」で中間ファイル・プレビュー用コピーを削除し、ZIPは作成しない。
    pub fn cancel(&self, paths: &[String], preview_paths: &[String]) -> Result<(), LogicError> {
        for path in paths.iter().chain(preview_paths) {
            self.excel_client.delete(path)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::apply_yyyymm_to_file_name;

    #[test]
    fn replaces_braced_placeholder_with_year_month() {
        assert_eq!(
            apply_yyyymm_to_file_name("点検表_{yyyyMM}.xlsx", 2026, 3),
            "点検表_202603.xlsx"
        );
    }

    #[test]
    fn replaces_every_occurrence() {
        assert_eq!(
            apply_yyyymm_to_file_name("{yyyyMM}_報告_{yyyyMM}.xlsx", 2026, 12),
            "202612_報告_202612.xlsx"
        );
    }

    #[test]
    fn leaves_unbraced_text_as_is() {
        // 波括弧なしの"yyyyMM"は置換しない(ファイル名中の普通の文字列として扱う)
        assert_eq!(
            apply_yyyymm_to_file_name("点検表_yyyyMM.xlsx", 2026, 3),
            "点検表_yyyyMM.xlsx"
        );
    }

    #[test]
    fn leaves_name_without_placeholder_unchanged() {
        assert_eq!(apply_yyyymm_to_file_name("月報.xlsx", 2026, 3), "月報.xlsx");
    }
}

#[cfg(test)]
#[path = "report_creater_date_tests.rs"]
mod date_tests;

#[cfg(test)]
#[path = "report_creater_flow_tests.rs"]
mod flow_tests;
