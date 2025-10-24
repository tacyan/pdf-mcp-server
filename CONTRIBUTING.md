# 🤝 貢献ガイド

PDF MCP Serverへの貢献を検討していただき、ありがとうございます！このドキュメントでは、プロジェクトへの貢献方法を説明します。

---

## 📋 目次

- [行動規範](#行動規範)
- [貢献の種類](#貢献の種類)
- [開発環境のセットアップ](#開発環境のセットアップ)
- [変更の提出方法](#変更の提出方法)
- [コーディング規約](#コーディング規約)
- [コミットメッセージ](#コミットメッセージ)
- [質問・サポート](#質問サポート)

---

## 行動規範

このプロジェクトでは、すべての貢献者に対して尊重と配慮のある行動を期待しています：

- 🤝 オープンで歓迎的な雰囲気を作る
- 💬 建設的なフィードバックを提供する
- 🌍 多様な視点と経験を尊重する
- 🎯 プロジェクトとコミュニティに最善の利益をもたらすことに焦点を当てる

---

## 貢献の種類

### 1. バグ報告

バグを見つけた場合、以下の情報を含めて [Issue](https://github.com/tacyan/pdf-mcp-server/issues) を作成してください：

- **環境情報**
  - OS（macOS / Windows / Linux）
  - Rustのバージョン（`rustc --version`）
  - Claude Desktopのバージョン

- **再現手順**
  1. 何をしたか
  2. 何が起こったか
  3. 何が起こるべきだったか

- **エラーメッセージ**（あれば）

**Issue例:**
```markdown
## バグの概要
PDFダウンロード時にファイルサイズが0バイトになる

## 環境
- OS: macOS 14.0
- Rust: 1.70.0
- Claude Desktop: 1.5.0

## 再現手順
1. Claude Codeで「Pro Gitをダウンロードして」と指示
2. ダウンロードは成功したように見えるが、ファイルサイズが0バイト
3. `~/.pdf-mcp-server/pdfs/` を確認すると空ファイル

## 期待される動作
正常にPDFがダウンロードされ、ファイルサイズが5MB程度になるはず
```

### 2. 機能提案

新機能のアイデアがある場合、[Discussion](https://github.com/tacyan/pdf-mcp-server/discussions) または Issue で提案してください：

- **機能の説明**: 何を実現したいか
- **ユースケース**: どのような場面で役立つか
- **代替案**: 他にどのような実装方法があるか

### 3. ドキュメント改善

ドキュメントの誤字脱字、不明瞭な説明、追加すべき情報があれば、Pull Requestを送ってください。

### 4. コード貢献

機能追加やバグ修正のコードを書きたい場合、以下の手順に従ってください。

---

## 開発環境のセットアップ

### 1. リポジトリをフォーク

1. https://github.com/tacyan/pdf-mcp-server にアクセス
2. 右上の「Fork」ボタンをクリック

### 2. ローカルにクローン

```bash
git clone https://github.com/tacyan/pdf-mcp-server.git
cd pdf-mcp-server
```

### 3. 依存環境をインストール

**macOS:**
```bash
brew install sqlite3
```

**Ubuntu/Debian:**
```bash
sudo apt install libsqlite3-dev pkg-config
```

### 4. ビルドしてテスト

```bash
# リリースビルド
cargo build --release

# テスト実行（今後追加予定）
cargo test

# Clippy（Rustリンター）
cargo clippy

# フォーマット
cargo fmt
```

---

## 変更の提出方法

### ステップ1: ブランチを作成

```bash
# main ブランチから最新を取得
git checkout main
git pull origin main

# 機能ブランチを作成
git checkout -b feature/your-feature-name
```

**ブランチ命名規則:**
- `feature/` - 新機能追加
- `fix/` - バグ修正
- `docs/` - ドキュメント変更
- `refactor/` - リファクタリング

例:
- `feature/add-pdf-search`
- `fix/download-timeout`
- `docs/update-readme`

### ステップ2: コードを書く

1. コードを書く
2. 動作確認する
3. テストを追加する（該当する場合）
4. フォーマットを整える:
   ```bash
   cargo fmt
   cargo clippy
   ```

### ステップ3: コミット

```bash
git add .
git commit -m "feat: Add PDF search functionality"
```

コミットメッセージの形式については [コミットメッセージ](#コミットメッセージ) を参照。

### ステップ4: プッシュ

```bash
git push origin feature/your-feature-name
```

### ステップ5: Pull Requestを作成

1. GitHub上で自分のフォークに移動
2. 「Compare & pull request」ボタンをクリック
3. PR の説明を記入:
   - 何を変更したか
   - なぜ変更したか
   - どのようにテストしたか
   - 関連するIssue番号（あれば）

**PRテンプレート:**
```markdown
## 変更内容
<!-- 何を変更したか簡潔に -->

## 変更の理由
<!-- なぜこの変更が必要か -->

## テスト方法
<!-- どのようにテストしたか -->
1.
2.
3.

## チェックリスト
- [ ] `cargo fmt` でフォーマット済み
- [ ] `cargo clippy` でチェック済み
- [ ] ドキュメントを更新（必要な場合）
- [ ] 動作確認済み

## 関連Issue
<!-- あれば -->
Closes #123
```

---

## コーディング規約

### Rust スタイル

- **フォーマット**: `cargo fmt` を使用
- **リント**: `cargo clippy` を通す
- **命名規則**: Rustの標準規約に従う
  - スネークケース: `function_name`, `variable_name`
  - キャメルケース: `StructName`, `TraitName`

### エラーハンドリング

- `Result<T, E>` を使用
- `unwrap()` は避け、適切なエラー処理を行う
- エラーメッセージは具体的に

**Good:**
```rust
let file = File::open(path)
    .map_err(|e| format!("Failed to open file {}: {}", path, e))?;
```

**Bad:**
```rust
let file = File::open(path).unwrap();
```

### ログ

- `tracing` クレートを使用
- 適切なログレベルを使用:
  - `error!` - エラー
  - `warn!` - 警告
  - `info!` - 情報
  - `debug!` - デバッグ情報
  - `trace!` - 詳細なトレース

```rust
use tracing::{info, error};

info!("Downloading PDF from {}", url);
error!("Failed to download PDF: {}", err);
```

### ドキュメント

公開API（`pub` な関数・構造体）には必ずドキュメントコメントを付ける:

```rust
/// PDFファイルをダウンロードする
///
/// # Arguments
///
/// * `url` - ダウンロード元URL
/// * `title` - PDFのタイトル
///
/// # Returns
///
/// ダウンロードしたPDFのメタデータ
///
/// # Errors
///
/// ネットワークエラーやファイルシステムエラーが発生した場合
pub async fn download_pdf(url: &str, title: &str) -> Result<PdfMetadata> {
    // ...
}
```

---

## コミットメッセージ

### フォーマット

```
<type>: <subject>

<body>

<footer>
```

### Type

- `feat` - 新機能
- `fix` - バグ修正
- `docs` - ドキュメント変更
- `style` - フォーマット変更（機能に影響なし）
- `refactor` - リファクタリング
- `test` - テスト追加・修正
- `chore` - ビルドプロセスやツールの変更

### 例

```
feat: Add category filtering to list_pdfs

- カテゴリによるPDFフィルタリング機能を追加
- 表示をカテゴリ別にグループ化
- 統計情報を表示

Closes #42
```

```
fix: Handle timeout errors in PDF download

5秒以上応答がない場合にタイムアウトするよう修正

Fixes #38
```

---

## Pull Request レビュープロセス

1. **自動チェック**
   - CI/CDで自動テスト（今後実装予定）
   - フォーマット・リントチェック

2. **コードレビュー**
   - メンテナーがコードをレビュー
   - フィードバックがあれば対応

3. **マージ**
   - レビュー承認後、メンテナーがマージ

---

## 質問・サポート

### 質問がある場合

- 💬 [GitHub Discussions](https://github.com/tacyan/pdf-mcp-server/discussions) で質問
- 🐛 バグの場合は [Issue](https://github.com/tacyan/pdf-mcp-server/issues) を作成

### 連絡先

- GitHub Issues: https://github.com/tacyan/pdf-mcp-server/issues
- Email: your-email@example.com

---

## ライセンス

このプロジェクトに貢献することで、あなたのコードが [MIT License](LICENSE) の下で公開されることに同意したものとみなされます。

---

## 謝辞

貢献してくださったすべての方に感謝します！ 🎉

主な貢献者はREADMEに記載されます。

---

**🚀 貢献をお待ちしています！一緒により良いツールを作りましょう！**
