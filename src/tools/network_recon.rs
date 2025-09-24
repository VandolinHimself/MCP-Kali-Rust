use crate::mcp::types::{Tool, ToolResult, TextContent};
use crate::error::Result;
use crate::tools::registry::{execute_command, validate_required_args, get_string_arg, get_bool_arg, get_int_arg};
use serde_json::{json, Value};
use std::collections::HashMap;

// Whois tool
pub fn whois_tool() -> Tool {
    Tool {
        name: "whois".to_string(),
        description: "Perform WHOIS lookups for domains and IP addresses".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Domain name or IP address to lookup"
                },
                "server": {
                    "type": "string",
                    "description": "Specific WHOIS server to query (optional)"
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_whois(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let mut args = vec![target.as_str()];
    
    if let Some(server) = get_string_arg(&arguments, "server") {
        args.insert(0, "-h");
        args.insert(1, server.as_str());
    }
    
    let output = execute_command("whois", &args, Some(30)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Dig tool
pub fn dig_tool() -> Tool {
    Tool {
        name: "dig".to_string(),
        description: "DNS lookup utility for querying DNS records".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Domain name to query"
                },
                "record_type": {
                    "type": "string",
                    "description": "DNS record type (A, AAAA, MX, NS, TXT, etc.)",
                    "default": "A"
                },
                "server": {
                    "type": "string",
                    "description": "DNS server to query (optional)"
                },
                "short": {
                    "type": "boolean",
                    "description": "Show short output",
                    "default": false
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_dig(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let record_type = get_string_arg(&arguments, "record_type").unwrap_or("A".to_string());
    
    let mut args = vec![];
    
    if let Some(server) = get_string_arg(&arguments, "server") {
        args.push(format!("@{}", server));
    }
    
    args.push(target);
    args.push(record_type);
    
    if get_bool_arg(&arguments, "short").unwrap_or(false) {
        args.push("+short".to_string());
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("dig", &args_str, Some(30)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// DNSEnum tool
pub fn dnsenum_tool() -> Tool {
    Tool {
        name: "dnsenum".to_string(),
        description: "Enumerate DNS information for a domain".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Target domain to enumerate"
                },
                "wordlist": {
                    "type": "string",
                    "description": "Path to wordlist file for subdomain brute force"
                },
                "threads": {
                    "type": "integer",
                    "description": "Number of threads to use",
                    "default": 5
                },
                "timeout": {
                    "type": "integer",
                    "description": "Timeout in seconds",
                    "default": 10
                }
            },
            "required": ["domain"]
        }),
    }
}

pub async fn execute_dnsenum(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["domain"])?;
    
    let domain = get_string_arg(&arguments, "domain").unwrap();
    let mut args = vec![];
    
    if let Some(threads) = get_int_arg(&arguments, "threads") {
        args.push("--threads".to_string());
        args.push(threads.to_string());
    }
    
    if let Some(timeout) = get_int_arg(&arguments, "timeout") {
        args.push("--timeout".to_string());
        args.push(timeout.to_string());
    }
    
    if let Some(wordlist) = get_string_arg(&arguments, "wordlist") {
        args.push("-f".to_string());
        args.push(wordlist);
    }
    
    args.push(domain);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("dnsenum", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// DNSRecon tool
pub fn dnsrecon_tool() -> Tool {
    Tool {
        name: "dnsrecon".to_string(),
        description: "DNS reconnaissance tool for enumeration".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "domain": {
                    "type": "string",
                    "description": "Target domain to enumerate"
                },
                "type": {
                    "type": "string",
                    "description": "Type of enumeration (std, rvl, brt, srv, axfr)",
                    "default": "std"
                },
                "wordlist": {
                    "type": "string",
                    "description": "Path to wordlist for brute force"
                },
                "threads": {
                    "type": "integer",
                    "description": "Number of threads",
                    "default": 10
                }
            },
            "required": ["domain"]
        }),
    }
}

pub async fn execute_dnsrecon(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["domain"])?;
    
    let domain = get_string_arg(&arguments, "domain").unwrap();
    let enum_type = get_string_arg(&arguments, "type").unwrap_or("std".to_string());
    
    let mut args = vec!["-d".to_string(), domain, "-t".to_string(), enum_type];
    
    if let Some(threads) = get_int_arg(&arguments, "threads") {
        args.push("--threads".to_string());
        args.push(threads.to_string());
    }
    
    if let Some(wordlist) = get_string_arg(&arguments, "wordlist") {
        args.push("-D".to_string());
        args.push(wordlist);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("dnsrecon", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Nmap tool
pub fn nmap_tool() -> Tool {
    Tool {
        name: "nmap".to_string(),
        description: "Network discovery and security auditing tool".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target IP address or hostname"
                },
                "ports": {
                    "type": "string",
                    "description": "Port specification (e.g., '22,80,443' or '1-1000')"
                },
                "scan_type": {
                    "type": "string",
                    "description": "Scan type (-sS, -sT, -sU, -sN, etc.)",
                    "default": "-sS"
                },
                "timing": {
                    "type": "string",
                    "description": "Timing template (T0-T5)",
                    "default": "T3"
                },
                "service_detection": {
                    "type": "boolean",
                    "description": "Enable service detection (-sV)",
                    "default": false
                },
                "os_detection": {
                    "type": "boolean",
                    "description": "Enable OS detection (-O)",
                    "default": false
                },
                "aggressive": {
                    "type": "boolean",
                    "description": "Enable aggressive scan (-A)",
                    "default": false
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_nmap(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let mut args = vec![];
    
    // Scan type
    let scan_type = get_string_arg(&arguments, "scan_type").unwrap_or("-sS".to_string());
    args.push(scan_type);
    
    // Timing
    let timing = get_string_arg(&arguments, "timing").unwrap_or("T3".to_string());
    args.push(format!("-{}", timing));
    
    // Port specification
    if let Some(ports) = get_string_arg(&arguments, "ports") {
        args.push("-p".to_string());
        args.push(ports);
    }
    
    // Service detection
    if get_bool_arg(&arguments, "service_detection").unwrap_or(false) {
        args.push("-sV".to_string());
    }
    
    // OS detection
    if get_bool_arg(&arguments, "os_detection").unwrap_or(false) {
        args.push("-O".to_string());
    }
    
    // Aggressive scan
    if get_bool_arg(&arguments, "aggressive").unwrap_or(false) {
        args.push("-A".to_string());
    }
    
    args.push(target);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("nmap", &args_str, Some(600)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Masscan tool
pub fn masscan_tool() -> Tool {
    Tool {
        name: "masscan".to_string(),
        description: "High-speed port scanner".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target IP address or CIDR range"
                },
                "ports": {
                    "type": "string",
                    "description": "Port specification (e.g., '22,80,443' or '1-65535')",
                    "default": "1-65535"
                },
                "rate": {
                    "type": "integer",
                    "description": "Packets per second rate",
                    "default": 1000
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_masscan(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let ports = get_string_arg(&arguments, "ports").unwrap_or("1-65535".to_string());
    let rate = get_int_arg(&arguments, "rate").unwrap_or(1000);
    
    let args = vec![
        "-p".to_string(),
        ports,
        "--rate".to_string(),
        rate.to_string(),
        target,
    ];
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("masscan", &args_str, Some(600)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Unicornscan tool
pub fn unicornscan_tool() -> Tool {
    Tool {
        name: "unicornscan".to_string(),
        description: "Asynchronous network stimulus delivery engine".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target IP address or hostname"
                },
                "ports": {
                    "type": "string",
                    "description": "Port specification"
                },
                "mode": {
                    "type": "string",
                    "description": "Scan mode (T for TCP, U for UDP)",
                    "default": "T"
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_unicornscan(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let mode = get_string_arg(&arguments, "mode").unwrap_or("T".to_string());
    
    let mut args = vec![format!("-m{}", mode)];
    
    if let Some(ports) = get_string_arg(&arguments, "ports") {
        args.push(format!("{}:{}", target, ports));
    } else {
        args.push(target);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("unicornscan", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// ZMap tool
pub fn zmap_tool() -> Tool {
    Tool {
        name: "zmap".to_string(),
        description: "Fast single packet network scanner".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target IP address or CIDR range"
                },
                "port": {
                    "type": "integer",
                    "description": "Target port",
                    "default": 80
                },
                "rate": {
                    "type": "integer",
                    "description": "Packets per second rate",
                    "default": 10000
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_zmap(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let port = get_int_arg(&arguments, "port").unwrap_or(80);
    let rate = get_int_arg(&arguments, "rate").unwrap_or(10000);
    
    let args = vec![
        "-p".to_string(),
        port.to_string(),
        "-r".to_string(),
        rate.to_string(),
        target,
    ];
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("zmap", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// IKE-Scan tool
pub fn ike_scan_tool() -> Tool {
    Tool {
        name: "ike-scan".to_string(),
        description: "IKE (IPSec) VPN scanner and identifier".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target IP address or hostname"
                },
                "aggressive": {
                    "type": "boolean",
                    "description": "Use aggressive mode",
                    "default": false
                },
                "auth_method": {
                    "type": "string",
                    "description": "Authentication method (1=PSK, 3=RSA-Sig, etc.)"
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_ike_scan(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let mut args = vec![];
    
    if get_bool_arg(&arguments, "aggressive").unwrap_or(false) {
        args.push("-A".to_string());
    }
    
    if let Some(auth_method) = get_string_arg(&arguments, "auth_method") {
        args.push("--auth".to_string());
        args.push(auth_method);
    }
    
    args.push(target);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("ike-scan", &args_str, Some(60)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}
