#!/bin/bash

# Kali MCP Server Build Script
# This script builds the MCP server for Kali Linux

set -e

echo "🚀 Building Kali MCP Server..."

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust/Cargo not found. Please install Rust first:"
    echo "   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    echo "   source ~/.cargo/env"
    exit 1
fi

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo "❌ Cargo.toml not found. Please run this script from the project root."
    exit 1
fi

# Build the project
echo "🔨 Compiling..."
cargo build --release

# Check if build was successful
if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
    echo "📍 Binary location: ./target/release/kali-mcp-server"
    echo ""
    echo "🚀 To install system-wide:"
    echo "   sudo cp target/release/kali-mcp-server /usr/local/bin/"
    echo ""
    echo "🏃 To run:"
    echo "   ./target/release/kali-mcp-server --stdio"
    echo ""
    echo "📖 See README.md for detailed usage instructions."
else
    echo "❌ Build failed!"
    exit 1
fi
