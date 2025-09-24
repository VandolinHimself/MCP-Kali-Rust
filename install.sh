#!/bin/bash

# Kali MCP Server Installation Script
# This script installs dependencies and builds the MCP server

set -e

echo "🔧 Kali MCP Server Installation Script"
echo "======================================"

# Check if running on Linux
if [[ "$OSTYPE" != "linux-gnu"* ]]; then
    echo "❌ This script is designed for Linux systems (preferably Kali Linux)"
    exit 1
fi

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Install Rust if not present
if ! command_exists cargo; then
    echo "🦀 Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source ~/.cargo/env
    echo "✅ Rust installed successfully"
else
    echo "✅ Rust is already installed"
fi

# Update package list
echo "📦 Updating package list..."
sudo apt update

# Install security tools
echo "🛠️  Installing security tools..."

# Core network tools (usually pre-installed)
CORE_TOOLS="nmap masscan nikto dirb gobuster whatweb wafw00f netcat curl wget"
for tool in $CORE_TOOLS; do
    if ! command_exists $tool; then
        echo "Installing $tool..."
        sudo apt install -y $tool 2>/dev/null || echo "⚠️  Could not install $tool"
    fi
done

# Enumeration tools
ENUM_TOOLS="enum4linux smbclient rpcclient snmp ldap-utils"
for tool in $ENUM_TOOLS; do
    if ! dpkg -l | grep -q $tool; then
        echo "Installing $tool..."
        sudo apt install -y $tool 2>/dev/null || echo "⚠️  Could not install $tool"
    fi
done

# Wireless tools
WIRELESS_TOOLS="aircrack-ng kismet"
for tool in $WIRELESS_TOOLS; do
    if ! dpkg -l | grep -q $tool; then
        echo "Installing $tool..."
        sudo apt install -y $tool 2>/dev/null || echo "⚠️  Could not install $tool"
    fi
done

# SSL tools
SSL_TOOLS="sslscan"
for tool in $SSL_TOOLS; do
    if ! command_exists $tool; then
        echo "Installing $tool..."
        sudo apt install -y $tool 2>/dev/null || echo "⚠️  Could not install $tool"
    fi
done

# OSINT tools (may not be available in all repos)
echo "🔍 Installing OSINT tools (some may not be available)..."
OSINT_TOOLS="theharvester sublist3r recon-ng metagoofil"
for tool in $OSINT_TOOLS; do
    if ! command_exists $tool; then
        echo "Attempting to install $tool..."
        sudo apt install -y $tool 2>/dev/null || echo "⚠️  Could not install $tool (may need manual installation)"
    fi
done

# Additional tools that might need special installation
echo "🔧 Installing additional tools..."

# Feroxbuster (Rust-based, might need different approach)
if ! command_exists feroxbuster; then
    echo "Installing feroxbuster..."
    sudo apt install -y feroxbuster 2>/dev/null || {
        echo "⚠️  feroxbuster not in repos, trying cargo install..."
        cargo install feroxbuster 2>/dev/null || echo "⚠️  Could not install feroxbuster"
    }
fi

# Amass
if ! command_exists amass; then
    echo "Installing amass..."
    sudo apt install -y amass 2>/dev/null || {
        echo "⚠️  amass not in repos, you may need to install manually from GitHub"
        echo "    https://github.com/OWASP/Amass"
    }
fi

# Build the MCP server
echo "🔨 Building Kali MCP Server..."
if [ -f "Cargo.toml" ]; then
    cargo build --release
    
    if [ $? -eq 0 ]; then
        echo "✅ Build successful!"
        
        # Offer to install system-wide
        read -p "📦 Install system-wide? (y/N): " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            sudo cp target/release/kali-mcp-server /usr/local/bin/
            echo "✅ Installed to /usr/local/bin/kali-mcp-server"
        fi
    else
        echo "❌ Build failed!"
        exit 1
    fi
else
    echo "❌ Cargo.toml not found. Please run from project directory."
    exit 1
fi

echo ""
echo "🎉 Installation complete!"
echo ""
echo "🚀 To start the server:"
echo "   kali-mcp-server --stdio    # if installed system-wide"
echo "   ./target/release/kali-mcp-server --stdio    # from project directory"
echo ""
echo "⚠️  Security Notes:"
echo "   • Some tools require root privileges"
echo "   • Only scan systems you own or have permission to test"
echo "   • Be aware of network impact and rate limiting"
echo ""
echo "📖 See README.md for detailed usage instructions."
