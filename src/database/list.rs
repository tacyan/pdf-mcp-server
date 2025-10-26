use super::models::PdfMetadata;
use crate::mcp::protocol::{CallToolResult, Content};
use anyhow::Result;
use std::collections::HashMap;

pub async fn list_pdfs_advanced(
    category: Option<&str>,
    author: Option<&str>,
    sort_by: Option<&str>,
    sort_order: Option<&str>,
) -> Result<CallToolResult> {
    let mut conn_guard = super::db::get_connection_guard()?;
    let conn = conn_guard.as_mut().unwrap();

    // WHERE句の構築
    let mut where_clauses = Vec::new();
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(cat) = category {
        where_clauses.push("category = ?");
        params_vec.push(Box::new(cat.to_string()));
    }

    if let Some(auth) = author {
        where_clauses.push("author LIKE ?");
        params_vec.push(Box::new(format!("%{}%", auth)));
    }

    let where_clause = if where_clauses.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", where_clauses.join(" AND "))
    };

    // ORDER BY句の構築
    let order_clause = match sort_by {
        Some("title") => "ORDER BY title",
        Some("author") => "ORDER BY author",
        Some("size") => "ORDER BY file_size",
        Some("date") | _ => "ORDER BY downloaded_at",
    };

    let order_direction = match sort_order {
        Some("asc") => "ASC",
        _ => "DESC",
    };

    let query = format!(
        "SELECT id, title, author, url, file_size, downloaded_at, extracted, category, tags, page_count
         FROM pdfs
         {}
         {} {}",
        where_clause, order_clause, order_direction
    );

    let mut stmt = conn.prepare(&query)?;

    // パラメータをバインド
    let param_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|b| b.as_ref()).collect();

    let pdfs: Vec<PdfMetadata> = stmt
        .query_map(param_refs.as_slice(), |row| {
            Ok(PdfMetadata {
                id: row.get(0)?,
                title: row.get(1)?,
                author: row.get(2)?,
                url: row.get(3)?,
                file_path: String::new(), // 一覧では不要
                file_size: row.get(4)?,
                hash: String::new(), // 一覧では不要
                downloaded_at: row
                    .get::<_, String>(5)?
                    .parse()
                    .unwrap_or_else(|_| chrono::Utc::now()),
                extracted: row.get::<_, i32>(6)? != 0,
                category: row.get(7)?,
                tags: row.get(8)?,
                page_count: row.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    if pdfs.is_empty() {
        return Ok(CallToolResult {
            content: vec![Content::Text {
                text: "📚 PDFが見つかりませんでした。\n\n最初のPDFをダウンロードしてみましょう！"
                    .to_string(),
            }],
            is_error: None,
        });
    }

    // カテゴリ別に集計
    let mut by_category: HashMap<String, Vec<&PdfMetadata>> = HashMap::new();
    for pdf in &pdfs {
        let cat = pdf.category.as_deref().unwrap_or("未分類");
        by_category.entry(cat.to_string()).or_default().push(pdf);
    }

    // 統計情報
    let total_count = pdfs.len();
    let total_size: i64 = pdfs.iter().map(|p| p.file_size).sum();
    let extracted_count = pdfs.iter().filter(|p| p.extracted).count();

    // 表形式で出力
    let mut output = String::new();

    output.push_str(
        "╔═══════════════════════════════════════════════════════════════════════════════╗\n",
    );
    output.push_str(
        "║                          📚 PDF ライブラリ                                     ║\n",
    );
    output.push_str(
        "╠═══════════════════════════════════════════════════════════════════════════════╣\n",
    );
    output.push_str(&format!(
        "║ 📊 統計: 合計 {} 冊 | 総サイズ {:.2} MB | テキスト抽出済み {} 冊              ║\n",
        total_count,
        total_size as f64 / 1024.0 / 1024.0,
        extracted_count
    ));
    output.push_str(
        "╚═══════════════════════════════════════════════════════════════════════════════╝\n\n",
    );

    // カテゴリごとに表示
    let mut categories: Vec<_> = by_category.keys().collect();
    categories.sort();

    for cat in categories {
        let books = &by_category[cat];
        output.push_str(&format!("📁 {} ({}冊)\n", cat, books.len()));
        output.push_str(
            "┌────────────────────────────────────────────────────────────────────────────┐\n",
        );

        for (idx, pdf) in books.iter().enumerate() {
            let title = pdf.title.as_deref().unwrap_or("タイトルなし");
            let author = pdf.author.as_deref().unwrap_or("著者不明");
            let size_mb = pdf.file_size as f64 / 1024.0 / 1024.0;
            let extracted = if pdf.extracted { "✓" } else { "○" };
            let tags = pdf
                .tags
                .as_ref()
                .map(|t| format!(" [{}]", t))
                .unwrap_or_default();

            output.push_str(&format!(
                "│ {:2}. {} {:<45} │\n",
                idx + 1,
                extracted,
                truncate(title, 45)
            ));
            output.push_str(&format!(
                "│     👤 {:<30} 📦 {:.1} MB{:<15}│\n",
                truncate(author, 30),
                size_mb,
                tags
            ));
            output.push_str(&format!("│     🆔 {}    │\n", &pdf.id[..16]));

            if idx < books.len() - 1 {
                output.push_str("├────────────────────────────────────────────────────────────────────────────┤\n");
            }
        }

        output.push_str(
            "└────────────────────────────────────────────────────────────────────────────┘\n\n",
        );
    }

    // 使い方ヒント
    output.push_str("💡 使い方:\n");
    output.push_str("  • テキスト抽出: 「[タイトル]のテキストを抽出して」\n");
    output.push_str("  • カテゴリで絞り込み: 「プログラミングのPDFを見せて」\n");
    output.push_str("  • 著者で絞り込み: 「[著者名]の本を見せて」\n");
    output.push_str("  • Google Driveにアップロード: 「[タイトル]をDriveにアップロードして」\n");

    Ok(CallToolResult {
        content: vec![Content::Text { text: output }],
        is_error: None,
    })
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        format!("{:<width$}", s, width = max_len)
    } else {
        format!("{:<width$}...", &s[..max_len - 3], width = max_len)
    }
}
