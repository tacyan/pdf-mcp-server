use std::{
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::{bail, Context, Result};
use clap::{Args, ValueEnum};
use serde_json::json;

#[derive(Args, Debug, Clone)]
pub struct ConfigArgs {
    #[arg(value_enum, help = "出力するクライアントの種類を指定します")]
    pub client: ConfigClient,
    #[arg(
        long,
        value_name = "FILE",
        help = "テンプレートを書き出すファイルパス。省略時は標準出力のみ"
    )]
    pub output: Option<PathBuf>,
    #[arg(long, help = "ファイルが存在する場合でも強制的に上書きします")]
    pub force: bool,
    #[arg(
        long,
        help = "推奨の保存先へ自動で書き込みます（既存ファイルがある場合は --force が必要）"
    )]
    pub apply_default: bool,
}

#[derive(ValueEnum, Debug, Clone, Copy)]
pub enum ConfigClient {
    ClaudeDesktop,
    Cursor,
    Codex,
}

struct ClientTemplate {
    title: &'static str,
    steps: Vec<String>,
    recommended_paths: Vec<&'static str>,
    snippet: String,
    format_label: &'static str,
    note: Option<String>,
}

pub fn run_config_command(args: ConfigArgs) -> Result<()> {
    let exe_path = std::env::current_exe().with_context(|| {
        "実行ファイルの絶対パスを取得できませんでした。ビルドが完了しているか確認してください"
    })?;
    let exe_display = exe_path
        .canonicalize()
        .unwrap_or(exe_path)
        .display()
        .to_string();

    let template = build_template(args.client, &exe_display)?;

    print_instructions(&template);

    if let Some(output) = args.output.as_ref() {
        write_snippet(output, args.force, &template.snippet)?;
    }

    if args.apply_default {
        apply_default_path(args.client, args.force, &template.snippet)?;
    }

    Ok(())
}

fn build_template(client: ConfigClient, exe_path: &str) -> Result<ClientTemplate> {
    match client {
        ConfigClient::ClaudeDesktop => build_claude_template(exe_path),
        ConfigClient::Cursor => build_cursor_template(exe_path),
        ConfigClient::Codex => build_codex_template(exe_path),
    }
}

fn build_claude_template(exe_path: &str) -> Result<ClientTemplate> {
    let json_template = json!({
        "mcpServers": {
            "pdf-manager": {
                "command": exe_path,
                "args": [],
                "env": {}
            }
        }
    });

    Ok(ClientTemplate {
        title: "Claude Desktop 用セットアップ", // Japanese text
        steps: vec![
            "Claude Desktop を終了します。".to_string(),
            "設定ファイル claude_desktop_config.json を開き、既存の mcpServers に以下を追記するか、空ならまるごと貼り付けます。".to_string(),
            "保存したら Claude Desktop を再起動し、ツール一覧に “PDF MCP Server” が表示されることを確認します。".to_string(),
        ],
        recommended_paths: vec![
            "macOS: ~/Library/Application Support/Claude/claude_desktop_config.json",
            "Windows: %APPDATA%\\Claude\\claude_desktop_config.json",
            "Linux: ~/.config/Claude/claude_desktop_config.json",
        ],
        snippet: serde_json::to_string_pretty(&json_template)?,
        format_label: "JSON",
        note: Some("既に他の MCP サーバーが定義されている場合は、".to_string()
            + "\"pdf-manager\" ブロックだけを追加してください。"),
    })
}

fn build_cursor_template(exe_path: &str) -> Result<ClientTemplate> {
    let json_template = json!({
        "mcpServers": {
            "pdf-manager": {
                "transport": {
                    "type": "stdio",
                    "command": exe_path,
                    "args": [],
                    "env": {}
                }
            }
        }
    });

    Ok(ClientTemplate {
        title: "Cursor 用セットアップ",
        steps: vec![
            "Cursor のコマンドパレット（macOS: ⌘K、Windows/Linux: Ctrl+K）で “Open mcp.json” を選択します。".to_string(),
            "開いた mcp.json の mcpServers に以下を追加するか、ファイルが空なら貼り付けます。".to_string(),
            "保存後に Cursor を再起動、もしくは “Reload MCP Servers” を実行して反映させます。".to_string(),
        ],
        recommended_paths: vec![
            "macOS/Linux: ~/.cursor/mcp.json",
            "Windows: %APPDATA%\\Cursor\\mcp.json",
        ],
        snippet: serde_json::to_string_pretty(&json_template)?,
        format_label: "JSON",
        note: Some("複数の MCP サーバーを登録する場合は、既存の mcpServers オブジェクトに `\"pdf-manager\"` を追加してください。".to_string()),
    })
}

fn build_codex_template(exe_path: &str) -> Result<ClientTemplate> {
    let escaped_path = escape_toml_string(exe_path);

    let snippet = format!(
        "[mcp_servers.pdf_manager]\ntransport = \"stdio\"\ncommand = \"{exe}\"\nargs = []\nenv = {{}}\n",
        exe = escaped_path
    );

    Ok(ClientTemplate {
        title: "Codex CLI / Codex IDE 用セットアップ",
        steps: vec![
            "Codex CLI で `codex config edit` を実行するか、設定ファイルを直接開きます。".to_string(),
            "[mcp_servers] テーブルに以下のブロックを追加します。既にセクションがある場合は pdf_manager ブロックのみ追加してください。".to_string(),
            "保存後 `codex mcp list` または IDE 側で再読み込みし、PDF MCP Server が見えることを確認します。".to_string(),
        ],
        recommended_paths: vec![
            "macOS/Linux: ~/.codex/config.toml",
            "Windows: %APPDATA%\\Codex\\config.toml",
        ],
        snippet,
        format_label: "TOML",
        note: Some("Codex で HTTP/SSE トランスポートを利用する場合は、transport の値を適宜変更してください（本テンプレートは stdio 向けです）。".to_string()),
    })
}

fn print_instructions(template: &ClientTemplate) {
    println!("{}\n", template.title);

    for (index, step) in template.steps.iter().enumerate() {
        println!("{}. {}", index + 1, step);
    }

    if !template.recommended_paths.is_empty() {
        println!("\n推奨配置先:");
        for path in &template.recommended_paths {
            println!("- {}", path);
        }
    }

    println!(
        "\n--- {} テンプレート（コピーしてご利用ください） ---\n{}",
        template.format_label, template.snippet
    );

    if let Some(note) = &template.note {
        println!("\n💡 ヒント: {}", note);
    }
}

fn apply_default_path(client: ConfigClient, force: bool, snippet: &str) -> Result<()> {
    let path = default_path_for(client).with_context(|| match client {
        ConfigClient::ClaudeDesktop => "Claude Desktop の既定パスを特定できませんでした。環境変数 HOME / APPDATA を確認してください。",
        ConfigClient::Cursor => "Cursor の既定パスを特定できませんでした。HOME / APPDATA が設定されているか確認してください。",
        ConfigClient::Codex => "Codex の既定パスを特定できませんでした。HOME / APPDATA が設定されているか確認してください。",
    })?;

    write_snippet(&path, force, snippet)
}

fn default_path_for(client: ConfigClient) -> Option<PathBuf> {
    match client {
        ConfigClient::ClaudeDesktop => {
            if cfg!(target_os = "windows") {
                env::var_os("APPDATA")
                    .map(PathBuf::from)
                    .map(|p| p.join("Claude").join("claude_desktop_config.json"))
            } else if cfg!(target_os = "macos") {
                dirs::home_dir().map(|home| {
                    home.join("Library")
                        .join("Application Support")
                        .join("Claude")
                        .join("claude_desktop_config.json")
                })
            } else {
                dirs::home_dir().map(|home| {
                    home.join(".config")
                        .join("Claude")
                        .join("claude_desktop_config.json")
                })
            }
        }
        ConfigClient::Cursor => {
            if cfg!(target_os = "windows") {
                env::var_os("APPDATA")
                    .map(PathBuf::from)
                    .map(|p| p.join("Cursor").join("mcp.json"))
            } else {
                dirs::home_dir().map(|home| home.join(".cursor").join("mcp.json"))
            }
        }
        ConfigClient::Codex => {
            if cfg!(target_os = "windows") {
                env::var_os("APPDATA")
                    .map(PathBuf::from)
                    .map(|p| p.join("Codex").join("config.toml"))
            } else {
                dirs::home_dir().map(|home| home.join(".codex").join("config.toml"))
            }
        }
    }
}

fn write_snippet(path: &Path, force: bool, snippet: &str) -> Result<()> {
    if path.exists() && !force {
        bail!(
            "{} は既に存在します。--force を付けて再実行するか、別のパスを指定してください。",
            path.display()
        );
    }

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).with_context(|| {
                format!(
                    "親ディレクトリ {} を作成できませんでした。権限とパスを確認してください",
                    parent.display()
                )
            })?;
        }
    }

    fs::write(path, snippet).with_context(|| {
        format!(
            "テンプレートを {} に書き込めませんでした。権限と空き容量を確認してください",
            path.display()
        )
    })?;

    println!("\n✅ テンプレートを書き出しました: {}", path.display());
    println!("   既存ファイルを書き換えた場合は必ずバックアップを確認してください。");

    Ok(())
}

fn escape_toml_string(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}
