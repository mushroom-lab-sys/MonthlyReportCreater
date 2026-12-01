use std::fs;

use chrono::NaiveDate;

use crate::errors::repository_error::RepositoryError;
use crate::interfaces::excel_client_interface::{CellValue, ExcelClientInterface};

pub struct ExcelClient;

impl ExcelClient {
    pub fn new() -> Self {
        Self
    }
}

/// Excelの日付シリアル値に変換する（1900年うるう年バグを踏まえ、1899-12-30を起点とする）。
fn to_excel_serial_date(date: NaiveDate) -> f64 {
    let epoch = NaiveDate::from_ymd_opt(1899, 12, 30).expect("valid date");
    (date - epoch).num_days() as f64
}

impl ExcelClientInterface for ExcelClient {
    fn copy(&self, input_path: &str, output_path: &str) -> Result<(), RepositoryError> {
        // バイト単位のコピーなので、書式・レイアウトは完全に維持される。
        fs::copy(input_path, output_path)?;
        Ok(())
    }

    fn edit(
        &self,
        file_path: &str,
        sheet_name: &str,
        cell: &str,
        value: &CellValue,
    ) -> Result<(), RepositoryError> {
        let mut book = umya_spreadsheet::reader::xlsx::read(std::path::Path::new(file_path))
            .map_err(|e| RepositoryError::ParseError(format!("{e:?}")))?;
        // sheet_nameが空文字の場合は先頭シートを対象にする（後方互換。v1.5で追加）
        let sheet = if sheet_name.is_empty() {
            book.get_sheet_mut(&0)
                .ok_or_else(|| RepositoryError::ParseError("シートが見つかりません".to_string()))?
        } else {
            book.get_sheet_by_name_mut(sheet_name).ok_or_else(|| {
                RepositoryError::ParseError(format!("シート「{sheet_name}」が見つかりません"))
            })?
        };
        let target_cell = sheet.get_cell_mut(cell);
        match value {
            // 数値として書き込むことで、セルに既に設定されている表示形式（日付書式等）をそのまま活かす
            CellValue::Date(date) => {
                target_cell.set_value_number(to_excel_serial_date(*date));
            }
            CellValue::Text(text) => {
                target_cell.set_value(text);
            }
        }
        umya_spreadsheet::writer::xlsx::write(&book, std::path::Path::new(file_path))
            .map_err(|e| RepositoryError::IoError(format!("{e:?}")))?;
        Ok(())
    }

    fn delete(&self, file_path: &str) -> Result<(), RepositoryError> {
        fs::remove_file(file_path)?;
        Ok(())
    }
}
