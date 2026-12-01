use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingProfile {
    id: String,
    pub name: String,
    pub templates: Vec<Template>,
    pub output_folder: String,
    pub zip_file_name_template: String,
    pub zip_password_template: String,
    pub created_at: String,
    pub updated_at: String,
}

/// SettingProfileをnewする際に必要な情報をまとめた構造体。
/// 引数の数が多くなるため、構造体にまとめて渡す（newの引数にはしない＝idは持たない）。
pub struct SettingInfo {
    pub name: String,
    pub templates: Vec<Template>,
    pub output_folder: String,
    pub zip_file_name_template: String,
    pub zip_password_template: String,
    pub created_at: String,
    pub updated_at: String,
}

impl SettingProfile {
    pub fn new(setting_info: SettingInfo) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: setting_info.name,
            templates: setting_info.templates,
            output_folder: setting_info.output_folder,
            zip_file_name_template: setting_info.zip_file_name_template,
            zip_password_template: setting_info.zip_password_template,
            created_at: setting_info.created_at,
            updated_at: setting_info.updated_at,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Template {
    id: String,
    pub template_path: String,
    pub edit_rules: Vec<EditRule>,
    /// 実行時、このテンプレートの生成ファイルをOSの既定アプリでプレビュー表示するか（v1.4で追加）。
    /// 追加前に保存された既存データには無いフィールドのため、無い場合はfalse扱いにする
    #[serde(default)]
    pub preview_enabled: bool,
}

impl Template {
    pub fn new(template_path: String, edit_rules: Vec<EditRule>, preview_enabled: bool) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            template_path,
            edit_rules,
            preview_enabled,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditRule {
    id: String,
    /// 編集ルールの項目名（表示用。例: "提出日"）（v1.4で追加）。
    /// 追加前に保存された既存データには無いフィールドのため、無い場合は空文字扱いにする
    #[serde(default)]
    pub item_name: String,
    /// 対象シート名。空文字は「先頭シート」を意味する（v1.5で追加。
    /// 追加前の既存データには無いフィールドのため、無い場合は空文字＝先頭シート扱いにする）
    #[serde(default)]
    pub sheet_name: String,
    pub cell: String,
    pub detail: EditRuleDetail,
}

impl EditRule {
    pub fn new(
        item_name: String,
        sheet_name: String,
        cell: String,
        detail: EditRuleDetail,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            item_name,
            sheet_name,
            cell,
            detail,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EditRuleDetail {
    MonthStart,
    MonthEnd,
    DayOfMonth {
        day: u32,
    },
    FixedText {
        text: String,
    },
    /// 実行の都度入力する自由な文字列。値はここでは保持せず、実行時（S04）に入力される（v1.4で追加）
    FreeText,
}
