# 🚀 はじめかた

初めての方向けの完全セットアップガイドです。

---

## 前提条件

- **Claude Desktop** がインストールされていること
- **macOS、Linux、またはWindows** のいずれか
- インターネット接続

---

## ステップ1: Rustをインストール

### macOS / Linux

ターミナルで以下を実行:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

インストール後、以下を実行:

```bash
source $HOME/.cargo/env
```

### Windows

[rustup-init.exe](https://rustup.rs/) をダウンロードして実行してください。

### 確認

```bash
rustc --version
```

バージョン情報が表示されればOKです。

---

## ステップ2: PDF MCP Serverをビルド

### 1. リポジトリをクローン

```bash
git clone https://github.com/tacyan/pdf-mcp-server.git
cd pdf-mcp-server
```

### 2. ビルド

```bash
cargo build --release
```

**初回は5〜10分かかります。** コーヒーでも飲んで待ちましょう☕

ビルドが完了すると、実行ファイルが `target/release/pdf-mcp-server` に生成されます。

### 3. 実行ファイルのパスをコピー

**macOS / Linux:**
```bash
pwd
```

表示されたパスをメモしてください（例: `/Users/username/pdf-mcp-server`）

**Windows:**
```cmd
cd
```

---

## ステップ3: クライアント別セットアップ

初心者が一番迷いやすいのは「正しいバイナリの場所」と「設定ファイルの置き場所」です。この章では **どのOSでも上から順番に進めれば設定が完了する** ように3ステップ構成にしています。

### 3-1. 実行ファイルの場所を確認する

1. まだリポジトリ直下にいない場合は移動します。
   ```bash
   cd /Users/<あなたのユーザー名>/dev/pdf-mcp-server  # macOS / Linux の例
   ```
   ```powershell
   Set-Location "C:\Users\<あなたのユーザー名>\dev\pdf-mcp-server"  # Windows PowerShell の例
   ```
2. 現在地をメモします。後で設定ファイルにパスを書くときに使います。
   - macOS / Linux: `pwd`
   - Windows (PowerShell): `Get-Location`
   - Windows (コマンドプロンプト): `cd`（何も付けずに実行）
3. ビルド済みのバイナリがあるかを確認します。
   - macOS / Linux: `ls target/release/pdf-mcp-server`
   - Windows PowerShell: `Test-Path .\target\release\pdf-mcp-server.exe`
   - 見つからない場合は `cargo build --release` をもう一度実行します。
4. 実行できることをテストします。
   ```bash
   target/release/pdf-mcp-server --help
   ```
   ```powershell
   ./target/release/pdf-mcp-server.exe --help
   ```
   `PDF MCP Server` のヘルプが表示されれば準備完了です。
   > **ヒント:** デバッグビルド（`target/debug`）で動かしている場合は、以下の手順中の `target/release` を `target/debug` に置き換えてください。

### 3-2. 設定テンプレートを生成する

`config` サブコマンドは、Cursor / Codex / Claude Desktop 向けの設定テンプレートと手順を日本語で表示します。パスには **3-1で確認したバイナリの絶対パス** が自動で埋め込まれるため、コピー＆ペーストするだけでOKです。

macOS / Linux の例:

```bash
target/release/pdf-mcp-server config <client>
# <client> には cursor / codex / claude-desktop のいずれかを指定
```

Windows PowerShell の例:

```powershell
./target/release/pdf-mcp-server.exe config cursor
```

> `--output <ファイルパス>` を付けるとテンプレートを直接ファイルに書き出せます。既存ファイルを上書きする場合は `--force` も併用してください。

### 3-3. クライアントごとの設定手順

以下では、それぞれのクライアントで **ファイルを開く → コマンドを貼り付ける → 保存する** の順番で説明します。`config` コマンドの出力内容と見比べながら進めれば間違いません。

#### Claude Desktop（claude-desktop）

1. `target/release/pdf-mcp-server config claude-desktop` を実行し、表示された JSON ブロックをコピーします。
2. 設定ファイル `claude_desktop_config.json` を開きます。（初めての場合は空ファイルを作成）
   - macOS: Finder またはターミナルで `open ~/Library/Application\ Support/Claude/`
   - Windows: エクスプローラーで `%APPDATA%\Claude\` を開く
   - Linux: `~/.config/Claude/`
3. 既に `mcpServers` セクションがある場合は、中に `"pdf-manager"` のブロックを追加します。空ファイルの場合は出力された JSON を丸ごと貼り付ければOKです。
4. 保存して、Claude Desktop を完全に終了→再起動します。

#### Cursor（cursor）

**最短ルート（初回セットアップ）**

```bash
target/release/pdf-mcp-server config cursor --apply-default
```

```powershell
./target/release/pdf-mcp-server.exe config cursor --apply-default
```

- 上記コマンドは `~/.cursor/mcp.json`（Windows: `%APPDATA%\Cursor\mcp.json`）に直接テンプレートを書き込みます。
- すでにファイルが存在する場合は `--force` を併用してください（例: `--apply-default --force`）。
- 実行後は Cursor を再起動するか、コマンドパレットから `Reload MCP Servers` を実行します。

**手動で編集したい場合**

1. `target/release/pdf-mcp-server config cursor` を実行してテンプレートを表示します。
2. Cursor を開き、コマンドパレット（macOS: `⌘K`、Windows/Linux: `Ctrl+K`）で `Open mcp.json` を選択します。設定ファイルが存在しない場合は自動生成されます。
3. 出力された `"pdf-manager"` ブロックを `mcpServers` オブジェクトの中に貼り付けます。既存の設定がある場合はカンマ `,` を忘れないでください。
4. ファイルを保存し、`Reload MCP Servers` コマンドを実行するか Cursor を再起動します。

#### Codex CLI / Codex IDE（codex）

1. `target/release/pdf-mcp-server config codex` を実行して、TOML 形式のテンプレートを表示します。
2. CLI の場合は `codex config edit` を実行、IDE の場合は設定ファイル `~/.codex/config.toml`（Windows: `%APPDATA%\Codex\config.toml`）を開きます。初回はファイルを新規作成してください。
3. `[mcp_servers]` セクションが既にある場合は、出力された `[mcp_servers.pdf_manager]` ブロックを追加します。なければセクションごと貼り付けます。
4. `codex mcp list` で `pdf_manager` が表示されることを確認し、IDE 側でも MCP を再読み込みします。

---

## ステップ4: アプリを再起動／リロード

- Claude Desktop: 完全に終了してから再起動します。
- Cursor: `Reload MCP Servers` コマンド、もしくはアプリ再起動。
- Codex: `codex mcp reload` または IDE の MCP 再読み込み機能を利用。

---

## ステップ5: 動作確認

Claude Desktopを開いて、以下のように話しかけてみましょう:

```
Pythonの本を探して
```

以下のような応答があれば成功です🎉:

```
🔍 「Python」の検索結果: 2件のPDFが見つかりました

1. 📚 Think Python
   📎 URL: https://greenteapress.com/thinkpython2/thinkpython2.pdf
   ...
```

---

## 次のステップ

セットアップが完了したら、以下のドキュメントを参照してください:

- [EXAMPLES.md](EXAMPLES.md) - 実践的な使い方
- [README.md](README.md) - 機能の詳細

---

## トラブルシューティング

### Q: ビルドが失敗する

**A:** 以下を確認してください:

1. Rustが正しくインストールされているか確認
   ```bash
   rustc --version
   cargo --version
   ```

2. 最新版にアップデート
   ```bash
   rustup update
   ```

### Q: Claude Desktopで認識されない

**A:** 以下を確認してください:

1. `claude_desktop_config.json` のパスが正しいか
2. JSONの文法が正しいか（カンマや括弧）
3. Claude Desktopを完全に再起動したか

### Q: 「Pythonの本を探して」と言っても反応がない

**A:** Claude Desktopのログを確認してください:

**macOS:**
```bash
tail -f ~/Library/Logs/Claude/mcp*.log
```

エラーメッセージが表示される場合は、設定ファイルのパスを再確認してください。

---

## さらに詳しく

- Google Drive連携の設定: [CONFIG_GUIDE.md](CONFIG_GUIDE.md)
- 使用例集: [EXAMPLES.md](EXAMPLES.md)

---

**💡 セットアップが完了したら、「Pythonの本を探して」と話しかけてみましょう！**
