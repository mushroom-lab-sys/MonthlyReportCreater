//! テスト専用の補助部品(本番ビルドには含まれない)。
//! - TempDir: テストごとの一時フォルダ(終わったら削除する)
//! - Fake*: Excel 操作・ZIP 作成・プレビュー表示の偽物。呼ばれた内容を記録するだけで、実ファイルや 7-Zip は使わない

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::errors::repository_error::RepositoryError;
use crate::interfaces::excel_client_interface::{CellValue, ExcelClientInterface};
use crate::interfaces::file_zipper_interface::FileZipperInterface;
use crate::interfaces::preview_opener_interface::PreviewOpenerInterface;

/// テストごとに作る一時フォルダ。Drop 時に中身ごと削除する
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new() -> Self {
        let path = std::env::temp_dir().join(format!("mrc-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).expect("一時フォルダを作成できません");
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// 偽物たちが呼ばれた順に操作を記録する共有ログ
#[derive(Clone, Default)]
pub struct CallLog(Arc<Mutex<Vec<String>>>);

impl CallLog {
    pub fn push(&self, entry: String) {
        self.0.lock().unwrap().push(entry);
    }

    pub fn entries(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

fn describe(value: &CellValue) -> String {
    match value {
        CellValue::Date(d) => format!("date:{d}"),
        CellValue::Text(t) => format!("text:{t}"),
    }
}

/// Excel 操作の偽物。fail_copy_to に一致する出力先へのコピーだけ失敗させられる
pub struct FakeExcel {
    pub log: CallLog,
    pub fail_copy_to: Option<String>,
}

impl ExcelClientInterface for FakeExcel {
    fn copy(&self, input_path: &str, output_path: &str) -> Result<(), RepositoryError> {
        if self.fail_copy_to.as_deref() == Some(output_path) {
            return Err(RepositoryError::IoError("コピーに失敗(テスト)".to_string()));
        }
        self.log.push(format!("copy {input_path} -> {output_path}"));
        Ok(())
    }

    fn edit(
        &self,
        file_path: &str,
        sheet_name: &str,
        cell: &str,
        value: &CellValue,
    ) -> Result<(), RepositoryError> {
        self.log.push(format!(
            "edit {file_path} [{sheet_name}]{cell} = {}",
            describe(value)
        ));
        Ok(())
    }

    fn delete(&self, file_path: &str) -> Result<(), RepositoryError> {
        self.log.push(format!("delete {file_path}"));
        Ok(())
    }
}

pub struct FakeZipper {
    pub log: CallLog,
}

impl FileZipperInterface for FakeZipper {
    fn zip(
        &self,
        file_paths: &[String],
        output_path: &str,
        password: &str,
    ) -> Result<(), RepositoryError> {
        self.log.push(format!(
            "zip [{}] -> {output_path} (pass={password})",
            file_paths.join(", ")
        ));
        Ok(())
    }
}

pub struct FakePreview {
    pub log: CallLog,
}

impl PreviewOpenerInterface for FakePreview {
    fn open(&self, path: &str) -> Result<(), RepositoryError> {
        self.log.push(format!("open {path}"));
        Ok(())
    }
}
