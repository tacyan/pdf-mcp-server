use crate::mcp::protocol::{CallToolResult, Content};
use anyhow::{Context, Result};
use std::path::Path;

pub async fn extract_text(pdf_id: &str) -> Result<CallToolResult> {
    tracing::info!("Extracting text from PDF: {}", pdf_id);

    // データベースからメタデータを取得
    let metadata = crate::database::db::get_pdf_metadata(pdf_id).await?;

    let file_path = Path::new(&metadata.file_path);
    if !file_path.exists() {
        anyhow::bail!("PDF file not found: {}", file_path.display());
    }

    // PDFからテキストを抽出
    let text = pdf_extract::extract_text(&file_path)
        .context("Failed to extract text from PDF")?;

    // 抽出したテキストを保存
    let text_path = file_path.with_extension("txt");
    std::fs::write(&text_path, &text).context("Failed to save extracted text")?;

    // データベースを更新
    crate::database::db::mark_pdf_extracted(pdf_id).await?;

    let message = format!(
        "✓ Text extracted successfully\n\
         PDF ID: {}\n\
         Characters: {}\n\
         Output: {}",
        pdf_id,
        text.len(),
        text_path.display()
    );

    tracing::info!("{}", message);

    Ok(CallToolResult {
        content: vec![Content::Text { text: message }],
        is_error: None,
    })
}
