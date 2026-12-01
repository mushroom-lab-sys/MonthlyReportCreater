use serde::{Deserialize, Serialize};

/// 基準月選択。どのEntityにも属さず、永続化しない。
/// 実行（機能16）時にフロントエンドから実行パラメータとして渡される。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SelectedMonth {
    Previous,
    Current,
    Next,
    Custom { year: u32, month: u32 },
}
