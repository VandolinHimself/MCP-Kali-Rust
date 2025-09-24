use crate::mcp::types::{Tool, ToolResult, TextContent};
use crate::error::Result;
use crate::tools::registry::{execute_command, validate_required_args, get_string_arg, get_bool_arg, get_int_arg};
use serde_json::{json, Value};
use std::collections::HashMap;

// WhatWeb tool
pub fn whatweb_tool() -> Tool {
    Tool {
        name: "whatweb".to_string(),
        description: "Web application fingerprinting tool".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target URL to analyze"
                },
                "aggression": {
                    "type": "integer",
                    "description": "Aggression level (1-4)",
                    "default": 1
                },
                "verbose": {
                    "type": "boolean",
                    "description": "Verbose output",
                    "default": false
                }
            },
            "required": ["url"]
        }),
    }
}

pub async fn execute_whatweb(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["url"])?;
    
    let url = get_string_arg(&arguments, "url").unwrap();
    let aggression = get_int_arg(&arguments, "aggression").unwrap_or(1);
    
    let mut args = vec![
        format!("-a{}", aggression),
    ];
    
    if get_bool_arg(&arguments, "verbose").unwrap_or(false) {
        args.push("-v".to_string());
    }
    
    args.push(url);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("whatweb", &args_str, Some(60)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// WAFw00f tool
pub fn wafw00f_tool() -> Tool {
    Tool {
        name: "wafw00f".to_string(),
        description: "Web Application Firewall detection tool".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target URL to test"
                },
                "verbose": {
                    "type": "boolean",
                    "description": "Verbose output",
                    "default": false
                }
            },
            "required": ["url"]
        }),
    }
}

pub async fn execute_wafw00f(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["url"])?;
    
    let url = get_string_arg(&arguments, "url").unwrap();
    let mut args = vec![];
    
    if get_bool_arg(&arguments, "verbose").unwrap_or(false) {
        args.push("-v".to_string());
    }
    
    args.push(url);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("wafw00f", &args_str, Some(60)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Dirb tool
pub fn dirb_tool() -> Tool {
    Tool {
        name: "dirb".to_string(),
        description: "Web content directory scanner".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target URL to scan"
                },
                "wordlist": {
                    "type": "string",
                    "description": "Path to wordlist file"
                },
                "extensions": {
                    "type": "string",
                    "description": "File extensions to append (e.g., 'php,html,txt')"
                },
                "silent": {
                    "type": "boolean",
                    "description": "Silent mode",
                    "default": false
                }
            },
            "required": ["url"]
        }),
    }
}

pub async fn execute_dirb(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["url"])?;
    
    let url = get_string_arg(&arguments, "url").unwrap();
    let mut args = vec![url];
    
    if let Some(wordlist) = get_string_arg(&arguments, "wordlist") {
        args.push(wordlist);
    }
    
    if let Some(extensions) = get_string_arg(&arguments, "extensions") {
        args.push("-X".to_string());
        args.push(format!(".{}", extensions.replace(',', ",.")));
    }
    
    if get_bool_arg(&arguments, "silent").unwrap_or(false) {
        args.push("-S".to_string());
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("dirb", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Gobuster tool
pub fn gobuster_tool() -> Tool {
    Tool {
        name: "gobuster".to_string(),
        description: "Directory/file and DNS busting tool".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target URL to scan"
                },
                "wordlist": {
                    "type": "string",
                    "description": "Path to wordlist file"
                },
                "extensions": {
                    "type": "string",
                    "description": "File extensions (e.g., 'php,html,txt')"
                },
                "threads": {
                    "type": "integer",
                    "description": "Number of threads",
                    "default": 10
                },
                "mode": {
                    "type": "string",
                    "description": "Gobuster mode (dir, dns, vhost)",
                    "default": "dir"
                }
            },
            "required": ["url", "wordlist"]
        }),
    }
}

pub async fn execute_gobuster(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["url", "wordlist"])?;
    
    let url = get_string_arg(&arguments, "url").unwrap();
    let wordlist = get_string_arg(&arguments, "wordlist").unwrap();
    let mode = get_string_arg(&arguments, "mode").unwrap_or("dir".to_string());
    let threads = get_int_arg(&arguments, "threads").unwrap_or(10);
    
    let mut args = vec![
        mode,
        "-u".to_string(),
        url,
        "-w".to_string(),
        wordlist,
        "-t".to_string(),
        threads.to_string(),
    ];
    
    if let Some(extensions) = get_string_arg(&arguments, "extensions") {
        args.push("-x".to_string());
        args.push(extensions);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("gobuster", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Feroxbuster tool
pub fn feroxbuster_tool() -> Tool {
    Tool {
        name: "feroxbuster".to_string(),
        description: "Fast, simple, recursive content discovery tool".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target URL to scan"
                },
                "wordlist": {
                    "type": "string",
                    "description": "Path to wordlist file"
                },
                "extensions": {
                    "type": "string",
                    "description": "File extensions (e.g., 'php,html,txt')"
                },
                "threads": {
                    "type": "integer",
                    "description": "Number of threads",
                    "default": 50
                },
                "depth": {
                    "type": "integer",
                    "description": "Maximum recursion depth",
                    "default": 4
                }
            },
            "required": ["url", "wordlist"]
        }),
    }
}

pub async fn execute_feroxbuster(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["url", "wordlist"])?;
    
    let url = get_string_arg(&arguments, "url").unwrap();
    let wordlist = get_string_arg(&arguments, "wordlist").unwrap();
    let threads = get_int_arg(&arguments, "threads").unwrap_or(50);
    let depth = get_int_arg(&arguments, "depth").unwrap_or(4);
    
    let mut args = vec![
        "-u".to_string(),
        url,
        "-w".to_string(),
        wordlist,
        "-t".to_string(),
        threads.to_string(),
        "-d".to_string(),
        depth.to_string(),
    ];
    
    if let Some(extensions) = get_string_arg(&arguments, "extensions") {
        args.push("-x".to_string());
        args.push(extensions);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("feroxbuster", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Nikto tool
pub fn nikto_tool() -> Tool {
    Tool {
        name: "nikto".to_string(),
        description: "Web server vulnerability scanner".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "host": {
                    "type": "string",
                    "description": "Target host or URL"
                },
                "port": {
                    "type": "integer",
                    "description": "Target port",
                    "default": 80
                },
                "ssl": {
                    "type": "boolean",
                    "description": "Use SSL/HTTPS",
                    "default": false
                },
                "output": {
                    "type": "string",
                    "description": "Output format (txt, xml, csv, htm)"
                }
            },
            "required": ["host"]
        }),
    }
}

pub async fn execute_nikto(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["host"])?;
    
    let host = get_string_arg(&arguments, "host").unwrap();
    let port = get_int_arg(&arguments, "port").unwrap_or(80);
    
    let mut args = vec![
        "-h".to_string(),
        host,
        "-p".to_string(),
        port.to_string(),
    ];
    
    if get_bool_arg(&arguments, "ssl").unwrap_or(false) {
        args.push("-ssl".to_string());
    }
    
    if let Some(output) = get_string_arg(&arguments, "output") {
        args.push("-Format".to_string());
        args.push(output);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("nikto", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Wfuzz tool
pub fn wfuzz_tool() -> Tool {
    Tool {
        name: "wfuzz".to_string(),
        description: "Web application fuzzer".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target URL with FUZZ keyword"
                },
                "wordlist": {
                    "type": "string",
                    "description": "Path to wordlist file"
                },
                "hide_code": {
                    "type": "string",
                    "description": "Hide responses with specified HTTP codes (e.g., '404,403')"
                },
                "hide_chars": {
                    "type": "string",
                    "description": "Hide responses with specified character count"
                },
                "threads": {
                    "type": "integer",
                    "description": "Number of threads",
                    "default": 20
                }
            },
            "required": ["url", "wordlist"]
        }),
    }
}

pub async fn execute_wfuzz(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["url", "wordlist"])?;
    
    let url = get_string_arg(&arguments, "url").unwrap();
    let wordlist = get_string_arg(&arguments, "wordlist").unwrap();
    let threads = get_int_arg(&arguments, "threads").unwrap_or(20);
    
    let mut args = vec![
        "-c".to_string(), // Colorize output
        "-t".to_string(),
        threads.to_string(),
        "-w".to_string(),
        wordlist,
    ];
    
    if let Some(hide_code) = get_string_arg(&arguments, "hide_code") {
        args.push("--hc".to_string());
        args.push(hide_code);
    }
    
    if let Some(hide_chars) = get_string_arg(&arguments, "hide_chars") {
        args.push("--hh".to_string());
        args.push(hide_chars);
    }
    
    args.push(url);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("wfuzz", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Arachni tool
pub fn arachni_tool() -> Tool {
    Tool {
        name: "arachni".to_string(),
        description: "Web application security scanner".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "Target URL to scan"
                },
                "checks": {
                    "type": "string",
                    "description": "Comma-separated list of checks to run"
                },
                "scope_include_pattern": {
                    "type": "string",
                    "description": "Include URLs matching this pattern"
                },
                "scope_exclude_pattern": {
                    "type": "string",
                    "description": "Exclude URLs matching this pattern"
                },
                "report_save_path": {
                    "type": "string",
                    "description": "Path to save the report"
                }
            },
            "required": ["url"]
        }),
    }
}

pub async fn execute_arachni(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["url"])?;
    
    let url = get_string_arg(&arguments, "url").unwrap();
    let mut args = vec![];
    
    if let Some(checks) = get_string_arg(&arguments, "checks") {
        args.push("--checks".to_string());
        args.push(checks);
    }
    
    if let Some(include) = get_string_arg(&arguments, "scope_include_pattern") {
        args.push("--scope-include-pattern".to_string());
        args.push(include);
    }
    
    if let Some(exclude) = get_string_arg(&arguments, "scope_exclude_pattern") {
        args.push("--scope-exclude-pattern".to_string());
        args.push(exclude);
    }
    
    if let Some(report_path) = get_string_arg(&arguments, "report_save_path") {
        args.push("--report-save-path".to_string());
        args.push(report_path);
    }
    
    args.push(url);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("arachni", &args_str, Some(600)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}
