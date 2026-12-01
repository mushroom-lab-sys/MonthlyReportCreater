use crate::errors::repository_error::RepositoryError;

/// 複数ファイルをパスワード付きZIPにまとめるインターフェース。
pub trait FileZipperInterface {
    fn zip(
        &self,
        file_paths: &[String],
        output_path: &str,
        password: &str,
    ) -> Result<(), RepositoryError>;
}
