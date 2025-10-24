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

## ステップ3: Claude Desktopに登録

### 1. 設定ファイルを開く

**macOS:**
```bash
open ~/Library/Application\ Support/Claude/
```

**Linux:**
```bash
cd ~/.config/Claude/
```

**Windows:**
```
エクスプローラーで以下を開く:
%APPDATA%\Claude\
```

### 2. `claude_desktop_config.json` を編集

ファイルが存在しない場合は新規作成してください。

**設定内容:**

```json
{
  "mcpServers": {
    "pdf-manager": {
      "command": "/YOUR_PATH/pdf-mcp-server/target/release/pdf-mcp-server",
      "args": [],
      "env": {}
    }
  }
}
```

> ⚠️ **重要**: `/YOUR_PATH/` を実際のパスに置き換えてください
>
> 例（macOS）: `/Users/tacyan/pdf-mcp-server/target/release/pdf-mcp-server`
>
> 例（Windows）: `C:\\Users\\tacyan\\pdf-mcp-server\\target\\release\\pdf-mcp-server.exe`

### 3. ファイルを保存

---

## ステップ4: Claude Desktopを再起動

Claude Desktopを完全に終了して、再度起動してください。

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
