use std::path::{Path, PathBuf};
use std::process::Command;

use crate::errors::repository_error::RepositoryError;
use crate::interfaces::file_zipper_interface::FileZipperInterface;

/// 7-Zip（7z.exe）を利用してZIPを作成する。
/// -tzip形式＋-pでのパスワード指定は、7-ZipのデフォルトではZipCrypto方式になるため、
/// Windows標準の「すべて展開」でも開けるという互換性上の利点がある
/// （以前Rustのzipクレート＋AES256で実装した際の、7-Zip/WinRAR必須という
/// 互換性の懸念を解消するため、2026-11-29に変更）。
pub struct FileZipper;

impl FileZipper {
    pub fn new() -> Self {
        Self
    }

    fn resolve_seven_zip_path() -> Result<PathBuf, RepositoryError> {
        // PATHに通っていればそれを使う
        if Command::new("7z").arg("-h").output().is_ok() {
            return Ok(PathBuf::from("7z"));
        }
        // 既定のインストール先にフォールバック
        let candidates = [
            r"C:\Program Files\7-Zip\7z.exe",
            r"C:\Program Files (x86)\7-Zip\7z.exe",
        ];
        for candidate in candidates {
            if Path::new(candidate).exists() {
                return Ok(PathBuf::from(candidate));
            }
        }
        Err(RepositoryError::IoError(
            "7-Zip（7z.exe）が見つかりません。インストールされているか確認してください。"
                .to_string(),
        ))
    }
}

impl FileZipperInterface for FileZipper {
    fn zip(
        &self,
        file_paths: &[String],
        output_path: &str,
        password: &str,
    ) -> Result<(), RepositoryError> {
        let seven_zip = Self::resolve_seven_zip_path()?;

        // 既存の出力ファイルが残っていると7zが追記してしまうため、先に削除しておく
        if Path::new(output_path).exists() {
            std::fs::remove_file(output_path)?;
        }

        let output = Command::new(&seven_zip)
            .arg("a")
            .arg("-tzip")
            .arg(format!("-p{password}"))
            .arg("-y")
            .arg(output_path)
            .args(file_paths)
            .output()
            .map_err(|e| RepositoryError::IoError(format!("7-Zipの実行に失敗しました: {e}")))?;

        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stdout);
            return Err(RepositoryError::IoError(format!(
                "ZIP圧縮に失敗しました: {}",
                message.trim()
            )));
        }

        Ok(())
    }
}
