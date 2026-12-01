use std::fmt;

/// SettingDaoInterface / AppStateInterface で共通のエラー型。
/// 「ファイルを読み書きするだけのDao」という構造が同じ2つのInterfaceで共通化している。
#[derive(Debug)]
pub enum RepositoryError {
    NotFound { resource: String, id: String },
    IoError(String),
    ParseError(String),
}

impl RepositoryError {
    // id（固定コード）
    pub fn id(&self) -> &'static str {
        match self {
            Self::NotFound { .. } => "EC0101",
            Self::IoError(_) => "EC0102",
            Self::ParseError(_) => "EC0103",
        }
    }

    // name（表示名）
    pub fn name(&self) -> &'static str {
        match self {
            Self::NotFound { .. } => "NotFound",
            Self::IoError(_) => "IoError",
            Self::ParseError(_) => "ParseError",
        }
    }
}

// message（詳細メッセージ）。.to_string() で取得する
impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotFound { resource, id } => write!(f, "{resource}（id={id}）が見つかりません"),
            Self::IoError(detail) => write!(f, "ファイルの読み書きに失敗しました: {detail}"),
            Self::ParseError(detail) => write!(f, "ファイルの形式が不正です: {detail}"),
        }
    }
}

impl std::error::Error for RepositoryError {}

impl From<std::io::Error> for RepositoryError {
    fn from(e: std::io::Error) -> Self {
        RepositoryError::IoError(e.to_string())
    }
}

impl From<serde_json::Error> for RepositoryError {
    fn from(e: serde_json::Error) -> Self {
        RepositoryError::ParseError(e.to_string())
    }
}
