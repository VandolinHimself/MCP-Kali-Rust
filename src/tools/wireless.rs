use crate::mcp::types::{Tool, ToolResult, TextContent};
use crate::error::Result;
use crate::tools::registry::{execute_command, validate_required_args, get_string_arg, get_bool_arg, get_int_arg};
use serde_json::{json, Value};
use std::collections::HashMap;

// Airmon-ng tool
pub fn airmon_ng_tool() -> Tool {
    Tool {
        name: "airmon-ng".to_string(),
        description: "Wireless interface monitor mode management".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "description": "Action to perform (start, stop, check)",
                    "default": "check"
                },
                "interface": {
                    "type": "string",
                    "description": "Wireless interface name (e.g., wlan0)"
                },
                "channel": {
                    "type": "integer",
                    "description": "Channel number for monitor mode"
                }
            },
            "required": []
        }),
    }
}

pub async fn execute_airmon_ng(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    let action = get_string_arg(&arguments, "action").unwrap_or("check".to_string());
    let mut args = vec![];
    
    match action.as_str() {
        "check" => {
            args.push("check".to_string());
            if let Some(interface) = get_string_arg(&arguments, "interface") {
                args.push(interface);
            }
        },
        "start" => {
            if let Some(interface) = get_string_arg(&arguments, "interface") {
                args.push("start".to_string());
                args.push(interface);
                
                if let Some(channel) = get_int_arg(&arguments, "channel") {
                    args.push(channel.to_string());
                }
            } else {
                return Err(crate::error::McpError::InvalidArguments("Interface required for start action".to_string()));
            }
        },
        "stop" => {
            if let Some(interface) = get_string_arg(&arguments, "interface") {
                args.push("stop".to_string());
                args.push(interface);
            } else {
                return Err(crate::error::McpError::InvalidArguments("Interface required for stop action".to_string()));
            }
        },
        _ => {
            return Err(crate::error::McpError::InvalidArguments("Invalid action. Use: check, start, or stop".to_string()));
        }
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("airmon-ng", &args_str, Some(30)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Airodump-ng tool
pub fn airodump_ng_tool() -> Tool {
    Tool {
        name: "airodump-ng".to_string(),
        description: "802.11 packet capture and analysis".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "interface": {
                    "type": "string",
                    "description": "Monitor mode interface (e.g., wlan0mon)"
                },
                "channel": {
                    "type": "integer",
                    "description": "Channel to monitor"
                },
                "bssid": {
                    "type": "string",
                    "description": "BSSID to filter on"
                },
                "output_prefix": {
                    "type": "string",
                    "description": "Output file prefix"
                },
                "write_interval": {
                    "type": "integer",
                    "description": "Write interval in seconds",
                    "default": 1
                },
                "duration": {
                    "type": "integer",
                    "description": "Capture duration in seconds"
                }
            },
            "required": ["interface"]
        }),
    }
}

pub async fn execute_airodump_ng(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["interface"])?;
    
    let interface = get_string_arg(&arguments, "interface").unwrap();
    let mut args = vec![];
    
    if let Some(channel) = get_int_arg(&arguments, "channel") {
        args.push("-c".to_string());
        args.push(channel.to_string());
    }
    
    if let Some(bssid) = get_string_arg(&arguments, "bssid") {
        args.push("--bssid".to_string());
        args.push(bssid);
    }
    
    if let Some(output_prefix) = get_string_arg(&arguments, "output_prefix") {
        args.push("-w".to_string());
        args.push(output_prefix);
    }
    
    let write_interval = get_int_arg(&arguments, "write_interval").unwrap_or(1);
    args.push("--write-interval".to_string());
    args.push(write_interval.to_string());
    
    args.push(interface);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    
    // If duration is specified, use timeout
    let timeout = get_int_arg(&arguments, "duration").map(|d| d as u64 + 10).unwrap_or(60);
    let output = execute_command("airodump-ng", &args_str, Some(timeout)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Wash tool
pub fn wash_tool() -> Tool {
    Tool {
        name: "wash".to_string(),
        description: "WPS-enabled access point scanner".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "interface": {
                    "type": "string",
                    "description": "Monitor mode interface (e.g., wlan0mon)"
                },
                "channel": {
                    "type": "integer",
                    "description": "Channel to scan"
                },
                "scan_time": {
                    "type": "integer",
                    "description": "Scan time in seconds",
                    "default": 60
                },
                "ignore_fcs": {
                    "type": "boolean",
                    "description": "Ignore frame checksum errors",
                    "default": false
                }
            },
            "required": ["interface"]
        }),
    }
}

pub async fn execute_wash(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["interface"])?;
    
    let interface = get_string_arg(&arguments, "interface").unwrap();
    let mut args = vec!["-i".to_string(), interface];
    
    if let Some(channel) = get_int_arg(&arguments, "channel") {
        args.push("-c".to_string());
        args.push(channel.to_string());
    }
    
    if get_bool_arg(&arguments, "ignore_fcs").unwrap_or(false) {
        args.push("-C".to_string());
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let timeout = get_int_arg(&arguments, "scan_time").unwrap_or(60) as u64 + 10;
    let output = execute_command("wash", &args_str, Some(timeout)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Kismet tool
pub fn kismet_tool() -> Tool {
    Tool {
        name: "kismet".to_string(),
        description: "Wireless network detector and analyzer".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "config_file": {
                    "type": "string",
                    "description": "Path to Kismet configuration file"
                },
                "source": {
                    "type": "string",
                    "description": "Data source specification (e.g., 'wlan0:name=wlan0')"
                },
                "log_prefix": {
                    "type": "string",
                    "description": "Log file prefix"
                },
                "duration": {
                    "type": "integer",
                    "description": "Capture duration in seconds",
                    "default": 60
                }
            },
            "required": []
        }),
    }
}

pub async fn execute_kismet(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    let mut args = vec![];
    
    if let Some(config_file) = get_string_arg(&arguments, "config_file") {
        args.push("-f".to_string());
        args.push(config_file);
    }
    
    if let Some(source) = get_string_arg(&arguments, "source") {
        args.push("-c".to_string());
        args.push(source);
    }
    
    if let Some(log_prefix) = get_string_arg(&arguments, "log_prefix") {
        args.push("-T".to_string());
        args.push(log_prefix);
    }
    
    // Run in non-interactive mode
    args.push("--no-ncurses".to_string());
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let timeout = get_int_arg(&arguments, "duration").unwrap_or(60) as u64 + 10;
    let output = execute_command("kismet", &args_str, Some(timeout)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Bettercap tool
pub fn bettercap_tool() -> Tool {
    Tool {
        name: "bettercap".to_string(),
        description: "Network reconnaissance and MITM framework".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "interface": {
                    "type": "string",
                    "description": "Network interface to use"
                },
                "target": {
                    "type": "string",
                    "description": "Target IP or IP range"
                },
                "caplet": {
                    "type": "string",
                    "description": "Caplet script to execute"
                },
                "commands": {
                    "type": "string",
                    "description": "Semicolon-separated commands to execute"
                },
                "silent": {
                    "type": "boolean",
                    "description": "Suppress banner and most messages",
                    "default": false
                }
            },
            "required": []
        }),
    }
}

pub async fn execute_bettercap(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    let mut args = vec![];
    
    if let Some(interface) = get_string_arg(&arguments, "interface") {
        args.push("-iface".to_string());
        args.push(interface);
    }
    
    if let Some(target) = get_string_arg(&arguments, "target") {
        args.push("-target".to_string());
        args.push(target);
    }
    
    if let Some(caplet) = get_string_arg(&arguments, "caplet") {
        args.push("-caplet".to_string());
        args.push(caplet);
    }
    
    if get_bool_arg(&arguments, "silent").unwrap_or(false) {
        args.push("-silent".to_string());
    }
    
    if let Some(commands) = get_string_arg(&arguments, "commands") {
        args.push("-eval".to_string());
        args.push(commands);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("bettercap", &args_str, Some(120)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}
