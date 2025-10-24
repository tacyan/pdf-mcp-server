use super::protocol::{CallToolResult, Tool};
use anyhow::Result;
use serde_json::json;
use std::collections::HashMap;

pub fn get_available_tools() -> Vec<Tool> {
    vec![
        Tool {
            name: "download_pdf".to_string(),
            description: "DRMフリーPDFをURLからダウンロードします".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "url": {
                        "type": "string",
                        "description": "ダウンロードするPDFのURL"
                    },
                    "title": {
                        "type": "string",
                        "description": "書籍のタイトル（オプション）"
                    },
                    "author": {
                        "type": "string",
                        "description": "著者名（オプション）"
                    }
                },
                "required": ["url"]
            }),
        },
        Tool {
            name: "extract_text".to_string(),
            description: "PDFファイルからテキストを抽出します".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "pdf_id": {
                        "type": "string",
                        "description": "PDFのID（ダウンロード時に返される）"
                    }
                },
                "required": ["pdf_id"]
            }),
        },
        Tool {
            name: "list_pdfs".to_string(),
            description: "管理されているPDFの一覧を表形式で表示します。カテゴリ、著者、ソート順でフィルタリング可能".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "category": {
                        "type": "string",
                        "description": "カテゴリで絞り込み（例: プログラミング、データサイエンス、Web開発）"
                    },
                    "author": {
                        "type": "string",
                        "description": "著者名で絞り込み（部分一致）"
                    },
                    "sort_by": {
                        "type": "string",
                        "enum": ["title", "author", "size", "date"],
                        "description": "ソート基準（title:タイトル順、author:著者順、size:サイズ順、date:追加日順）"
                    },
                    "sort_order": {
                        "type": "string",
                        "enum": ["asc", "desc"],
                        "description": "ソート順（asc:昇順、desc:降順）デフォルトは降順"
                    }
                }
            }),
        },
        Tool {
            name: "upload_to_drive".to_string(),
            description: "PDFをGoogle Driveにアップロードします".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "pdf_id": {
                        "type": "string",
                        "description": "アップロードするPDFのID"
                    },
                    "folder_id": {
                        "type": "string",
                        "description": "Google DriveのフォルダID（オプション）"
                    }
                },
                "required": ["pdf_id"]
            }),
        },
        Tool {
            name: "search_pdfs".to_string(),
            description: "ローカルのダウンロード済みPDFからタイトルや著者名で検索します".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "検索クエリ"
                    }
                },
                "required": ["query"]
            }),
        },
        Tool {
            name: "search_free_pdfs".to_string(),
            description: "オンラインで無料のDRMフリー技術書PDFを検索します。Git、Python、JavaScript、Rust、Go、Linux、Docker、データサイエンスなどのキーワードで検索できます".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "検索したい技術やトピック（例: Python、Git、JavaScript、Docker、機械学習など）"
                    }
                },
                "required": ["query"]
            }),
        },
    ]
}

pub async fn execute_tool(
    name: &str,
    arguments: &HashMap<String, serde_json::Value>,
) -> Result<CallToolResult> {
    match name {
        "download_pdf" => {
            let url = arguments
                .get("url")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("url is required"))?;

            let title = arguments.get("title").and_then(|v| v.as_str());
            let author = arguments.get("author").and_then(|v| v.as_str());

            crate::pdf::downloader::download_pdf(url, title, author).await
        }
        "extract_text" => {
            let pdf_id = arguments
                .get("pdf_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("pdf_id is required"))?;

            crate::pdf::extractor::extract_text(pdf_id).await
        }
        "list_pdfs" => {
            let category = arguments.get("category").and_then(|v| v.as_str());
            let author = arguments.get("author").and_then(|v| v.as_str());
            let sort_by = arguments.get("sort_by").and_then(|v| v.as_str());
            let sort_order = arguments.get("sort_order").and_then(|v| v.as_str());

            crate::database::list::list_pdfs_advanced(category, author, sort_by, sort_order).await
        }
        "upload_to_drive" => {
            let pdf_id = arguments
                .get("pdf_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("pdf_id is required"))?;

            let folder_id = arguments.get("folder_id").and_then(|v| v.as_str());

            crate::drive::uploader::upload_to_drive(pdf_id, folder_id).await
        }
        "search_pdfs" => {
            let query = arguments
                .get("query")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("query is required"))?;

            crate::database::db::search_pdfs(query).await
        }
        "search_free_pdfs" => {
            let query = arguments
                .get("query")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("query is required"))?;

            crate::pdf::searcher::search_free_pdfs(query).await
        }
        _ => Err(anyhow::anyhow!("Unknown tool: {}", name)),
    }
}
