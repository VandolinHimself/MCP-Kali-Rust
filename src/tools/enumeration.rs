use crate::mcp::types::{Tool, ToolResult, TextContent};
use crate::error::Result;
use crate::tools::registry::{execute_command, validate_required_args, get_string_arg, get_bool_arg, get_int_arg};
use serde_json::{json, Value};
use std::collections::HashMap;

// Enum4linux tool
pub fn enum4linux_tool() -> Tool {
    Tool {
        name: "enum4linux".to_string(),
        description: "Enumerate information from Windows and Samba hosts".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target IP address or hostname"
                },
                "username": {
                    "type": "string",
                    "description": "Username for authentication"
                },
                "password": {
                    "type": "string",
                    "description": "Password for authentication"
                },
                "all": {
                    "type": "boolean",
                    "description": "Do all simple enumeration",
                    "default": true
                },
                "verbose": {
                    "type": "boolean",
                    "description": "Verbose output",
                    "default": false
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_enum4linux(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let mut args = vec![];
    
    if get_bool_arg(&arguments, "all").unwrap_or(true) {
        args.push("-a".to_string());
    }
    
    if get_bool_arg(&arguments, "verbose").unwrap_or(false) {
        args.push("-v".to_string());
    }
    
    if let Some(username) = get_string_arg(&arguments, "username") {
        args.push("-u".to_string());
        args.push(username);
        
        if let Some(password) = get_string_arg(&arguments, "password") {
            args.push("-p".to_string());
            args.push(password);
        }
    }
    
    args.push(target);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("enum4linux", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// Enum4linux-ng tool
pub fn enum4linux_ng_tool() -> Tool {
    Tool {
        name: "enum4linux-ng".to_string(),
        description: "Next generation enum4linux - enumerate information from Windows and Samba hosts".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target IP address or hostname"
                },
                "username": {
                    "type": "string",
                    "description": "Username for authentication"
                },
                "password": {
                    "type": "string",
                    "description": "Password for authentication"
                },
                "all": {
                    "type": "boolean",
                    "description": "Do all simple enumeration",
                    "default": true
                },
                "output_file": {
                    "type": "string",
                    "description": "Output file for results"
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_enum4linux_ng(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let mut args = vec![];
    
    if get_bool_arg(&arguments, "all").unwrap_or(true) {
        args.push("-A".to_string());
    }
    
    if let Some(username) = get_string_arg(&arguments, "username") {
        args.push("-u".to_string());
        args.push(username);
        
        if let Some(password) = get_string_arg(&arguments, "password") {
            args.push("-p".to_string());
            args.push(password);
        }
    }
    
    if let Some(output_file) = get_string_arg(&arguments, "output_file") {
        args.push("-oA".to_string());
        args.push(output_file);
    }
    
    args.push(target);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("enum4linux-ng", &args_str, Some(300)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// SMBMap tool
pub fn smbmap_tool() -> Tool {
    Tool {
        name: "smbmap".to_string(),
        description: "SMB enumeration tool".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "host": {
                    "type": "string",
                    "description": "Target IP address or hostname"
                },
                "username": {
                    "type": "string",
                    "description": "Username for authentication"
                },
                "password": {
                    "type": "string",
                    "description": "Password for authentication"
                },
                "domain": {
                    "type": "string",
                    "description": "Domain name"
                },
                "recursive": {
                    "type": "boolean",
                    "description": "Recursively list directories",
                    "default": false
                },
                "download": {
                    "type": "string",
                    "description": "Download a file (format: 'SHARE/path/to/file')"
                }
            },
            "required": ["host"]
        }),
    }
}

pub async fn execute_smbmap(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["host"])?;
    
    let host = get_string_arg(&arguments, "host").unwrap();
    let mut args = vec!["-H".to_string(), host];
    
    if let Some(username) = get_string_arg(&arguments, "username") {
        args.push("-u".to_string());
        args.push(username);
        
        if let Some(password) = get_string_arg(&arguments, "password") {
            args.push("-p".to_string());
            args.push(password);
        }
    }
    
    if let Some(domain) = get_string_arg(&arguments, "domain") {
        args.push("-d".to_string());
        args.push(domain);
    }
    
    if get_bool_arg(&arguments, "recursive").unwrap_or(false) {
        args.push("-R".to_string());
    }
    
    if let Some(download) = get_string_arg(&arguments, "download") {
        args.push("--download".to_string());
        args.push(download);
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("smbmap", &args_str, Some(120)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// RPCClient tool
pub fn rpcclient_tool() -> Tool {
    Tool {
        name: "rpcclient".to_string(),
        description: "MS-RPC client tool for enumeration".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target IP address or hostname"
                },
                "username": {
                    "type": "string",
                    "description": "Username for authentication"
                },
                "password": {
                    "type": "string",
                    "description": "Password for authentication"
                },
                "command": {
                    "type": "string",
                    "description": "RPC command to execute (e.g., 'enumdomusers', 'enumdomgroups')"
                },
                "null_session": {
                    "type": "boolean",
                    "description": "Use null session",
                    "default": false
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_rpcclient(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let mut args = vec![];
    
    if get_bool_arg(&arguments, "null_session").unwrap_or(false) {
        args.push("-N".to_string());
    } else if let Some(username) = get_string_arg(&arguments, "username") {
        args.push("-U".to_string());
        if let Some(password) = get_string_arg(&arguments, "password") {
            args.push(format!("{}%{}", username, password));
        } else {
            args.push(username);
        }
    }
    
    if let Some(command) = get_string_arg(&arguments, "command") {
        args.push("-c".to_string());
        args.push(command);
    }
    
    args.push(target);
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("rpcclient", &args_str, Some(60)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// SNMPWalk tool
pub fn snmpwalk_tool() -> Tool {
    Tool {
        name: "snmpwalk".to_string(),
        description: "SNMP enumeration tool".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "target": {
                    "type": "string",
                    "description": "Target IP address or hostname"
                },
                "community": {
                    "type": "string",
                    "description": "SNMP community string",
                    "default": "public"
                },
                "version": {
                    "type": "string",
                    "description": "SNMP version (1, 2c, 3)",
                    "default": "2c"
                },
                "oid": {
                    "type": "string",
                    "description": "SNMP OID to walk (default: system tree)"
                }
            },
            "required": ["target"]
        }),
    }
}

pub async fn execute_snmpwalk(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["target"])?;
    
    let target = get_string_arg(&arguments, "target").unwrap();
    let community = get_string_arg(&arguments, "community").unwrap_or("public".to_string());
    let version = get_string_arg(&arguments, "version").unwrap_or("2c".to_string());
    let oid = get_string_arg(&arguments, "oid").unwrap_or("1.3.6.1.2.1.1".to_string());
    
    let args = vec![
        "-v".to_string(),
        version,
        "-c".to_string(),
        community,
        target,
        oid,
    ];
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("snmpwalk", &args_str, Some(120)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}

// LDAPSearch tool
pub fn ldapsearch_tool() -> Tool {
    Tool {
        name: "ldapsearch".to_string(),
        description: "LDAP search utility".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "host": {
                    "type": "string",
                    "description": "LDAP server hostname or IP"
                },
                "port": {
                    "type": "integer",
                    "description": "LDAP server port",
                    "default": 389
                },
                "base_dn": {
                    "type": "string",
                    "description": "Base DN for search"
                },
                "bind_dn": {
                    "type": "string",
                    "description": "Bind DN for authentication"
                },
                "bind_password": {
                    "type": "string",
                    "description": "Password for bind DN"
                },
                "filter": {
                    "type": "string",
                    "description": "LDAP search filter",
                    "default": "(objectClass=*)"
                },
                "attributes": {
                    "type": "string",
                    "description": "Attributes to retrieve (comma-separated)"
                },
                "scope": {
                    "type": "string",
                    "description": "Search scope (base, one, sub)",
                    "default": "sub"
                }
            },
            "required": ["host"]
        }),
    }
}

pub async fn execute_ldapsearch(arguments: HashMap<String, Value>) -> Result<ToolResult> {
    validate_required_args(&arguments, &["host"])?;
    
    let host = get_string_arg(&arguments, "host").unwrap();
    let port = get_int_arg(&arguments, "port").unwrap_or(389);
    let filter = get_string_arg(&arguments, "filter").unwrap_or("(objectClass=*)".to_string());
    let scope = get_string_arg(&arguments, "scope").unwrap_or("sub".to_string());
    
    let mut args = vec![
        "-H".to_string(),
        format!("ldap://{}:{}", host, port),
        "-s".to_string(),
        scope,
        "-x".to_string(), // Simple authentication
    ];
    
    if let Some(base_dn) = get_string_arg(&arguments, "base_dn") {
        args.push("-b".to_string());
        args.push(base_dn);
    }
    
    if let Some(bind_dn) = get_string_arg(&arguments, "bind_dn") {
        args.push("-D".to_string());
        args.push(bind_dn);
        
        if let Some(password) = get_string_arg(&arguments, "bind_password") {
            args.push("-w".to_string());
            args.push(password);
        }
    }
    
    args.push(filter);
    
    if let Some(attributes) = get_string_arg(&arguments, "attributes") {
        for attr in attributes.split(',') {
            args.push(attr.trim().to_string());
        }
    }
    
    let args_str: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let output = execute_command("ldapsearch", &args_str, Some(120)).await?;
    
    Ok(ToolResult {
        content: vec![TextContent::new(output)],
        is_error: None,
    })
}
