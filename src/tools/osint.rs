use crate::mcp::types::{Tool, ToolResult, TextContent};
use crate::error::Result;
use crate::tools::registry::{execute_command, validate_required_args, get_string_arg, get_bool_arg, get_int_arg};
use serde_json::{json, Value};
use std::collections::HashMap;

// theHarvester tool
pub fn theharvester_tool() -> Tool {
    Tool {
        name: "theharvester".to_string(),
        description: "OSINT tool for gathering email addresses, subdomains, and more".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Target domain to search"
                },
                "data_source": {
                    "type": "string",
                    "description": "Data source (google, bing, yahoo, linkedin, etc.)",
                    "default": "google"
                },
                "limit": {
                    "type": "integer",
                    "description": "Limit the number of results",
                    "default": 500
                },
                "filename": {
                    "type": "string",
                    "description": "Save results to file"
                },
                "start": {
                    "type": "integer",
                    "description": "Start with result number X",
                    "default": 0
                }
            },
            "required": ["domain"]
        }),
    }
}

pub async fn execute_theharvester(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["domain"])?;
    
    let domain = get_string_arg(&arguments, "domain").unwrap();
    let data_source = get_string_arg(&arguments, "data_source").unwrap_or("google".to_string());
    let limit = get_int_arg(&arguments, "limit").unwrap_or(500);
    let start = get_int_arg(&arguments, "start").unwrap_or(0);
    
    let mut args = vec![
        "-d".to_string(),
        domain,
        "-b".to_string(),
        data_source,
        "-l".to_string(),
        limit.to_string(),
        "-s".to_string(),
        start.to_string(),
    ];
    
    if let Some(filename) = get_string_arg(&arguments, "filename") {
        args.push("-f".to_string());
        args.push(filename);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("theharvester", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Sublist3r tool
pub fn sublist3r_tool() -> Tool {
    Tool {
        name: "sublist3r".to_string(),
        description: "Subdomain enumeration tool".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Target domain to enumerate subdomains"
                },
                "bruteforce": {
                    "type": "boolean",
                    "description": "Enable brute force module",
                    "default": false
                },
                "ports": {
                    "type": "string",
                    "description": "Scan specified comma-separated ports"
                },
                "threads": {
                    "type": "integer",
                    "description": "Number of threads for brute force",
                    "default": 10
                },
                "engines": {
                    "type": "string",
                    "description": "Specify search engines (comma-separated)"
                },
                "output": {
                    "type": "string",
                    "description": "Save results to file"
                }
            },
            "required": ["domain"]
        }),
    }
}

pub async fn execute_sublist3r(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["domain"])?;
    
    let domain = get_string_arg(&arguments, "domain").unwrap();
    let mut args = vec!["-d".to_string(), domain];
    
    if get_bool_arg(&arguments, "bruteforce").unwrap_or(false) {
        args.push("-b".to_string());
        
        let threads = get_int_arg(&arguments, "threads").unwrap_or(10);
        args.push("-t".to_string());
        args.push(threads.to_string());
    }
    
    if let Some(ports) = get_string_arg(&arguments, "ports") {
        args.push("-p".to_string());
        args.push(ports);
    }
    
    if let Some(engines) = get_string_arg(&arguments, "engines") {
        args.push("-e".to_string());
        args.push(engines);
    }
    
    if let Some(output) = get_string_arg(&arguments, "output") {
        args.push("-o".to_string());
        args.push(output);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("sublist3r", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Amass tool
pub fn amass_tool() -> Tool {
    Tool {
        name: "amass".to_string(),
        description: "Attack surface mapping and asset discovery".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "Amass command (enum, intel, viz, track, db)",
                    "default": "enum"
                },
                "domain": {
                    "type": "string",
                    "description": "Target domain"
                },
                "passive": {
                    "type": "boolean",
                    "description": "Passive enumeration only",
                    "default": false
                },
                "active": {
                    "type": "boolean",
                    "description": "Active enumeration",
                    "default": false
                },
                "brute": {
                    "type": "boolean",
                    "description": "Enable brute force",
                    "default": false
                },
                "output": {
                    "type": "string",
                    "description": "Output file"
                },
                "config": {
                    "type": "string",
                    "description": "Path to config file"
                }
            },
            "required": ["domain"]
        }),
    }
}

pub async fn execute_amass(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["domain"])?;
    
    let command = get_string_arg(&arguments, "command").unwrap_or("enum".to_string());
    let domain = get_string_arg(&arguments, "domain").unwrap();
    
    let mut args = vec![command];
    
    if get_bool_arg(&arguments, "passive").unwrap_or(false) {
        args.push("-passive".to_string());
    }
    
    if get_bool_arg(&arguments, "active").unwrap_or(false) {
        args.push("-active".to_string());
    }
    
    if get_bool_arg(&arguments, "brute").unwrap_or(false) {
        args.push("-brute".to_string());
    }
    
    args.push("-d".to_string());
    args.push(domain);
    
    if let Some(output) = get_string_arg(&arguments, "output") {
        args.push("-o".to_string());
        args.push(output);
    }
    
    if let Some(config) = get_string_arg(&arguments, "config") {
        args.push("-config".to_string());
        args.push(config);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("amass", &args_str, Some(600)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Maltego tool (command-line interface)
pub fn maltego_tool() -> Tool {
    Tool {
        name: "maltego".to_string(),
        description: "Maltego command-line interface for OSINT and link analysis".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "transform": {
                    "type": "string",
                    "description": "Transform to execute"
                },
                "input_entity": {
                    "type": "string",
                    "description": "Input entity value"
                },
                "entity_type": {
                    "type": "string",
                    "description": "Input entity type"
                },
                "output_file": {
                    "type": "string",
                    "description": "Output file for results"
                }
            },
            "required": ["transform", "input_entity"]
        }),
    }
}

pub async fn execute_maltego(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["transform", "input_entity"])?;
    
    let transform = get_string_arg(&arguments, "transform").unwrap();
    let input_entity = get_string_arg(&arguments, "input_entity").unwrap();
    
    let mut args = vec![
        "-transform".to_string(),
        transform,
        "-input".to_string(),
        input_entity,
    ];
    
    if let Some(entity_type) = get_string_arg(&arguments, "entity_type") {
        args.push("-type".to_string());
        args.push(entity_type);
    }
    
    if let Some(output_file) = get_string_arg(&arguments, "output_file") {
        args.push("-output".to_string());
        args.push(output_file);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("maltego", &args_str, Some(120)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Shodan tool
pub fn shodan_tool() -> Tool {
    Tool {
        name: "shodan".to_string(),
        description: "Shodan command-line interface".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "Shodan command (search, host, count, etc.)",
                    "default": "search"
                },
                "query": {
                    "type": "string",
                    "description": "Search query or IP address"
                },
                "limit": {
                    "type": "integer",
                    "description": "Limit number of results",
                    "default": 100
                },
                "fields": {
                    "type": "string",
                    "description": "Comma-separated list of fields to display"
                },
                "format": {
                    "type": "string",
                    "description": "Output format (pretty, json, csv)",
                    "default": "pretty"
                }
            },
            "required": ["query"]
        }),
    }
}

pub async fn execute_shodan(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["query"])?;
    
    let command = get_string_arg(&arguments, "command").unwrap_or("search".to_string());
    let query = get_string_arg(&arguments, "query").unwrap();
    
    let mut args = vec![command];
    
    if let Some(limit) = get_int_arg(&arguments, "limit") {
        args.push("--limit".to_string());
        args.push(limit.to_string());
    }
    
    if let Some(fields) = get_string_arg(&arguments, "fields") {
        args.push("--fields".to_string());
        args.push(fields);
    }
    
    if let Some(format) = get_string_arg(&arguments, "format") {
        args.push("--format".to_string());
        args.push(format);
    }
    
    args.push(query);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("shodan", &args_str, Some(120)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Recon-ng tool
pub fn recon_ng_tool() -> Tool {
    Tool {
        name: "recon-ng".to_string(),
        description: "Full-featured reconnaissance framework".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "workspace": {
                    "type": "string",
                    "description": "Workspace name"
                },
                "module": {
                    "type": "string",
                    "description": "Module to execute"
                },
                "commands": {
                    "type": "string",
                    "description": "Semicolon-separated commands to execute"
                },
                "script": {
                    "type": "string",
                    "description": "Path to script file to execute"
                }
            },
            "required": []
        }),
    }
}

pub async fn execute_recon_ng(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    let mut args = vec![];
    
    if let Some(workspace) = get_string_arg(&arguments, "workspace") {
        args.push("-w".to_string());
        args.push(workspace);
    }
    
    if let Some(module) = get_string_arg(&arguments, "module") {
        args.push("-m".to_string());
        args.push(module);
    }
    
    if let Some(commands) = get_string_arg(&arguments, "commands") {
        args.push("-C".to_string());
        args.push(commands);
    }
    
    if let Some(script) = get_string_arg(&arguments, "script") {
        args.push("-r".to_string());
        args.push(script);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("recon-ng", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Metagoofil tool
pub fn metagoofil_tool() -> Tool {
    Tool {
        name: "metagoofil".to_string(),
        description: "Metadata extraction tool".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Target domain"
                },
                "filetype": {
                    "type": "string",
                    "description": "File type to search (pdf, doc, xls, ppt, etc.)",
                    "default": "pdf"
                },
                "limit": {
                    "type": "integer",
                    "description": "Limit number of files to download",
                    "default": 100
                },
                "download_dir": {
                    "type": "string",
                    "description": "Directory to download files"
                },
                "delay": {
                    "type": "integer",
                    "description": "Delay between requests in seconds",
                    "default": 30
                },
                "timeout": {
                    "type": "integer",
                    "description": "Timeout for requests",
                    "default": 15
                }
            },
            "required": ["domain"]
        }),
    }
}

pub async fn execute_metagoofil(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["domain"])?;
    
    let domain = get_string_arg(&arguments, "domain").unwrap();
    let filetype = get_string_arg(&arguments, "filetype").unwrap_or("pdf".to_string());
    let limit = get_int_arg(&arguments, "limit").unwrap_or(100);
    let delay = get_int_arg(&arguments, "delay").unwrap_or(30);
    let timeout = get_int_arg(&arguments, "timeout").unwrap_or(15);
    
    let mut args = vec![
        "-d".to_string(),
        domain,
        "-t".to_string(),
        filetype,
        "-l".to_string(),
        limit.to_string(),
        "-w".to_string(),
        delay.to_string(),
        "-o".to_string(),
        timeout.to_string(),
    ];
    
    if let Some(download_dir) = get_string_arg(&arguments, "download_dir") {
        args.push("-n".to_string());
        args.push(download_dir);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("metagoofil", &args_str, Some(600)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}
