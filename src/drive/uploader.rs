use crate::mcp::protocol::{CallToolResult, Content};
use anyhow::{Context, Result};
use google_drive3::{api::File, hyper, hyper_rustls, DriveHub};
use std::path::Path;
use yup_oauth2::{InstalledFlowAuthenticator, InstalledFlowReturnMethod};

pub async fn upload_to_drive(pdf_id: &str, folder_id: Option<&str>) -> Result<CallToolResult> {
    tracing::info!("Uploading PDF to Google Drive: {}", pdf_id);

    // データベースからメタデータを取得
    let metadata = crate::database::db::get_pdf_metadata(pdf_id).await?;

    let file_path = Path::new(&metadata.file_path);
    if !file_path.exists() {
        anyhow::bail!("PDF file not found: {}", file_path.display());
    }

    // Google Drive認証
    let auth = get_authenticator().await?;

    // Drive APIクライアントを作成
    let connector = hyper_rustls::HttpsConnectorBuilder::new()
        .with_native_roots()?
        .https_only()
        .enable_http1()
        .build();

    let hub = DriveHub::new(hyper::Client::builder().build(connector), auth);

    // ファイルメタデータを準備
    let file_name = metadata
        .title
        .as_ref()
        .map(|t| format!("{}.pdf", t))
        .unwrap_or_else(|| format!("{}.pdf", pdf_id));

    let mut file = File::default();
    file.name = Some(file_name.clone());
    file.mime_type = Some("application/pdf".to_string());

    if let Some(fid) = folder_id {
        file.parents = Some(vec![fid.to_string()]);
    }

    // ファイルをアップロード
    let file_content = std::fs::read(file_path)?;

    let result = hub
        .files()
        .create(file)
        .upload(
            std::io::Cursor::new(file_content),
            "application/pdf".parse()?,
        )
        .await?;

    let file_id = result.1.id.as_ref().context("No file ID returned")?;
    let web_view_link = result
        .1
        .web_view_link
        .as_ref()
        .map(|s| s.as_str())
        .unwrap_or("N/A");

    let message = format!(
        "✓ PDF uploaded to Google Drive\n\
         File: {}\n\
         Drive ID: {}\n\
         Link: {}",
        file_name, file_id, web_view_link
    );

    tracing::info!("{}", message);

    Ok(CallToolResult {
        content: vec![Content::Text { text: message }],
        is_error: None,
    })
}

async fn get_authenticator(
) -> Result<
    yup_oauth2::authenticator::Authenticator<
        hyper_rustls::HttpsConnector<hyper::client::connect::HttpConnector>,
    >,
> {
    let secret_path = get_credentials_path()?;

    if !secret_path.exists() {
        anyhow::bail!(
            "Google OAuth credentials not found.\n\
             Please create a credentials.json file at: {}\n\
             \n\
             To get credentials:\n\
             1. Go to https://console.cloud.google.com/\n\
             2. Create a new project or select existing one\n\
             3. Enable Google Drive API\n\
             4. Create OAuth 2.0 credentials (Desktop app)\n\
             5. Download and save as credentials.json",
            secret_path.display()
        );
    }

    let secret = yup_oauth2::read_application_secret(&secret_path).await?;

    let auth = InstalledFlowAuthenticator::builder(secret, InstalledFlowReturnMethod::HTTPRedirect)
        .persist_tokens_to_disk(get_token_cache_path()?)
        .build()
        .await?;

    Ok(auth)
}

fn get_credentials_path() -> Result<std::path::PathBuf> {
    let home = dirs::home_dir().context("Could not find home directory")?;
    Ok(home
        .join(".pdf-mcp-server")
        .join("google-credentials.json"))
}

fn get_token_cache_path() -> Result<std::path::PathBuf> {
    let home = dirs::home_dir().context("Could not find home directory")?;
    Ok(home.join(".pdf-mcp-server").join("token_cache.json"))
}
