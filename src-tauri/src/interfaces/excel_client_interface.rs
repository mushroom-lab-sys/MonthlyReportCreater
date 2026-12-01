use chrono::NaiveDate;

use crate::errors::repository_error::RepositoryError;

/// セルに書き込む値。日付はExcelの日付シリアル値（数値）として書き込むことで、
/// セルに既に設定されている表示形式（日付書式など）をそのまま活かす（v1.6で追加）。
/// 文字列として書き込むと、既存の表示形式が無視されてしまうため区別している。
pub enum CellValue {
    Date(NaiveDate),
    Text(String),
}

/// Excelファイルの操作（コピー・セル編集・削除）を担うインターフェース。
/// クラス図のシグネチャをもとに、戻り値をResultにしている
/// （Setting/AppStateと同様、ファイルI/Oを伴うため失敗し得る）。
pub trait ExcelClientInterface {
    fn copy(&self, input_path: &str, output_path: &str) -> Result<(), RepositoryError>;
    /// sheet_nameが空文字の場合は先頭シートを対象にする（v1.5で追加）
    fn edit(
        &self,
        file_path: &str,
        sheet_name: &str,
        cell: &str,
        value: &CellValue,
    ) -> Result<(), RepositoryError>;
    fn delete(&self, file_path: &str) -> Result<(), RepositoryError>;
}
