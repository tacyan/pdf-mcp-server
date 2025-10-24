# DRMフリー技術書リスト

このリストは合法的にダウンロード可能なDRMフリーの技術書を集めたものです。

## プログラミング言語

### Rust
- **The Rust Programming Language**
  - URL: https://doc.rust-lang.org/book/
  - PDF: 公式サイトからePub/PDFダウンロード可能
  - 著者: Steve Klabnik, Carol Nichols

### JavaScript
- **Eloquent JavaScript (3rd Edition)**
  - URL: https://eloquentjavascript.net/
  - PDF: https://eloquentjavascript.net/Eloquent_JavaScript.pdf
  - 著者: Marijn Haverbeke

### Python
- **Automate the Boring Stuff with Python**
  - URL: https://automatetheboringstuff.com/
  - オンライン版無料、PDF版は購入可能

## Git & バージョン管理

### Pro Git (2nd Edition)
- URL: https://git-scm.com/book/en/v2
- PDF: https://github.com/progit/progit2/releases
- 著者: Scott Chacon, Ben Straub
- ライセンス: CC BY-NC-SA 3.0

## データサイエンス

### Python Data Science Handbook
- URL: https://jakevdp.github.io/PythonDataScienceHandbook/
- GitHub: https://github.com/jakevdp/PythonDataScienceHandbook
- 著者: Jake VanderPlas

### R for Data Science
- URL: https://r4ds.had.co.nz/
- PDF: https://r4ds.had.co.nz/r4ds.pdf
- 著者: Hadley Wickham, Garrett Grolemund

## アーキテクチャ

### The Architecture of Open Source Applications
- URL: https://aosabook.org/en/index.html
- PDF: 各章ごとにダウンロード可能
- ライセンス: CC BY 3.0

## Linux & Unix

### The Linux Command Line
- URL: https://linuxcommand.org/tlcl.php
- PDF: https://sourceforge.net/projects/linuxcommand/files/TLCL/
- 著者: William Shotts

## Web開発

### HTTP/2 Explained
- URL: https://http2-explained.haxx.se/
- PDF: https://daniel.haxx.se/http2/http2-v1.21.pdf
- 著者: Daniel Stenberg

## 機械学習

### Neural Networks and Deep Learning
- URL: http://neuralnetworksanddeeplearning.com/
- 著者: Michael Nielsen

## 使用例

```bash
# MCPサーバー経由でダウンロード

# 1. Pro Gitをダウンロード
{
  "tool": "download_pdf",
  "url": "https://github.com/progit/progit2/releases/download/2.1.362/progit.pdf",
  "title": "Pro Git",
  "author": "Scott Chacon"
}

# 2. テキストを抽出
{
  "tool": "extract_text",
  "pdf_id": "<returned-id>"
}

# 3. Google Driveにアップロード
{
  "tool": "upload_to_drive",
  "pdf_id": "<returned-id>"
}
```

## 注意事項

- すべてのリンクは2025年1月時点のものです
- ライセンスを確認してから使用してください
- 商用利用の可否はライセンスによって異なります
- PDFのダウンロードリンクは変更される可能性があります
