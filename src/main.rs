use kali_mcp_server::McpServer;
use clap::{Arg, Command};
use log::{error, info};

#[tokio::main]
async fn main() {
    env_logger::init();
    
    let matches = Command::new("kali-mcp-server")
        .version("0.1.0")
        .author("Security Tools MCP Server")
        .about("MCP server exposing Kali Linux security tools")
        .arg(
            Arg::new("stdio")
                .long("stdio")
                .help("Run server using stdio transport")
                .action(clap::ArgAction::SetTrue)
        )
        .get_matches();

    let server = McpServer::new();
    
    if matches.get_flag("stdio") {
        info!("Starting MCP server with stdio transport");
        if let Err(e) = server.run_stdio().await {
            error!("Server error: {}", e);
            std::process::exit(1);
        }
    } else {
        println!("Kali MCP Server v0.1.0");
        println!("Usage: kali-mcp-server --stdio");
        println!("\nThis server exposes the following security tools as MCP tools:");
        
        println!("\n📡 Network Reconnaissance:");
        println!("  • whois        - WHOIS domain/IP lookups");
        println!("  • dig          - DNS record queries");
        println!("  • dnsenum      - DNS enumeration");
        println!("  • dnsrecon     - DNS reconnaissance");
        println!("  • nmap         - Network port scanning");
        println!("  • masscan      - High-speed port scanning");
        println!("  • unicornscan  - Asynchronous network scanning");
        println!("  • zmap         - Internet-wide network scanning");
        println!("  • ike-scan     - IKE/IPSec VPN scanning");
        
        println!("\n🌐 Web Reconnaissance:");
        println!("  • whatweb      - Web application fingerprinting");
        println!("  • wafw00f      - Web Application Firewall detection");
        println!("  • dirb         - Web content directory scanning");
        println!("  • gobuster     - Directory/DNS/VHost fuzzing");
        println!("  • feroxbuster  - Fast recursive content discovery");
        println!("  • nikto        - Web vulnerability scanning");
        println!("  • wfuzz        - Web application fuzzing");
        println!("  • arachni      - Web application security scanning");
        
        println!("\n🔍 Enumeration:");
        println!("  • enum4linux   - Windows/Samba enumeration");
        println!("  • enum4linux-ng - Next-gen Windows/Samba enumeration");
        println!("  • smbmap       - SMB share enumeration");
        println!("  • rpcclient    - MS-RPC enumeration");
        println!("  • snmpwalk     - SNMP enumeration");
        println!("  • ldapsearch   - LDAP directory searches");
        
        println!("\n📶 Wireless Security:");
        println!("  • airmon-ng    - Monitor mode management");
        println!("  • airodump-ng  - 802.11 packet capture");
        println!("  • wash         - WPS-enabled AP scanner");
        println!("  • kismet       - Wireless network detection");
        println!("  • bettercap    - Network reconnaissance framework");
        
        println!("\n🔐 SSL/Network Tools:");
        println!("  • netcat       - Network connections utility");
        println!("  • curl         - HTTP client");
        println!("  • wget         - Network downloader");
        println!("  • sslscan      - SSL/TLS security scanner");
        println!("  • sslyze       - SSL/TLS configuration analyzer");
        
        println!("\n🕵️ OSINT (Open Source Intelligence):");
        println!("  • theharvester - Email/subdomain gathering");
        println!("  • sublist3r    - Subdomain enumeration");
        println!("  • amass        - Attack surface mapping");
        println!("  • maltego      - Link analysis and data mining");
        println!("  • shodan       - Internet-connected device search");
        println!("  • recon-ng     - Reconnaissance framework");
        println!("  • metagoofil   - Metadata extraction");
        
        println!("\n🚀 To start the server:");
        println!("  kali-mcp-server --stdio");
        
        println!("\n⚠️  Security Notice:");
        println!("  This server executes system commands. Ensure proper access controls");
        println!("  and run only in trusted environments. Some tools require root privileges.");
        
        println!("\n📖 For detailed usage and examples, see the documentation.");
    }
}
