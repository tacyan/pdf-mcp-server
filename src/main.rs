mod database;
mod drive;
mod mcp;
mod pdf;

use anyhow::Result;
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // ログの初期化
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .with_writer(std::io::stderr)
        .init();

    // データベースの初期化
    database::db::init_database()?;

    // MCPサーバーの起動
    mcp::server::McpServer::run().await?;

    Ok(())
}
