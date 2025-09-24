use crate::mcp::types::{Tool, ToolResult, TextContent};
use crate::error::Result;
use crate::tools::registry::{execute_command, validate_required_args, get_string_arg, get_bool_arg, get_int_arg};
use serde_json::{json, Value};
use std::collections::HashMap;

// Netcat tool
pub fn netcat_tool() -> Tool {
    Tool {
        name: "netcat".to_string(),
        description: "Network utility for reading/writing network connections".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "host": {
                    "type": "string",
                    "description": "Target hostname or IP address"
                },
                "port": {
                    "type": "integer",
                    "description": "Target port number"
                },
                "listen": {
                    "type": "boolean",
                    "description": "Listen mode",
                    "default": false
                },
                "udp": {
                    "type": "boolean",
                    "description": "Use UDP instead of TCP",
                    "default": false
                },
                "verbose": {
                    "type": "boolean",
                    "description": "Verbose output",
                    "default": false
                },
                "zero_io": {
                    "type": "boolean",
                    "description": "Zero-I/O mode (port scanning)",
                    "default": false
                },
                "timeout": {
                    "type": "integer",
                    "description": "Connection timeout in seconds",
                    "default": 10
                }
            },
            "required": []
        }),
    }
}

pub async fn execute_netcat(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    let mut args = vec![];
    
    if get_bool_arg(&arguments, "verbose").unwrap_or(false) {
        args.push("-v".to_string());
    }
    
    if get_bool_arg(&arguments, "udp").unwrap_or(false) {
        args.push("-u".to_string());
    }
    
    if get_bool_arg(&arguments, "zero_io").unwrap_or(false) {
        args.push("-z".to_string());
    }
    
    let timeout = get_int_arg(&arguments, "timeout").unwrap_or(10);
    args.push("-w".to_string());
    args.push(timeout.to_string());
    
    if get_bool_arg(&arguments, "listen").unwrap_or(false) {
        args.push("-l".to_string());
        if let Some(port) = get_int_arg(&arguments, "port") {
            args.push("-p".to_string());
            args.push(port.to_string());
        }
    } else {
        if let Some(host) = get_string_arg(&arguments, "host") {
            args.push(host);
            if let Some(port) = get_int_arg(&arguments, "port") {
                args.push(port.to_string());
            }
        }
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("nc", &args_str, Some(timeout as u64 + 5)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Curl tool
pub fn curl_tool() -> Tool {
    Tool {
        name: "curl".to_string(),
        description: "Command line tool for transferring data with URLs".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target URL"
                },
                "method": {
                    "type": "string",
                    "description": "HTTP method (GET, POST, PUT, etc.)",
                    "default": "GET"
                },
                "headers": {
                    "type": "string",
                    "description": "HTTP headers (format: 'Header1: Value1; Header2: Value2')"
                },
                "data": {
                    "type": "string",
                    "description": "Data to send with request"
                },
                "user_agent": {
                    "type": "string",
                    "description": "User-Agent string"
                },
                "follow_redirects": {
                    "type": "boolean",
                    "description": "Follow HTTP redirects",
                    "default": false
                },
                "insecure": {
                    "type": "boolean",
                    "description": "Allow insecure SSL connections",
                    "default": false
                },
                "verbose": {
                    "type": "boolean",
                    "description": "Verbose output",
                    "default": false
                },
                "include_headers": {
                    "type": "boolean",
                    "description": "Include response headers in output",
                    "default": false
                }
            },
            "required": ["url"]
        }),
    }
}

pub async fn execute_curl(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["url"])?;
    
    let url = get_string_arg(&arguments, "url").unwrap();
    let method = get_string_arg(&arguments, "method").unwrap_or("GET".to_string());
    
    let mut args = vec![];
    
    // Method
    if method.to_uppercase() != "GET" {
        args.push("-X".to_string());
        args.push(method.to_uppercase());
    }
    
    // Headers
    if let Some(headers) = get_string_arg(&arguments, "headers") {
        for header in headers.split(';') {
            args.push("-H".to_string());
            args.push(header.trim().to_string());
        }
    }
    
    // Data
    if let Some(data) = get_string_arg(&arguments, "data") {
        args.push("-d".to_string());
        args.push(data);
    }
    
    // User Agent
    if let Some(user_agent) = get_string_arg(&arguments, "user_agent") {
        args.push("-A".to_string());
        args.push(user_agent);
    }
    
    // Options
    if get_bool_arg(&arguments, "follow_redirects").unwrap_or(false) {
        args.push("-L".to_string());
    }
    
    if get_bool_arg(&arguments, "insecure").unwrap_or(false) {
        args.push("-k".to_string());
    }
    
    if get_bool_arg(&arguments, "verbose").unwrap_or(false) {
        args.push("-v".to_string());
    }
    
    if get_bool_arg(&arguments, "include_headers").unwrap_or(false) {
        args.push("-i".to_string());
    }
    
    args.push(url);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("curl", &args_str, Some(60)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Wget tool
pub fn wget_tool() -> Tool {
    Tool {
        name: "wget".to_string(),
        description: "Network downloader".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target URL to download"
                },
                "output_file": {
                    "type": "string",
                    "description": "Output filename"
                },
                "recursive": {
                    "type": "boolean",
                    "description": "Recursive download",
                    "default": false
                },
                "level": {
                    "type": "integer",
                    "description": "Maximum recursion depth"
                },
                "user_agent": {
                    "type": "string",
                    "description": "User-Agent string"
                },
                "no_check_certificate": {
                    "type": "boolean",
                    "description": "Don't check SSL certificates",
                    "default": false
                },
                "spider": {
                    "type": "boolean",
                    "description": "Spider mode (don't download)",
                    "default": false
                }
            },
            "required": ["url"]
        }),
    }
}

pub async fn execute_wget(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["url"])?;
    
    let url = get_string_arg(&arguments, "url").unwrap();
    let mut args = vec![];
    
    if let Some(output_file) = get_string_arg(&arguments, "output_file") {
        args.push("-O".to_string());
        args.push(output_file);
    }
    
    if get_bool_arg(&arguments, "recursive").unwrap_or(false) {
        args.push("-r".to_string());
        
        if let Some(level) = get_int_arg(&arguments, "level") {
            args.push("-l".to_string());
            args.push(level.to_string());
        }
    }
    
    if let Some(user_agent) = get_string_arg(&arguments, "user_agent") {
        args.push("-U".to_string());
        args.push(user_agent);
    }
    
    if get_bool_arg(&arguments, "no_check_certificate").unwrap_or(false) {
        args.push("--no-check-certificate".to_string());
    }
    
    if get_bool_arg(&arguments, "spider").unwrap_or(false) {
        args.push("--spider".to_string());
    }
    
    args.push(url);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("wget", &args_str, Some(120)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// SSLScan tool
pub fn sslscan_tool() -> Tool {
    Tool {
        name: "sslscan".to_string(),
        description: "SSL/TLS security scanner".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target host:port"
                },
                "xml": {
                    "type": "boolean",
                    "description": "Output in XML format",
                    "default": false
                },
                "show_certificate": {
                    "type": "boolean",
                    "description": "Show certificate information",
                    "default": true
                },
                "show_client_ciphers": {
                    "type": "boolean",
                    "description": "Show supported client ciphers",
                    "default": false
                },
                "no_colour": {
                    "type": "boolean",
                    "description": "Disable coloured output",
                    "default": false
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_sslscan(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let mut args = vec![];
    
    if get_bool_arg(&arguments, "xml").unwrap_or(false) {
        args.push("--xml".to_string());
    }
    
    if get_bool_arg(&arguments, "show_certificate").unwrap_or(true) {
        args.push("--show-certificate".to_string());
    }
    
    if get_bool_arg(&arguments, "show_client_ciphers").unwrap_or(false) {
        args.push("--show-client-ciphers".to_string());
    }
    
    if get_bool_arg(&arguments, "no_colour").unwrap_or(false) {
        args.push("--no-colour".to_string());
    }
    
    args.push(target);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("sslscan", &args_str, Some(60)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// SSLyze tool
pub fn sslyze_tool() -> Tool {
    Tool {
        name: "sslyze".to_string(),
        description: "Fast and powerful SSL/TLS server scanning library".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target host:port"
                },
                "scan_commands": {
                    "type": "string",
                    "description": "Scan commands (e.g., 'ssl_2_0_cipher_suites,ssl_3_0_cipher_suites,tls_1_0_cipher_suites')"
                },
                "json_out": {
                    "type": "string",
                    "description": "JSON output file path"
                },
                "xml_out": {
                    "type": "string",
                    "description": "XML output file path"
                },
                "quiet": {
                    "type": "boolean",
                    "description": "Quiet output",
                    "default": false
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_sslyze(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let mut args = vec![];
    
    if let Some(scan_commands) = get_string_arg(&arguments, "scan_commands") {
        for command in scan_commands.split(',') {
            args.push(format!("--{}", command.trim()));
        }
    } else {
        // Default scan commands
        args.push("--ssl_2_0_cipher_suites".to_string());
        args.push("--ssl_3_0_cipher_suites".to_string());
        args.push("--tls_1_0_cipher_suites".to_string());
        args.push("--tls_1_1_cipher_suites".to_string());
        args.push("--tls_1_2_cipher_suites".to_string());
        args.push("--tls_1_3_cipher_suites".to_string());
    }
    
    if let Some(json_out) = get_string_arg(&arguments, "json_out") {
        args.push("--json_out".to_string());
        args.push(json_out);
    }
    
    if let Some(xml_out) = get_string_arg(&arguments, "xml_out") {
        args.push("--xml_out".to_string());
        args.push(xml_out);
    }
    
    if get_bool_arg(&arguments, "quiet").unwrap_or(false) {
        args.push("--quiet".to_string());
    }
    
    args.push(target);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("sslyze", &args_str, Some(120)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}
