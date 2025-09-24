use crate::mcp::types::{Tool, ToolResult, TextContent};
use crate::error::{McpError, Result};
use crate::tools::{network_recon, web_recon, enumeration, wireless, ssl_network, osint};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::process::Command;
use log::{debug, warn};

pub struct ToolRegistry {
    tools: HashMap<String, Tool>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            tools: HashMap::new(),
        };
        registry.register_all_tools();
        registry
    }

    fn register_all_tools(&mut self) {
        // Network reconnaissance tools
        self.register_tool(network_recon::whois_tool());
        self.register_tool(network_recon::dig_tool());
        self.register_tool(network_recon::dnsenum_tool());
        self.register_tool(network_recon::dnsrecon_tool());
        self.register_tool(network_recon::nmap_tool());
        self.register_tool(network_recon::masscan_tool());
        self.register_tool(network_recon::unicornscan_tool());
        self.register_tool(network_recon::zmap_tool());
        self.register_tool(network_recon::ike_scan_tool());

        // Web reconnaissance tools
        self.register_tool(web_recon::whatweb_tool());
        self.register_tool(web_recon::wafw00f_tool());
        self.register_tool(web_recon::dirb_tool());
        self.register_tool(web_recon::gobuster_tool());
        self.register_tool(web_recon::feroxbuster_tool());
        self.register_tool(web_recon::nikto_tool());
        self.register_tool(web_recon::wfuzz_tool());
        self.register_tool(web_recon::arachni_tool());

        // Enumeration tools
        self.register_tool(enumeration::enum4linux_tool());
        self.register_tool(enumeration::enum4linux_ng_tool());
        self.register_tool(enumeration::smbmap_tool());
        self.register_tool(enumeration::rpcclient_tool());
        self.register_tool(enumeration::snmpwalk_tool());
        self.register_tool(enumeration::ldapsearch_tool());

        // Wireless tools
        self.register_tool(wireless::airmon_ng_tool());
        self.register_tool(wireless::airodump_ng_tool());
        self.register_tool(wireless::wash_tool());
        self.register_tool(wireless::kismet_tool());
        self.register_tool(wireless::bettercap_tool());

        // SSL and network tools
        self.register_tool(ssl_network::netcat_tool());
        self.register_tool(ssl_network::curl_tool());
        self.register_tool(ssl_network::wget_tool());
        self.register_tool(ssl_network::sslscan_tool());
        self.register_tool(ssl_network::sslyze_tool());

        // OSINT tools
        self.register_tool(osint::theharvester_tool());
        self.register_tool(osint::sublist3r_tool());
        self.register_tool(osint::amass_tool());
        self.register_tool(osint::maltego_tool());
        self.register_tool(osint::shodan_tool());
        self.register_tool(osint::recon_ng_tool());
        self.register_tool(osint::metagoofil_tool());
    }

    fn register_tool(&mut self, tool: Tool) {
        self.tools.insert(tool.name.clone(), tool);
    }

    pub fn list_tools(&self) -> Vec<&Tool> {
        self.tools.values().collect()
    }

    pub async fn execute_tool(&self, name: &str, arguments: HashMap<String, Value>) -> Result<ToolResult> {
        let tool = self.tools.get(name)
            .ok_or_else(|| McpError::ToolNotFound(name.to_string()))?;

        debug!("Executing tool: {} with args: {:?}", name, arguments);

        match name {
            // Network reconnaissance
            "whois" => network_recon::execute_whois(arguments).await,
            "dig" => network_recon::execute_dig(arguments).await,
            "dnsenum" => network_recon::execute_dnsenum(arguments).await,
            "dnsrecon" => network_recon::execute_dnsrecon(arguments).await,
            "nmap" => network_recon::execute_nmap(arguments).await,
            "masscan" => network_recon::execute_masscan(arguments).await,
            "unicornscan" => network_recon::execute_unicornscan(arguments).await,
            "zmap" => network_recon::execute_zmap(arguments).await,
            "ike-scan" => network_recon::execute_ike_scan(arguments).await,

            // Web reconnaissance
            "whatweb" => web_recon::execute_whatweb(arguments).await,
            "wafw00f" => web_recon::execute_wafw00f(arguments).await,
            "dirb" => web_recon::execute_dirb(arguments).await,
            "gobuster" => web_recon::execute_gobuster(arguments).await,
            "feroxbuster" => web_recon::execute_feroxbuster(arguments).await,
            "nikto" => web_recon::execute_nikto(arguments).await,
            "wfuzz" => web_recon::execute_wfuzz(arguments).await,
            "arachni" => web_recon::execute_arachni(arguments).await,

            // Enumeration
            "enum4linux" => enumeration::execute_enum4linux(arguments).await,
            "enum4linux-ng" => enumeration::execute_enum4linux_ng(arguments).await,
            "smbmap" => enumeration::execute_smbmap(arguments).await,
            "rpcclient" => enumeration::execute_rpcclient(arguments).await,
            "snmpwalk" => enumeration::execute_snmpwalk(arguments).await,
            "ldapsearch" => enumeration::execute_ldapsearch(arguments).await,

            // Wireless
            "airmon-ng" => wireless::execute_airmon_ng(arguments).await,
            "airodump-ng" => wireless::execute_airodump_ng(arguments).await,
            "wash" => wireless::execute_wash(arguments).await,
            "kismet" => wireless::execute_kismet(arguments).await,
            "bettercap" => wireless::execute_bettercap(arguments).await,

            // SSL and network
            "netcat" => ssl_network::execute_netcat(arguments).await,
            "curl" => ssl_network::execute_curl(arguments).await,
            "wget" => ssl_network::execute_wget(arguments).await,
            "sslscan" => ssl_network::execute_sslscan(arguments).await,
            "sslyze" => ssl_network::execute_sslyze(arguments).await,

            // OSINT
            "theharvester" => osint::execute_theharvester(arguments).await,
            "sublist3r" => osint::execute_sublist3r(arguments).await,
            "amass" => osint::execute_amass(arguments).await,
            "maltego" => osint::execute_maltego(arguments).await,
            "shodan" => osint::execute_shodan(arguments).await,
            "recon-ng" => osint::execute_recon_ng(arguments).await,
            "metagoofil" => osint::execute_metagoofil(arguments).await,

            _ => Err(McpError::ToolNotFound(name.to_string())),
        }
    }
}

// Utility function to execute system commands
pub async fn execute_command(command: &str, args: &[&str], timeout_secs: Option<u64>) -> Result<String> {
    debug!("Executing command: {} {:?}", command, args);
    
    let mut cmd = Command::new(command);
    cmd.args(args);
    
    let output = match timeout_secs {
        Some(timeout) => {
            tokio::time::timeout(
                std::time::Duration::from_secs(timeout),
                tokio::task::spawn_blocking(move || cmd.output())
            ).await
            .map_err(|_| McpError::Generic("Command timeout".to_string()))?
            .map_err(|e| McpError::Generic(format!("Command execution error: {}", e)))?
        },
        None => {
            tokio::task::spawn_blocking(move || cmd.output()).await
            .map_err(|e| McpError::Generic(format!("Command execution error: {}", e)))?
        }
    };

    let output = output.map_err(|e| McpError::Generic(format!("Failed to execute {}: {}", command, e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        warn!("Command failed with status {}: {}", output.status, stderr);
        return Err(McpError::ToolExecution(format!("Command failed: {}", stderr)));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.to_string())
}

// Utility function to validate required arguments
pub fn validate_required_args(arguments: &HashMap<String, Value>, required: &[&str]) -> Result<()> {
    for &key in required {
        if !arguments.contains_key(key) {
            return Err(McpError::InvalidArguments(format!("Missing required argument: {}", key)));
        }
    }
    Ok(())
}

// Utility function to get string argument
pub fn get_string_arg(arguments: &HashMap<String, Value>, key: &str) -> Option<String> {
    arguments.get(key)?.as_str().map(|s| s.to_string())
}

// Utility function to get boolean argument
pub fn get_bool_arg(arguments: &HashMap<String, Value>, key: &str) -> Option<bool> {
    arguments.get(key)?.as_bool()
}

// Utility function to get integer argument
pub fn get_int_arg(arguments: &HashMap<String, Value>, key: &str) -> Option<i64> {
    arguments.get(key)?.as_i64()
}
