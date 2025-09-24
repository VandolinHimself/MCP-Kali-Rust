use crate::mcp::types::*;
use crate::tools::ToolRegistry;
use crate::error::{McpError as LibMcpError, Result};
use serde_json::json;
use std::collections::HashMap;

pub struct McpProtocol {
    tool_registry: ToolRegistry,
}

impl McpProtocol {
    pub fn new() -> Self {
        Self {
            tool_registry: ToolRegistry::new(),
        }
    }

    pub async fn handle_request(&self, request: McpRequest) -> McpResponse {
        let id = request.id.clone();
        
        match request.method.as_str() {
            "initialize" => self.handle_initialize(id, request.params).await,
            "tools/list" => self.handle_tools_list(id).await,
            "tools/call" => self.handle_tools_call(id, request.params).await,
            _ => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32601,
                    message: "Method not found".to_string(),
                    data: None,
                }),
            },
        }
    }

    async fn handle_initialize(&self, id: Option<serde_json::Value>, _params: Option<serde_json::Value>) -> McpResponse {
        McpResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": "kali-mcp-server",
                    "version": "0.1.0"
                }
            })),
            error: None,
        }
    }

    async fn handle_tools_list(&self, id: Option<serde_json::Value>) -> McpResponse {
        let tools = self.tool_registry.list_tools();
        
        McpResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "tools": tools
            })),
            error: None,
        }
    }

    async fn handle_tools_call(&self, id: Option<serde_json::Value>, params: Option<serde_json::Value>) -> McpResponse {
        let params = match params {
            Some(p) => p,
            None => return McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32602,
                    message: "Invalid params".to_string(),
                    data: None,
                }),
            },
        };

        let tool_call: ToolCall = match serde_json::from_value(params) {
            Ok(tc) => tc,
            Err(e) => return McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32602,
                    message: format!("Invalid tool call: {}", e),
                    data: None,
                }),
            },
        };

        match self.tool_registry.execute_tool(&tool_call.name, tool_call.arguments).await {
            Ok(result) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::to_value(result).unwrap_or_default()),
                error: None,
            },
            Err(e) => McpResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(McpError {
                    code: -32603,
                    message: format!("Tool execution failed: {}", e),
                    data: None,
                }),
            },
        }
    }
}
