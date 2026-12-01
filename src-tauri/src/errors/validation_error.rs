use std::fmt;

/// 入力チェック・業務ルール違反を表すエラー型。
/// RepositoryError（ファイルI/O等、予測不可能な失敗）とは概念的に分離している。
/// 予測可能・分類可能な失敗だが、処理をブロックする点では同じ「Error」として扱う
/// （Warningという名前は、処理を続行できる印象を与えるため採用しない）。
#[derive(Debug)]
pub enum ValidationError {
    EmptyProfileName,
    OutputFolderNotFound { path: String },
    InvalidCellReference { cell: String },
    DayOutOfRange { day: u32 },
    UnsupportedTemplateExtension { path: String },
    NoTemplatePathSelected,
    NoTemplatesRegistered,
    OutputFolderNotSet,
    InvalidZipFileName { name: String },
    CustomMonthNotSpecified,
    CannotDeleteLastProfile,
    MissingFreeTextValue { item_name: String },
}

impl ValidationError {
    pub fn id(&self) -> &'static str {
        match self {
            Self::EmptyProfileName => "EC0201",
            Self::OutputFolderNotFound { .. } => "EC0202",
            Self::InvalidCellReference { .. } => "EC0203",
            Self::DayOutOfRange { .. } => "EC0204",
            Self::UnsupportedTemplateExtension { .. } => "EC0205",
            Self::NoTemplatePathSelected => "EC0206",
            Self::NoTemplatesRegistered => "EC0207",
            Self::OutputFolderNotSet => "EC0208",
            Self::InvalidZipFileName { .. } => "EC0209",
            Self::CustomMonthNotSpecified => "EC0210",
            Self::CannotDeleteLastProfile => "EC0211",
            Self::MissingFreeTextValue { .. } => "EC0212",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::EmptyProfileName => "EmptyProfileName",
            Self::OutputFolderNotFound { .. } => "OutputFolderNotFound",
            Self::InvalidCellReference { .. } => "InvalidCellReference",
            Self::DayOutOfRange { .. } => "DayOutOfRange",
            Self::UnsupportedTemplateExtension { .. } => "UnsupportedTemplateExtension",
            Self::NoTemplatePathSelected => "NoTemplatePathSelected",
            Self::NoTemplatesRegistered => "NoTemplatesRegistered",
            Self::OutputFolderNotSet => "OutputFolderNotSet",
            Self::InvalidZipFileName { .. } => "InvalidZipFileName",
            Self::CustomMonthNotSpecified => "CustomMonthNotSpecified",
            Self::CannotDeleteLastProfile => "CannotDeleteLastProfile",
            Self::MissingFreeTextValue { .. } => "MissingFreeTextValue",
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::EmptyProfileName => write!(f, "プロファイル名を入力してください"),
            Self::OutputFolderNotFound { path } => {
                write!(f, "出力フォルダが見つかりません: {path}")
            }
            Self::InvalidCellReference { cell } => {
                write!(f, "セル位置の形式が不正です（例: A1）: {cell}")
            }
            Self::DayOutOfRange { day } => {
                write!(f, "日にちは1〜31の範囲で指定してください: {day}")
            }
            Self::UnsupportedTemplateExtension { path } => {
                write!(f, ".xlsx または .xls ファイルを選択してください: {path}")
            }
            Self::NoTemplatePathSelected => write!(f, "テンプレートファイルを選択してください"),
            Self::NoTemplatesRegistered => write!(f, "テンプレートが1件も登録されていません"),
            Self::OutputFolderNotSet => write!(f, "出力フォルダが設定されていません"),
            Self::InvalidZipFileName { name } => {
                write!(f, "ZIPファイル名に使用できない文字が含まれています: {name}")
            }
            Self::CustomMonthNotSpecified => write!(f, "カスタム基準月の年月を指定してください"),
            Self::CannotDeleteLastProfile => {
                write!(f, "最後の1件の設定プロファイルは削除できません")
            }
            Self::MissingFreeTextValue { item_name } => {
                write!(f, "「{item_name}」の自由文字列が入力されていません")
            }
        }
    }
}

impl std::error::Error for ValidationError {}
