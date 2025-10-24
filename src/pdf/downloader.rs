use crate::database::models::PdfMetadata;
use crate::mcp::protocol::{CallToolResult, Content};
use anyhow::{Context, Result};
use reqwest;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;

pub async fn download_pdf(
    url: &str,
    title: Option<&str>,
    author: Option<&str>,
) -> Result<CallToolResult> {
    tracing::info!("Downloading PDF from: {}", url);

    // URLのバリデーション
    let _parsed_url = reqwest::Url::parse(url).context("Invalid URL")?;

    // データディレクトリの作成
    let data_dir = get_data_dir()?;
    fs::create_dir_all(&data_dir)?;

    // PDFをダウンロード
    let client = reqwest::Client::new();
    let response = client
        .get(url)
        .send()
        .await
        .context("Failed to download PDF")?;

    if !response.status().is_success() {
        anyhow::bail!("Failed to download: HTTP {}", response.status());
    }

    // Content-Typeのチェック
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if !content_type.contains("pdf") && !url.ends_with(".pdf") {
        tracing::warn!("Content-Type is not PDF: {}", content_type);
    }

    let bytes = response.bytes().await?;

    // PDFの簡易検証（マジックナンバー）
    if !bytes.starts_with(b"%PDF-") {
        anyhow::bail!("Downloaded file is not a valid PDF");
    }

    // ハッシュ値の計算
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let hash = hex::encode(hasher.finalize());

    // ファイル名の生成
    let filename = title
        .map(|t| sanitize_filename(t))
        .unwrap_or_else(|| hash.clone());
    let file_path = data_dir.join(format!("{}.pdf", filename));

    // ファイルを保存
    fs::write(&file_path, &bytes).context("Failed to save PDF")?;

    // カテゴリを自動推測（URLやタイトルから）
    let category = guess_category(url, title);

    // メタデータをデータベースに保存
    let metadata = PdfMetadata {
        id: hash.clone(),
        title: title.map(String::from),
        author: author.map(String::from),
        url: url.to_string(),
        file_path: file_path.to_string_lossy().to_string(),
        file_size: bytes.len() as i64,
        hash: hash.clone(),
        downloaded_at: chrono::Utc::now(),
        extracted: false,
        category,
        tags: None,
        page_count: None,
    };

    crate::database::db::save_pdf_metadata(&metadata).await?;

    let message = format!(
        "✓ PDF downloaded successfully\n\
         ID: {}\n\
         Title: {}\n\
         Size: {} bytes\n\
         Path: {}",
        hash,
        title.unwrap_or("Unknown"),
        bytes.len(),
        file_path.display()
    );

    tracing::info!("{}", message);

    Ok(CallToolResult {
        content: vec![Content::Text { text: message }],
        is_error: None,
    })
}

fn get_data_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Could not find home directory")?;
    Ok(home.join(".pdf-mcp-server").join("pdfs"))
}

fn sanitize_filename(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else if c.is_whitespace() {
                '_'
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

fn guess_category(url: &str, title: Option<&str>) -> Option<String> {
    let url_lower = url.to_lowercase();
    let title_lower = title.map(|t| t.to_lowercase()).unwrap_or_default();
    let combined = format!("{} {}", url_lower, title_lower);

    // プログラミング関連
    if combined.contains("rust")
        || combined.contains("javascript")
        || combined.contains("python")
        || combined.contains("java")
        || combined.contains("git")
        || combined.contains("programming")
        || combined.contains("code")
    {
        return Some("プログラミング".to_string());
    }

    // データサイエンス関連
    if combined.contains("data")
        || combined.contains("science")
        || combined.contains("machine learning")
        || combined.contains("ai")
        || combined.contains("statistics")
    {
        return Some("データサイエンス".to_string());
    }

    // Web開発関連
    if combined.contains("web")
        || combined.contains("html")
        || combined.contains("css")
        || combined.contains("react")
        || combined.contains("vue")
    {
        return Some("Web開発".to_string());
    }

    // アーキテクチャ・設計
    if combined.contains("architecture")
        || combined.contains("design")
        || combined.contains("pattern")
        || combined.contains("clean")
    {
        return Some("アーキテクチャ".to_string());
    }

    // その他
    Some("その他".to_string())
}
