mod cli;
mod database;
mod drive;
mod mcp;
mod pdf;

use anyhow::Result;
use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::cli::config::{run_config_command, ConfigArgs};

#[derive(Parser, Debug)]
#[command(author, version, about = "PDF MCP Server", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Cursor や Codex 向けの設定テンプレートを生成します
    Config(ConfigArgs),
    /// MCP サーバーを起動します（省略時もこの動作）
    Run(RunArgs),
}

#[derive(Args, Debug, Default)]
struct RunArgs {
    #[arg(long, value_enum, default_value_t = Transport::Stdio)]
    /// 使用するトランスポート方式（現在は stdio のみ対応）
    transport: Transport,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
enum Transport {
    Stdio,
}

impl Default for Transport {
    fn default() -> Self {
        Transport::Stdio
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Config(args)) => {
            run_config_command(args)?;
            Ok(())
        }
        Some(Commands::Run(args)) => run_server(args).await,
        None => run_server(RunArgs::default()).await,
    }
}

async fn run_server(args: RunArgs) -> Result<()> {
    init_logging();

    database::db::init_database()?;

    match args.transport {
        Transport::Stdio => mcp::server::McpServer::run().await?,
    }

    Ok(())
}

fn init_logging() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .with_writer(std::io::stderr)
        .try_init();
}
