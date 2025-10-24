# 🔧 設定ファイル完全ガイド

## claude_desktop_config.json の場所

### macOS
```
/Users/【あなたのユーザー名】/Library/Application Support/Claude/claude_desktop_config.json
```

**Finderで開く:**
```bash
open ~/Library/Application\ Support/Claude/
```

**直接編集:**
```bash
# VSCodeで開く
code ~/Library/Application\ Support/Claude/claude_desktop_config.json

# または標準エディタで
open -a TextEdit ~/Library/Application\ Support/Claude/claude_desktop_config.json
```

### Windows
```
%APPDATA%\Claude\claude_desktop_config.json
```

---

## 設定方法（2つのパターン）

### パターン1: 他のMCPサーバーが既にある場合

**現在の設定例:**
```json
{
  "mcpServers": {
    "filesystem": {
      "command": "npx",
      "args": ["-y", "@smithery/cli@latest", "run", "@smithery-ai/filesystem"]
    }
  }
}
```

**↓ PDF MCPサーバーを追加**

```json
{
  "mcpServers": {
    "filesystem": {
      "command": "npx",
      "args": ["-y", "@smithery/cli@latest", "run", "@smithery-ai/filesystem"]
    },
    "pdf-manager": {
      "command": "/Users/tacyan/dev/takeda/pdf-mcp-server/target/release/pdf-mcp-server",
      "args": []
    }
  }
}
```

⚠️ **重要:** `"filesystem"` の `}` の後に **カンマ `,`** を追加するのを忘れずに！

---

### パターン2: 新規作成（MCPサーバーがまだない場合）

**ファイル全体:**
```json
{
  "mcpServers": {
    "pdf-manager": {
      "command": "/Users/tacyan/dev/takeda/pdf-mcp-server/target/release/pdf-mcp-server",
      "args": []
    }
  }
}
```

---

## パスの確認方法

### 方法1: 現在のディレクトリから確認

```bash
cd /Users/tacyan/dev/takeda/pdf-mcp-server
pwd
# 出力: /Users/tacyan/dev/takeda/pdf-mcp-server
```

このパスに `/target/release/pdf-mcp-server` を追加します。

### 方法2: 自動で生成

```bash
echo "/Users/$(whoami)/dev/takeda/pdf-mcp-server/target/release/pdf-mcp-server"
```

表示されたパスをコピーして設定ファイルに貼り付けます。

### 方法3: 実行ファイルの存在確認

```bash
ls -la /Users/tacyan/dev/takeda/pdf-mcp-server/target/release/pdf-mcp-server
```

**成功例:**
```
-rwxr-xr-x  1 tacyan  staff  13M 10 25 00:24 pdf-mcp-server
```

**エラー例:**
```
ls: /Users/tacyan/.../pdf-mcp-server: No such file or directory
```
→ パスが間違っているか、ビルドされていません

---

## よくあるエラーと解決方法

### エラー1: JSONの構文エラー

**症状:**
```
Failed to parse JSON
```

**原因:**
- カンマが抜けている
- 括弧が閉じていない
- 引用符が抜けている

**解決:**
- オンラインのJSON検証ツールを使う: https://jsonlint.com/
- VSCodeで開くと構文エラーが分かりやすい

### エラー2: コマンドが見つからない

**症状:**
```
Command not found
```

**原因:**
- パスが間違っている
- 実行ファイルがビルドされていない

**解決:**
```bash
# 実行ファイルの存在確認
ls -la ~/dev/takeda/pdf-mcp-server/target/release/pdf-mcp-server

# ビルドされていない場合は再ビルド
cd ~/dev/takeda/pdf-mcp-server
cargo build --release
```

### エラー3: MCPサーバーが起動しない

**症状:**
- Claude Desktopに表示されない
- エラーメッセージが出る

**解決:**

1. **設定ファイルの確認:**
```bash
cat ~/Library/Application\ Support/Claude/claude_desktop_config.json
```

2. **手動でサーバーを起動してテスト:**
```bash
/Users/tacyan/dev/takeda/pdf-mcp-server/target/release/pdf-mcp-server
# Ctrl+C で終了
```

正常に起動すれば `PDF MCP Server starting...` と表示されます。

3. **Claude Desktopのログを確認:**
```bash
# macOS
tail -f ~/Library/Logs/Claude/claude.log
```

---

## 設定の検証チェックリスト

設定が正しいか確認:

- [ ] `claude_desktop_config.json` の場所は正しいか
- [ ] JSON構文は正しいか（jsonlintで検証）
- [ ] `command` のパスは正しいか
- [ ] 実行ファイルは存在するか（`ls -la` で確認）
- [ ] 実行ファイルに実行権限があるか（`-rwxr-xr-x`）
- [ ] カンマ `,` の位置は正しいか
- [ ] Claude Desktopを再起動したか

---

## 完全な設定例（実際の環境）

あなたの環境に合わせた設定:

```json
{
  "mcpServers": {
    "blender": {
      "command": "uvx",
      "args": ["blender-mcp"]
    },
    "kindle-tts": {
      "command": "node",
      "args": ["/Users/tacyan/dev/amazon-mcp/build/index.js"]
    },
    "Adobe Photoshop": {
      "command": "uv",
      "args": [
        "run",
        "--with", "mcp",
        "mcp", "run",
        "/Users/tacyan/dev/adb-mcp/mcp/ps-mcp.py"
      ]
    },
    "pdf-manager": {
      "command": "/Users/tacyan/dev/takeda/pdf-mcp-server/target/release/pdf-mcp-server",
      "args": []
    }
  }
}
```

---

## トラブル時の最終手段

すべてがうまくいかない場合:

### 1. 設定ファイルをバックアップ

```bash
cp ~/Library/Application\ Support/Claude/claude_desktop_config.json ~/claude_desktop_config.json.backup
```

### 2. 最小構成で試す

```bash
# 最小構成の設定ファイルを作成
cat > ~/Library/Application\ Support/Claude/claude_desktop_config.json << 'EOF'
{
  "mcpServers": {
    "pdf-manager": {
      "command": "/Users/tacyan/dev/takeda/pdf-mcp-server/target/release/pdf-mcp-server",
      "args": []
    }
  }
}
EOF
```

### 3. Claude Desktopを完全再起動

```bash
# Claudeプロセスを強制終了
pkill -9 Claude

# 再起動
open -a Claude
```

### 4. それでもダメなら

- キャッシュをクリア: `~/Library/Application Support/Claude/` 内の `Cache` フォルダを削除
- Claude Desktopを再インストール

---

## サポート

問題が解決しない場合は、以下の情報と一緒に質問してください:

1. 設定ファイルの内容
2. エラーメッセージ（あれば）
3. 実行ファイルの存在確認結果
4. Claude Desktopのバージョン
