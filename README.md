# MonthlyReportCreater

毎月提出する複数の Excel レポートを、あらかじめ用意したテンプレートから自動で作成し、**パスワード付き ZIP ファイルにまとめて出力する** Windows デスクトップアプリです(v0.1)。

テンプレートをコピーして日付のセルを書き換え、ZIP にまとめてパスワードを付ける ―― という毎月の定型作業を、基準月を選んでボタンを押すだけで終わらせることを目的にしています。

## できること

| 機能 | 内容 |
|---|---|
| 基準月の選択 | 先月・今月・来月、または任意の年月を選ぶ |
| テンプレート管理 | 値を書き込む元になる Excel ファイルを複数登録する |
| 編集ルール | テンプレートごとに、書き込むシート・セルと内容を複数設定する。内容は **月初日 / 月末日 / 毎月○日 / 固定文字列 / 実行時に入力する自由文字列** から選ぶ |
| Excel 生成 | 基準月に合わせて各テンプレートに値を書き込む。日付は Excel の日付シリアル値として書き込むので、セルに設定済みの表示形式がそのまま使われる |
| 生成ファイル名の置換 | テンプレートのファイル名に含まれる `{yyyyMM}` を基準月の年月に置き換える(例: `点検表_{yyyyMM}.xlsx` → `点検表_202603.xlsx`) |
| プレビュー | テンプレートごとに、生成したファイルを既定のアプリで開いて確認してから ZIP にするか選べる |
| ZIP 圧縮とパスワード | 生成したファイルを1つの ZIP にまとめる。ファイル名とパスワードはテンプレート文字列から作る(`{M}` → 月、`{yyyyMM}` → 年月) |
| 設定の保存 | 作業中の設定を自動で保存・復元。名前を付けた設定を複数作り、切り替え・複製・削除できる |

## 技術構成

| 項目 | 採用技術 |
|---|---|
| アプリ基盤 | [Tauri 2](https://tauri.app/)(Rust バックエンド + Web フロントエンド) |
| バックエンド | Rust(Excel 操作: [umya-spreadsheet](https://github.com/MathNya/umya-spreadsheet)、日付: chrono) |
| フロントエンド | React 19 + TypeScript + Vite + Tailwind CSS |
| ZIP 圧縮 | 7-Zip(`7z.exe`)を呼び出す |
| CI | GitHub Actions(Windows 上で `cargo fmt` / `clippy` / `test`、フロントエンドのビルド) |
| 配布 | タグ(`v*.*.*`)を push すると GitHub Actions がビルドし、GitHub Releases にインストーラーを公開 |
| 対応 OS | Windows 10 / 11 |

## 設計

画面・ロジック・データの3層に分け、依存の向きがコアのロジックに向くように組んでいます。

```
画面 (React)
  components/ … 表示     hooks/ … 画面の状態と操作
        │ Tauri IPC (invoke)
        ▼
commands/  … フロントエンドとの窓口
        ▼
logic/     … 業務ロジック(レポート生成・設定管理・入力検証)
        │ interfaces/ のトレイトにだけ依存する
        ▼
dao/       … 設定ファイル(JSON)の読み書き
clients/   … Excel 操作・ZIP 圧縮・プレビュー表示
```

- **依存性の逆転**: `logic/` は `interfaces/` に定義したトレイト(`SettingDaoInterface`・`ExcelClientInterface`・`FileZipperInterface` など)にだけ依存し、具体的な実装(`dao/`・`clients/`)は起動時に注入します。ファイルや外部ツールに触れずにロジックを差し替えられます
- **エラー設計**: エラーを層ごと(`RepositoryError` / `LogicError` / `ValidationError`)に分け、それぞれ固定のエラーコード・表示名・詳細メッセージを持たせています。Tauri コマンドの境界で `FrontendError`(コード・表示名・メッセージ)に変換するので、フロントエンドは Rust 内部のエラー型を意識しません
- **生成と確定の分離**: プレビューを表示する場合、利用者が内容を確認するまで ZIP にしません。生成(`generate_report`)と確定(`finalize_report`)・取り消し(`cancel_report`)を別のコマンドにしています
- **ZIP の互換性**: 7-Zip の ZipCrypto 方式を使い、Windows 標準の「すべて展開」でもパスワード付き ZIP を開けるようにしています

## 使うのに必要なもの

- Windows 10 / 11
- [7-Zip](https://www.7-zip.org/)(既定の場所にインストールされているか、`7z` に PATH が通っていること)

設定は `%LOCALAPPDATA%\MonthlyReportCreater` に JSON で保存されます。

## テスト

Rust のロジックを単体テストで確認しています(41件)。push・プルリクエストのたびに GitHub Actions で自動実行されます。

| 対象 | 確認している内容 |
|---|---|
| 日付の計算 | 年またぎ、うるう年(2000年・2100年を含む)、月初日・月末日、「毎月31日」を短い月の末日に丸めること |
| 入力チェック | セル位置(`A1` 形式)、日にちの範囲、テンプレートの拡張子、ZIP ファイル名に使えない文字、実行前の必須設定 |
| レポート生成の流れ | Excel 操作・ZIP 作成・プレビューを差し替え部品にして、コピー → セル書き込みの順序と値、プレビューは使い捨てコピーを開くこと、確定時の ZIP 化と削除、取り消し時に ZIP を作らないこと |
| 設定の保存・切り替え | 一時フォルダの JSON で、初回起動時の作成、再起動後の復元、新規作成・複製の自動採番、最後の1件は削除できないこと、古い形式の設定ファイルの読み込み |

## 開発環境で動かす

必要なもの: [Rust](https://www.rust-lang.org/)、[Node.js](https://nodejs.org/) 24、Tauri の[前提ツール](https://tauri.app/start/prerequisites/)(WebView2 / Microsoft C++ Build Tools)、7-Zip

```bash
npm install
npm run tauri dev
```

テストとチェック:

```bash
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## ディレクトリ構成

```
├── src/                     フロントエンド(React + TypeScript)
│   ├── components/          画面(メイン・設定・編集ルール・プレビュー確認・自由文字列入力)
│   ├── hooks/               画面ごとの状態と操作
│   └── utils/               基準月の計算と {M} / {yyyyMM} の置換
├── src-tauri/
│   ├── src/
│   │   ├── commands/        Tauri コマンド(フロントエンドとの窓口)
│   │   ├── logic/           業務ロジック
│   │   ├── interfaces/      ロジックが依存するトレイト
│   │   ├── dao/             設定ファイルの読み書き
│   │   ├── clients/         Excel 操作・ZIP 圧縮・プレビュー
│   │   ├── entities/        データ構造
│   │   └── errors/          エラー型
│   └── tauri.conf.json      Tauri の設定
└── .github/workflows/       CI(ci.yml)・リリース(release.yml)
```
