# ToFu Http GUI Build Script

Write-Host "=========================================" -ForegroundColor Cyan
Write-Host "  ToFu Http GUI Build Script" -ForegroundColor Cyan
Write-Host "=========================================" -ForegroundColor Cyan

$ErrorActionPreference = "Stop"

if (-not (Test-Path "Cargo.toml")) {
    Write-Host "Error: Please run this script in the project root directory" -ForegroundColor Red
    exit 1
}

$PROJECT_NAME = "tofu_http_gui"
$RELEASE_DIR = "release_gui"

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
Write-Host "[Step 3] Building Rust project (GUI version with embedded assets)..." -ForegroundColor Yellow
cargo build --release --features gui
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
$readme = "ToFu Http GUI Version", "=====================", "", "LAN file sharing server with GUI.", "", "Usage: Double-click tofu_http_gui.exe", "", "Features:", "  - Configure server via GUI", "  - Set shared directory, port, protocol", "  - Start/Stop service with buttons", "", "Note: All assets embedded in single binary."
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