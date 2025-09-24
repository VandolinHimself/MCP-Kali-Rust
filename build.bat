@echo off
REM Kali MCP Server Build Script for Windows
REM This script builds the MCP server (to be deployed on Kali Linux)

echo 🚀 Building Kali MCP Server...

REM Check if Rust is installed
where cargo >nul 2>&1
if %errorlevel% neq 0 (
    echo ❌ Rust/Cargo not found. Please install Rust first:
    echo    https://rustup.rs/
    echo    Then restart your terminal and run this script again.
    pause
    exit /b 1
)

REM Check if we're in the right directory
if not exist "Cargo.toml" (
    echo ❌ Cargo.toml not found. Please run this script from the project root.
    pause
    exit /b 1
)

REM Build the project
echo 🔨 Compiling...
cargo build --release

if %errorlevel% equ 0 (
    echo ✅ Build successful!
    echo 📍 Binary location: .\target\release\kali-mcp-server.exe
    echo.
    echo 📦 To deploy to Kali Linux:
    echo    1. Copy the entire project folder to your Kali system
    echo    2. Run: chmod +x build.sh install.sh
    echo    3. Run: ./install.sh
    echo.
    echo 📖 See README.md for detailed usage instructions.
) else (
    echo ❌ Build failed!
    pause
    exit /b 1
)

pause
