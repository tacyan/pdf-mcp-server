use super::models::PdfMetadata;
use crate::mcp::protocol::{CallToolResult, Content};
use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::path::PathBuf;
use std::sync::Mutex;

lazy_static::lazy_static! {
    static ref DB_CONN: Mutex<Option<Connection>> = Mutex::new(None);
}

pub fn init_database() -> Result<()> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;

    // 既存のテーブルスキーマを確認
    let table_info: Result<Vec<String>, _> = conn
        .prepare("PRAGMA table_info(pdfs)")?
        .query_map([], |row| row.get(1))?
        .collect();

    let existing_columns: Vec<String> = table_info.unwrap_or_default();

    // テーブルが存在しない場合は作成
    conn.execute(
        "CREATE TABLE IF NOT EXISTS pdfs (
            id TEXT PRIMARY KEY,
            title TEXT,
            author TEXT,
            url TEXT NOT NULL,
            file_path TEXT NOT NULL,
            file_size INTEGER NOT NULL,
            hash TEXT NOT NULL,
            downloaded_at TEXT NOT NULL,
            extracted INTEGER NOT NULL DEFAULT 0,
            category TEXT,
            tags TEXT,
            page_count INTEGER
        )",
        [],
    )?;

    // 既存のテーブルに新しいカラムを追加（マイグレーション）
    if !existing_columns.is_empty() {
        if !existing_columns.contains(&"category".to_string()) {
            conn.execute("ALTER TABLE pdfs ADD COLUMN category TEXT", [])?;
        }
        if !existing_columns.contains(&"tags".to_string()) {
            conn.execute("ALTER TABLE pdfs ADD COLUMN tags TEXT", [])?;
        }
        if !existing_columns.contains(&"page_count".to_string()) {
            conn.execute("ALTER TABLE pdfs ADD COLUMN page_count INTEGER", [])?;
        }
    }

    *DB_CONN.lock().unwrap() = Some(conn);
    Ok(())
}

pub async fn save_pdf_metadata(metadata: &PdfMetadata) -> Result<()> {
    let mut conn = get_connection()?;
    let conn = conn.as_mut().unwrap();

    conn.execute(
        "INSERT OR REPLACE INTO pdfs
         (id, title, author, url, file_path, file_size, hash, downloaded_at, extracted, category, tags, page_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            metadata.id,
            metadata.title,
            metadata.author,
            metadata.url,
            metadata.file_path,
            metadata.file_size,
            metadata.hash,
            metadata.downloaded_at.to_rfc3339(),
            if metadata.extracted { 1 } else { 0 },
            metadata.category,
            metadata.tags,
            metadata.page_count
        ],
    )?;

    Ok(())
}

pub async fn get_pdf_metadata(id: &str) -> Result<PdfMetadata> {
    let mut conn = get_connection()?;
    let conn = conn.as_mut().unwrap();

    let mut stmt = conn.prepare(
        "SELECT id, title, author, url, file_path, file_size, hash, downloaded_at, extracted, category, tags, page_count
         FROM pdfs WHERE id = ?1",
    )?;

    let metadata = stmt.query_row(params![id], |row| {
        Ok(PdfMetadata {
            id: row.get(0)?,
            title: row.get(1)?,
            author: row.get(2)?,
            url: row.get(3)?,
            file_path: row.get(4)?,
            file_size: row.get(5)?,
            hash: row.get(6)?,
            downloaded_at: row
                .get::<_, String>(7)?
                .parse()
                .unwrap_or_else(|_| chrono::Utc::now()),
            extracted: row.get::<_, i32>(8)? != 0,
            category: row.get(9)?,
            tags: row.get(10)?,
            page_count: row.get(11)?,
        })
    })?;

    Ok(metadata)
}


#[allow(dead_code)]
pub async fn list_pdfs() -> Result<CallToolResult> {
    let mut conn = get_connection()?;
    let conn = conn.as_mut().unwrap();

    let mut stmt = conn.prepare(
        "SELECT id, title, author, url, file_size, downloaded_at, extracted
         FROM pdfs ORDER BY downloaded_at DESC",
    )?;

    let pdfs = stmt
        .query_map([], |row| {
            Ok(format!(
                "📄 {}\n   ID: {}\n   Author: {}\n   Size: {} bytes\n   Extracted: {}\n",
                row.get::<_, Option<String>>(1)?
                    .unwrap_or_else(|| "Unknown".to_string()),
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(2)?
                    .unwrap_or_else(|| "Unknown".to_string()),
                row.get::<_, i64>(4)?,
                if row.get::<_, i32>(6)? != 0 {
                    "Yes"
                } else {
                    "No"
                }
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let text = if pdfs.is_empty() {
        "No PDFs found in the database.".to_string()
    } else {
        format!("Found {} PDF(s):\n\n{}", pdfs.len(), pdfs.join("\n"))
    };

    Ok(CallToolResult {
        content: vec![Content::Text { text }],
        is_error: None,
    })
}

pub async fn search_pdfs(query: &str) -> Result<CallToolResult> {
    let mut conn = get_connection()?;
    let conn = conn.as_mut().unwrap();

    let search_pattern = format!("%{}%", query);
    let mut stmt = conn.prepare(
        "SELECT id, title, author, url, file_size, downloaded_at, extracted
         FROM pdfs
         WHERE title LIKE ?1 OR author LIKE ?1
         ORDER BY downloaded_at DESC",
    )?;

    let pdfs = stmt
        .query_map(params![search_pattern], |row| {
            Ok(format!(
                "📄 {}\n   ID: {}\n   Author: {}\n   Size: {} bytes\n",
                row.get::<_, Option<String>>(1)?
                    .unwrap_or_else(|| "Unknown".to_string()),
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(2)?
                    .unwrap_or_else(|| "Unknown".to_string()),
                row.get::<_, i64>(4)?
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let text = if pdfs.is_empty() {
        format!("No PDFs found matching '{}'", query)
    } else {
        format!(
            "Found {} PDF(s) matching '{}':\n\n{}",
            pdfs.len(),
            query,
            pdfs.join("\n")
        )
    };

    Ok(CallToolResult {
        content: vec![Content::Text { text }],
        is_error: None,
    })
}

pub async fn mark_pdf_extracted(id: &str) -> Result<()> {
    let mut conn = get_connection()?;
    let conn = conn.as_mut().unwrap();

    conn.execute("UPDATE pdfs SET extracted = 1 WHERE id = ?1", params![id])?;

    Ok(())
}

fn get_connection() -> Result<std::sync::MutexGuard<'static, Option<Connection>>> {
    let guard = DB_CONN.lock().unwrap();
    if guard.is_none() {
        drop(guard);
        init_database()?;
        return Ok(DB_CONN.lock().unwrap());
    }
    Ok(guard)
}

pub fn get_connection_guard() -> Result<std::sync::MutexGuard<'static, Option<Connection>>> {
    get_connection()
}

fn get_db_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Could not find home directory")?;
    let db_dir = home.join(".pdf-mcp-server");
    std::fs::create_dir_all(&db_dir)?;
    Ok(db_dir.join("pdfs.db"))
}
