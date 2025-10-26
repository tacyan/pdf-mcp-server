use crate::mcp::protocol::{CallToolResult, Content};
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PdfSearchResult {
    pub title: String,
    pub url: String,
    pub description: String,
    pub source: String,
}

/// 無料PDF技術書のカタログ
/// 人気の高いDRMフリー技術書を提供
pub fn get_popular_free_pdfs(query: &str) -> Vec<PdfSearchResult> {
    let query_lower = query.to_lowercase();
    let mut results = Vec::new();

    // Pro Git
    if query_lower.contains("git")
        || query_lower.contains("version")
        || query_lower.contains("バージョン")
    {
        results.push(PdfSearchResult {
            title: "Pro Git".to_string(),
            url: "https://github.com/progit/progit2/releases/download/2.1.362/progit.pdf"
                .to_string(),
            description: "Scott Chacon & Ben Straub著。Gitの基礎から応用まで網羅した公式ガイド"
                .to_string(),
            source: "GitHub".to_string(),
        });
    }

    // Python
    if query_lower.contains("python") || query_lower.contains("パイソン") {
        results.push(PdfSearchResult {
            title: "Think Python".to_string(),
            url: "https://greenteapress.com/thinkpython2/thinkpython2.pdf".to_string(),
            description: "Allen B. Downey著。Python初心者向けの入門書".to_string(),
            source: "Green Tea Press".to_string(),
        });

        results.push(PdfSearchResult {
            title: "Python Data Science Handbook".to_string(),
            url: "https://github.com/jakevdp/PythonDataScienceHandbook/blob/master/notebooks/PythonDataScienceHandbook.pdf".to_string(),
            description: "Jake VanderPlas著。NumPy、Pandas、Matplotlib、Scikit-learnの完全ガイド".to_string(),
            source: "GitHub".to_string(),
        });
    }

    // JavaScript
    if query_lower.contains("javascript") || query_lower.contains("js") {
        results.push(PdfSearchResult {
            title: "Eloquent JavaScript".to_string(),
            url: "https://eloquentjavascript.net/Eloquent_JavaScript.pdf".to_string(),
            description: "Marijn Haverbeke著。JavaScriptの基礎から応用まで".to_string(),
            source: "eloquentjavascript.net".to_string(),
        });

        results.push(PdfSearchResult {
            title: "You Don't Know JS".to_string(),
            url: "https://github.com/getify/You-Dont-Know-JS".to_string(),
            description: "Kyle Simpson著。JavaScriptの深い理解を目指すシリーズ".to_string(),
            source: "GitHub".to_string(),
        });
    }

    // Rust
    if query_lower.contains("rust") || query_lower.contains("ラスト") {
        results.push(PdfSearchResult {
            title: "The Rust Programming Language".to_string(),
            url: "https://doc.rust-lang.org/book/".to_string(),
            description: "Rust公式ブック。所有権、ライフタイム、並行性など".to_string(),
            source: "rust-lang.org".to_string(),
        });
    }

    // Go
    if query_lower.contains("go") || query_lower.contains("golang") {
        results.push(PdfSearchResult {
            title: "The Go Programming Language".to_string(),
            url: "https://www.gopl.io/".to_string(),
            description: "Alan Donovan & Brian Kernighan著。Go言語の実践的ガイド".to_string(),
            source: "gopl.io".to_string(),
        });
    }

    // Data Science
    if query_lower.contains("data")
        || query_lower.contains("データ")
        || query_lower.contains("machine learning")
    {
        results.push(PdfSearchResult {
            title: "Introduction to Statistical Learning".to_string(),
            url: "https://www.statlearning.com/".to_string(),
            description: "統計的学習の基礎。R言語での実装例付き".to_string(),
            source: "statlearning.com".to_string(),
        });
    }

    // Linux
    if query_lower.contains("linux") || query_lower.contains("リナックス") {
        results.push(PdfSearchResult {
            title: "The Linux Command Line".to_string(),
            url: "https://sourceforge.net/projects/linuxcommand/files/TLCL/19.01/TLCL-19.01.pdf"
                .to_string(),
            description: "William Shotts著。Linuxコマンドラインの完全ガイド".to_string(),
            source: "SourceForge".to_string(),
        });
    }

    // Docker
    if query_lower.contains("docker")
        || query_lower.contains("container")
        || query_lower.contains("コンテナ")
    {
        results.push(PdfSearchResult {
            title: "Docker Deep Dive".to_string(),
            url: "https://github.com/nigelpoulton/docker-deepdive".to_string(),
            description: "Nigel Poulton著。Dockerの基礎から実践まで".to_string(),
            source: "GitHub".to_string(),
        });
    }

    // Kubernetes
    if query_lower.contains("kubernetes") || query_lower.contains("k8s") {
        results.push(PdfSearchResult {
            title: "Kubernetes Documentation".to_string(),
            url: "https://kubernetes.io/docs/".to_string(),
            description: "Kubernetes公式ドキュメント".to_string(),
            source: "kubernetes.io".to_string(),
        });
    }

    // 検索結果がない場合は人気の本を表示
    if results.is_empty() {
        results.push(PdfSearchResult {
            title: "Pro Git".to_string(),
            url: "https://github.com/progit/progit2/releases/download/2.1.362/progit.pdf"
                .to_string(),
            description: "Gitの完全ガイド（人気No.1）".to_string(),
            source: "GitHub".to_string(),
        });
        results.push(PdfSearchResult {
            title: "Think Python".to_string(),
            url: "https://greenteapress.com/thinkpython2/thinkpython2.pdf".to_string(),
            description: "Python入門書（初心者向け）".to_string(),
            source: "Green Tea Press".to_string(),
        });
        results.push(PdfSearchResult {
            title: "Eloquent JavaScript".to_string(),
            url: "https://eloquentjavascript.net/Eloquent_JavaScript.pdf".to_string(),
            description: "JavaScript完全ガイド".to_string(),
            source: "eloquentjavascript.net".to_string(),
        });
    }

    results
}

/// PDFを検索してClaude MCPフォーマットで返す
pub async fn search_free_pdfs(query: &str) -> Result<CallToolResult> {
    let results = get_popular_free_pdfs(query);

    if results.is_empty() {
        return Ok(CallToolResult {
            content: vec![Content::Text {
                text: format!("「{}」に関連するPDFが見つかりませんでした。", query),
            }],
            is_error: Some(false),
        });
    }

    let mut output = format!(
        "🔍 「{}」の検索結果: {}件のPDFが見つかりました\n\n",
        query,
        results.len()
    );

    for (i, result) in results.iter().enumerate() {
        output.push_str(&format!(
            "{}. 📚 {}\n   📎 URL: {}\n   📝 説明: {}\n   🏷️  提供元: {}\n\n",
            i + 1,
            result.title,
            result.url,
            result.description,
            result.source
        ));
    }

    output.push_str("💡 ダウンロードするには:\n");
    output.push_str("   「[番号]番目のPDFをダウンロードして」と言うか、\n");
    output.push_str("   「[タイトル名]をダウンロードして」と言ってください。\n");

    Ok(CallToolResult {
        content: vec![Content::Text { text: output }],
        is_error: Some(false),
    })
}
