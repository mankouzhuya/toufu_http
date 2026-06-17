# ToFu Http CLI Build Script

Write-Host "=========================================" -ForegroundColor Cyan
Write-Host "  ToFu Http CLI Build Script" -ForegroundColor Cyan
Write-Host "=========================================" -ForegroundColor Cyan

$ErrorActionPreference = "Stop"

if (-not (Test-Path "Cargo.toml")) {
    Write-Host "Error: Please run this script in the project root directory" -ForegroundColor Red
    exit 1
}

$PROJECT_NAME = "tofu_http_cli"
$RELEASE_DIR = "release_cli"

Write-Host ""
Write-Host "[Step 1] Cleaning old build artifacts..." -ForegroundColor Yellow
if (Test-Path $RELEASE_DIR) {
    Remove-Item -Path $RELEASE_DIR -Recurse -Force
}
if (Test-Path "static\assets") {
    Remove-Item -Path "static\assets" -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host ""
Write-Host "[Step 2] Building frontend..." -ForegroundColor Yellow
Push-Location frontend

if (-not (Test-Path "node_modules")) {
    Write-Host "Installing npm dependencies..."
    npm install
    if (-not $?) {
        Write-Host "Error: npm install failed" -ForegroundColor Red
        Pop-Location
        exit 1
    }
}

Write-Host "Running npm build..."
npm run build
if (-not $?) {
    Write-Host "Error: npm build failed" -ForegroundColor Red
    Pop-Location
    exit 1
}

Pop-Location

if (-not (Test-Path "static\index.html")) {
    Write-Host "Error: Frontend build output not found in static directory" -ForegroundColor Red
    exit 1
}

Write-Host "Frontend build completed successfully" -ForegroundColor Green

Write-Host ""
Write-Host "[Step 3] Building Rust project (CLI version with embedded assets)..." -ForegroundColor Yellow
cargo build --release
if (-not $?) {
    Write-Host "Error: Rust build failed" -ForegroundColor Red
    exit 1
}

if (-not (Test-Path "target\release\tofu_http.exe")) {
    Write-Host "Error: Compiled executable not found" -ForegroundColor Red
    exit 1
}

Write-Host "Rust build completed successfully" -ForegroundColor Green

Write-Host ""
Write-Host "[Step 4] Creating release package..." -ForegroundColor Yellow
New-Item -ItemType Directory -Path $RELEASE_DIR -Force | Out-Null

Copy-Item -Path "target\release\tofu_http.exe" -Destination "$RELEASE_DIR\$PROJECT_NAME.exe"

Write-Host ""
Write-Host "[Step 5] Creating README..." -ForegroundColor Yellow
$readme = @(
    "ToFu Http CLI Version",
    "=====================",
    "",
    "LAN file sharing server via command line.",
    "",
    "Usage: tofu_http_cli.exe [OPTIONS]",
    "",
    "Options:",
    "  -p, --port PORT              Server port (default: 80)",
    "  --log-level LEVEL            Log level (default: info)",
    "                              Values: trace, debug, info, warn, error",
    "  -s, --shared-dir DIR         Shared directory (default: exe location)",
    "  --allow-anonymous BOOL       Allow anonymous access (default: true)",
    "  --user USER:PASS             User credentials (format: username:password)",
    "                              Can add up to 3 users",
    "",
    "Examples:",
    "  tofu_http_cli.exe",
    "  tofu_http_cli.exe --port 8080 --shared-dir C:\shared",
    "  tofu_http_cli.exe --allow-anonymous false --user admin:password123",
    "",
    "Note: All assets embedded in single binary."
)
Set-Content -Path "$RELEASE_DIR\README.txt" -Value $readme -Encoding UTF8

Write-Host ""
Write-Host "=========================================" -ForegroundColor Green
Write-Host "  Build Completed Successfully!" -ForegroundColor Green
Write-Host "=========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Release directory: $RELEASE_DIR"
Write-Host "Executable: $PROJECT_NAME.exe (single binary)"
Write-Host ""

$exeSize = (Get-Item "$RELEASE_DIR\$PROJECT_NAME.exe").Length / 1MB
Write-Host "Binary size: $([math]::Round($exeSize, 2)) MB" -ForegroundColor Cyan