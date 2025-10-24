# 📘 使用例集

PDF MCP Serverの具体的な使い方を、シーン別にまとめました。

---

## 目次

- [基本操作](#基本操作)
- [検索機能](#検索機能)
- [NotebookLM連携](#notebooklm連携)
- [実践的なワークフロー](#実践的なワークフロー)

---

## 基本操作

### PDFを検索する

**Claude Codeに:**
```
Pythonの本を探して
```

**応答例:**
```
🔍 「Python」の検索結果: 2件のPDFが見つかりました

1. 📚 Think Python
   📎 URL: https://greenteapress.com/thinkpython2/thinkpython2.pdf
   📝 説明: Allen B. Downey著。Python初心者向けの入門書
   🏷️  提供元: Green Tea Press

2. 📚 Python Data Science Handbook
   📎 URL: https://github.com/jakevdp/PythonDataScienceHandbook/blob/master/notebooks/PythonDataScienceHandbook.pdf
   📝 説明: Jake VanderPlas著。NumPy、Pandas、Matplotlib、Scikit-learnの完全ガイド
   🏷️  提供元: GitHub

💡 ダウンロードするには:
   「1番目のPDFをダウンロードして」と言うか、
   「Think Pythonをダウンロードして」と言ってください。
```

### URLを指定してダウンロード

**Claude Codeに:**
```
Pro GitのPDFをダウンロードして
URL: https://github.com/progit/progit2/releases/download/2.1.362/progit.pdf
```

**応答例:**
```
✅ Pro Git.pdfをダウンロードしました
📁 保存場所: ~/.pdf-mcp-server/pdfs/Pro_Git.pdf
📊 ファイルサイズ: 5.2 MB
🏷️  カテゴリ: プログラミング
```

### ダウンロード済みPDFの一覧表示

**Claude Codeに:**
```
PDFの一覧を見せて
```

**応答例:**
```
╔═══════════════════════════════════════════════════╗
║           📚 PDF管理システム - 統計情報             ║
╠═══════════════════════════════════════════════════╣
║ 📖 総PDF数: 3                                     ║
║ 💾 総サイズ: 15.8 MB                              ║
║ 🏷️  カテゴリ数: 2                                 ║
╚═══════════════════════════════════════════════════╝

【プログラミング】(2件)
┌──────────────────────┬──────────┬──────────┬────────────┐
│ タイトル             │ 著者     │ サイズ   │ DL日       │
├──────────────────────┼──────────┼──────────┼────────────┤
│ Pro Git              │ -        │ 5.2 MB   │ 2025-10-25 │
│ Eloquent JavaScript  │ -        │ 4.1 MB   │ 2025-10-25 │
└──────────────────────┴──────────┴──────────┴────────────┘

【データサイエンス】(1件)
┌──────────────────────────────┬──────────┬──────────┬────────────┐
│ タイトル                     │ 著者     │ サイズ   │ DL日       │
├──────────────────────────────┼──────────┼──────────┼────────────┤
│ Python Data Science Handbook │ -        │ 6.5 MB   │ 2025-10-25 │
└──────────────────────────────┴──────────┴──────────┴────────────┘
```

### テキスト抽出

**Claude Codeに:**
```
Pro GitのPDFからテキストを抽出して
```

**応答例:**
```
✅ テキスト抽出が完了しました
📄 保存場所: ~/.pdf-mcp-server/pdfs/Pro_Git.txt
📝 抽出文字数: 約125,000文字
```

---

## 検索機能

### プログラミング言語で検索

**Claude Codeに:**
```
JavaScriptの本を探して
```

**応答例:**
```
🔍 「JavaScript」の検索結果: 2件のPDFが見つかりました

1. 📚 Eloquent JavaScript
   📎 URL: https://eloquentjavascript.net/Eloquent_JavaScript.pdf
   📝 説明: Marijn Haverbeke著。JavaScriptの基礎から応用まで
   🏷️  提供元: eloquentjavascript.net

2. 📚 You Don't Know JS
   📎 URL: https://github.com/getify/You-Dont-Know-JS
   📝 説明: Kyle Simpson著。JavaScriptの深い理解を目指すシリーズ
   🏷️  提供元: GitHub
```

### コンテナ技術で検索

**Claude Codeに:**
```
Dockerの本を探して
```

または:

```
コンテナの本を探して
```

### データサイエンスで検索

**Claude Codeに:**
```
機械学習の本を探して
```

または:

```
データサイエンスの本を探して
```

---

## NotebookLM連携

### PDFをダウンロード → Google Driveアップロード → NotebookLMで学習

#### ステップ1: PDFを検索してダウンロード

**Claude Codeに:**
```
Pythonの本を探して
```

検索結果から選択:
```
1番目のPDFをダウンロードして
```

#### ステップ2: Google Driveにアップロード

**Claude Codeに:**
```
Think PythonをGoogle Driveにアップロードして
```

**応答例:**
```
✅ Think Python.pdfをGoogle Driveにアップロードしました (2.9 MB)

📎 Drive URL: https://drive.google.com/file/d/XXXXXXXXXX/view
🔗 NotebookLMで開く: https://notebooklm.google.com/
```

#### ステップ3: NotebookLMで学習ノートを作成

1. https://notebooklm.google.com/ を開く
2. 「新しいノートブック」をクリック
3. 「ソースを追加」→「Google Drive」
4. アップロードした `Think_Python.pdf` を選択
5. NotebookLMが自動で内容を理解

#### ステップ4: NotebookLMで質問

NotebookLMのチャットで以下のような質問ができます:

```
この本の主なトピックは何ですか？
```

```
Pythonのリストと辞書の違いは？
```

```
この本の内容を5分で説明するスライドを作って
```

---

## 実践的なワークフロー

### シーン1: Python学習を始める

**目標:** Python学習に必要な本を揃える

**Claude Codeに:**
```
Pythonの本を探して
```

検索結果から選択してダウンロード:
```
Think Pythonをダウンロードして
```

NotebookLMにアップロード:
```
Think PythonをGoogle Driveにアップロードして
```

### シーン2: Git を学ぶ

**Claude Codeに:**
```
Gitの本を探して
```

**応答例:**
```
🔍 「Git」の検索結果: 1件のPDFが見つかりました

1. 📚 Pro Git
   📎 URL: https://github.com/progit/progit2/releases/download/2.1.362/progit.pdf
   📝 説明: Scott Chacon & Ben Straub著。Gitの基礎から応用まで網羅した公式ガイド
   🏷️  提供元: GitHub
```

ダウンロード:
```
Pro Gitをダウンロードして
```

### シーン3: データサイエンスの勉強会準備

**目標:** データサイエンス関連の本をNotebookLMにセット

**Claude Codeに:**
```
データサイエンスの本を探して
```

複数の本をダウンロード:
```
1番目をダウンロードして
```

```
Python Data Science HandbookをGoogle Driveにアップロードして
```

NotebookLMで3冊をソースに追加 → 勉強会資料を自動生成

### シーン4: 複数の本を一度に検索

**Claude Codeに:**
```
以下の技術の本を探して:
1. Python
2. JavaScript
3. Docker
```

各検索結果から必要な本を選んでダウンロード。

---

## Tips & Tricks

### 💡 Tip 1: 自然言語で検索

**Claude Codeに:**
```
Rustの本が欲しい
```

または:

```
コンテナについて学びたい
```

### 💡 Tip 2: 検索結果から番号で選択

検索結果が表示されたら:

```
2番目をダウンロードして
```

または:

```
1番目のPDFをGoogle Driveにアップロードして
```

### 💡 Tip 3: タイトル名で指定

```
Think Pythonをダウンロードして
```

### 💡 Tip 4: ダウンロード先を確認

**Claude Codeに:**
```
PDFの保存場所を教えて
```

**または直接:**
```bash
open ~/.pdf-mcp-server/pdfs/
```

### 💡 Tip 5: ローカルのPDFを検索

すでにダウンロードしたPDFから検索:

```
Pythonのタイトルが含まれるPDFを検索して
```

---

## もっと詳しく

- [README.md](README.md) - 全体概要
- [CONFIG_GUIDE.md](CONFIG_GUIDE.md) - Google Drive設定詳細

---

**💡 「Pythonの本を探して」と話すだけで、技術書の検索・ダウンロードが始まります！**
