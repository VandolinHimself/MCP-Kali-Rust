use crate::mcp::protocol::McpProtocol;
use crate::mcp::types::{McpRequest, McpResponse};
use crate::error::Result;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use log::{debug, error, info};

pub struct McpServer {
    protocol: McpProtocol,
}

impl McpServer {
    pub fn new() -> Self {
        Self {
            protocol: McpProtocol::new(),
        }
    }

    pub async fn run_stdio(&self) -> Result<()> {
        info!("Starting MCP server on stdio");
        
        let stdin = tokio::io::stdin();
        let mut stdout = tokio::io::stdout();
        let mut reader = BufReader::new(stdin);
        let mut line = String::new();

        loop {
            line.clear();
            match reader.read_line(&mut line).await {
                Ok(0) => {
                    debug!("EOF reached, shutting down");
                    break;
                }
                Ok(_) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }

                    debug!("Received request: {}", trimmed);

                    let request: McpRequest = match serde_json::from_str(trimmed) {
                        Ok(req) => req,
                        Err(e) => {
                            error!("Failed to parse request: {}", e);
                            continue;
                        }
                    };

                    let response = self.protocol.handle_request(request).await;
                    
                    match serde_json::to_string(&response) {
                        Ok(response_str) => {
                            debug!("Sending response: {}", response_str);
                            if let Err(e) = stdout.write_all(format!("{}\n", response_str).as_bytes()).await {
                                error!("Failed to write response: {}", e);
                                break;
                            }
                            if let Err(e) = stdout.flush().await {
                                error!("Failed to flush stdout: {}", e);
                                break;
                            }
                        }
                        Err(e) => {
                            error!("Failed to serialize response: {}", e);
                        }
                    }
                }
                Err(e) => {
                    error!("Failed to read from stdin: {}", e);
                    break;
                }
            }
        }

        Ok(())
    }
}
