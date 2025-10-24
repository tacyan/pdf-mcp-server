use super::protocol::*;
use super::tools;
use anyhow::Result;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

pub struct McpServer;

impl McpServer {
    pub async fn run() -> Result<()> {
        tracing::info!("PDF MCP Server starting...");

        let stdin = tokio::io::stdin();
        let mut stdout = tokio::io::stdout();
        let mut reader = BufReader::new(stdin);
        let mut line = String::new();

        loop {
            line.clear();
            let bytes_read = reader.read_line(&mut line).await?;

            if bytes_read == 0 {
                break; // EOF
            }

            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            tracing::debug!("Received: {}", trimmed);

            match Self::handle_request(trimmed).await {
                Ok(Some(response)) => {
                    let response_json = serde_json::to_string(&response)?;
                    tracing::debug!("Sending: {}", response_json);
                    stdout.write_all(response_json.as_bytes()).await?;
                    stdout.write_all(b"\n").await?;
                    stdout.flush().await?;
                }
                Ok(None) => {
                    // notification - no response
                    tracing::debug!("Notification received, no response needed");
                }
                Err(e) => {
                    tracing::error!("Error handling request: {}", e);
                    let error_response = JsonRpcResponse::error(
                        None,
                        -32603,
                        format!("Internal error: {}", e),
                    );
                    let response_json = serde_json::to_string(&error_response)?;
                    stdout.write_all(response_json.as_bytes()).await?;
                    stdout.write_all(b"\n").await?;
                    stdout.flush().await?;
                }
            }
        }

        Ok(())
    }

    async fn handle_request(request_str: &str) -> Result<Option<JsonRpcResponse>> {
        let request: JsonRpcRequest = serde_json::from_str(request_str)?;

        match request.method.as_str() {
            "initialize" => {
                let result = InitializeResult {
                    protocol_version: "2024-11-05".to_string(),
                    capabilities: ServerCapabilities {
                        tools: Some(ToolsCapability { supported: true }),
                    },
                    server_info: ServerInfo {
                        name: "PDF MCP Server".to_string(),
                        version: env!("CARGO_PKG_VERSION").to_string(),
                    },
                };
                Ok(Some(JsonRpcResponse::success(
                    request.id,
                    serde_json::to_value(result)?,
                )))
            }
            "initialized" | "notifications/initialized" => {
                // notification - no response needed
                Ok(None)
            }
            "tools/list" => {
                let tools = tools::get_available_tools();
                let result = ListToolsResult { tools };
                Ok(Some(JsonRpcResponse::success(
                    request.id,
                    serde_json::to_value(result)?,
                )))
            }
            "prompts/list" => {
                // プロンプト機能は未実装だが、空の配列を返す
                Ok(Some(JsonRpcResponse::success(
                    request.id,
                    serde_json::json!({"prompts": []}),
                )))
            }
            "resources/list" => {
                // リソース機能は未実装だが、空の配列を返す
                Ok(Some(JsonRpcResponse::success(
                    request.id,
                    serde_json::json!({"resources": []}),
                )))
            }
            "tools/call" => {
                let params: CallToolRequest = serde_json::from_value(
                    request.params.ok_or_else(|| anyhow::anyhow!("params required"))?,
                )?;

                let arguments = params.arguments.unwrap_or_default();

                match tools::execute_tool(&params.name, &arguments).await {
                    Ok(result) => Ok(Some(JsonRpcResponse::success(
                        request.id,
                        serde_json::to_value(result)?,
                    ))),
                    Err(e) => {
                        let error_result = CallToolResult {
                            content: vec![Content::Text {
                                text: format!("Error: {}", e),
                            }],
                            is_error: Some(true),
                        };
                        Ok(Some(JsonRpcResponse::success(
                            request.id,
                            serde_json::to_value(error_result)?,
                        )))
                    }
                }
            }
            _ => Ok(Some(JsonRpcResponse::error(
                request.id,
                -32601,
                format!("Method not found: {}", request.method),
            ))),
        }
    }
}
