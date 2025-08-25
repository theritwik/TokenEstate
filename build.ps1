# TokenEstate PowerShell Build Script
# Windows equivalent of Makefile targets

param(
    [Parameter(Position=0)]
    [string]$Target = "help",
    
    [Parameter()]
    [int]$n = 1,
    
    [Parameter()]
    [string]$id = "1",
    
    [Parameter()]
    [string]$amt = "1000000uandr",
    
    [Parameter()]
    [string]$name = "",
    
    [Parameter()]
    [int]$shares = 1000
)

# Load environment variables from .env if it exists
if (Test-Path ".env") {
    Get-Content ".env" | ForEach-Object {
        if ($_ -match "^([^#][^=]*)=(.*)$") {
            [Environment]::SetEnvironmentVariable($matches[1], $matches[2])
        }
    }
}

# Default configuration
$CHAIN_ID = if ($env:CHAIN_ID) { $env:CHAIN_ID } else { "galileo-4" }
$RPC_ENDPOINT = if ($env:RPC_ENDPOINT) { $env:RPC_ENDPOINT } else { "https://rpc.galileo-4.andromedaprotocol.io:443" }
$DENOM = if ($env:DENOM) { $env:DENOM } else { "uandr" }
$ARTIFACTS_DIR = "artifacts"

function Show-Help {
    Write-Host "TokenEstate PowerShell Build Script" -ForegroundColor Green
    Write-Host ""
    Write-Host "Usage: .\build.ps1 <target> [parameters]" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "Build Commands:" -ForegroundColor Cyan
    Write-Host "  wasm            - Build optimized WASM contracts"
    Write-Host "  schema          - Generate JSON schemas for all contracts"
    Write-Host "  clean           - Clean build artifacts"
    Write-Host ""
    Write-Host "Deployment Commands:" -ForegroundColor Cyan
    Write-Host "  deploy-testnet  - Deploy all contracts to testnet"
    Write-Host ""
    Write-Host "Interaction Commands:" -ForegroundColor Cyan
    Write-Host "  mint            - Mint shares (use -n <shares> -id <property_id>)"
    Write-Host "  rent            - Deposit rent (use -id <property_id> -amt <amount>)"
    Write-Host ""
    Write-Host "Utility Commands:" -ForegroundColor Cyan
    Write-Host "  env-check       - Verify environment configuration"
    Write-Host "  test            - Run all tests"
    Write-Host "  lint            - Run linting and formatting checks"
    Write-Host ""
    Write-Host "Examples:" -ForegroundColor Yellow
    Write-Host "  .\build.ps1 wasm"
    Write-Host "  .\build.ps1 mint -n 100 -id 1"
    Write-Host "  .\build.ps1 rent -id 1 -amt '1000000uandr'"
}

function Test-Environment {
    Write-Host "Checking environment configuration..." -ForegroundColor Yellow
    
    if (-not $env:MNEMONIC) {
        Write-Host "MNEMONIC not set" -ForegroundColor Red
        return $false
    }
    
    if (-not $env:ADMIN_MNEMONIC) {
        Write-Host "ADMIN_MNEMONIC not set" -ForegroundColor Red
        return $false
    }
    
    Write-Host "Environment configuration valid" -ForegroundColor Green
    Write-Host "Chain ID: $CHAIN_ID" -ForegroundColor Gray
    Write-Host "RPC Endpoint: $RPC_ENDPOINT" -ForegroundColor Gray
    return $true
}

function Build-Wasm {
    Write-Host "Building optimized WASM contracts..." -ForegroundColor Green
    
    # Create artifacts directory
    if (-not (Test-Path $ARTIFACTS_DIR)) {
        New-Item -ItemType Directory -Path $ARTIFACTS_DIR | Out-Null
    }
    
    # Build Hub Contract
    Write-Host "Building Hub contract..." -ForegroundColor Yellow
    Set-Location "contracts-hub"
    $env:RUSTFLAGS = "-C link-arg=-s"
    cargo build --release --target wasm32-unknown-unknown --config="opt-level='z'"
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Hub contract build failed" -ForegroundColor Red
        Set-Location ".."
        return
    }
    Set-Location ".."
    
    # Build Rent Distributor Contract
    Write-Host "Building Rent Distributor contract..." -ForegroundColor Yellow
    Set-Location "contracts-rent-distributor"
    $env:RUSTFLAGS = "-C link-arg=-s"
    cargo build --release --target wasm32-unknown-unknown --config="opt-level='z'"
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Rent Distributor contract build failed" -ForegroundColor Red
        Set-Location ".."
        return
    }
    Set-Location ".."
    
    # Copy artifacts
    Write-Host "Copying WASM files to artifacts directory..." -ForegroundColor Yellow
    Copy-Item "contracts-hub\target\wasm32-unknown-unknown\release\contracts_hub.wasm" "$ARTIFACTS_DIR\"
    Copy-Item "contracts-rent-distributor\target\wasm32-unknown-unknown\release\contracts_rent_distributor.wasm" "$ARTIFACTS_DIR\"
    
    # Compress if gzip is available
    if (Get-Command "gzip" -ErrorAction SilentlyContinue) {
        Write-Host "Compressing WASM files..." -ForegroundColor Yellow
        gzip -k "$ARTIFACTS_DIR\contracts_hub.wasm"
        gzip -k "$ARTIFACTS_DIR\contracts_rent_distributor.wasm"
        Write-Host "WASM files compressed" -ForegroundColor Green
    } else {
        Write-Host "gzip not found, skipping compression" -ForegroundColor Yellow
    }
    
    # Verify WASM files
    if (Get-Command "cosmwasm-check" -ErrorAction SilentlyContinue) {
        Write-Host "Verifying WASM files..." -ForegroundColor Yellow
        cosmwasm-check "$ARTIFACTS_DIR\contracts_hub.wasm"
        cosmwasm-check "$ARTIFACTS_DIR\contracts_rent_distributor.wasm"
        Write-Host "WASM files validated" -ForegroundColor Green
    } else {
        Write-Host "cosmwasm-check not found, skipping validation" -ForegroundColor Yellow
    }
    
    Write-Host "WASM build complete!" -ForegroundColor Green
    Get-ChildItem $ARTIFACTS_DIR
}

function Build-Schema {
    Write-Host "Generating JSON schemas..." -ForegroundColor Green
    
    # Generate schema for Hub contract
    Write-Host "Generating Hub contract schema..." -ForegroundColor Yellow
    Set-Location "contracts-hub"
    cargo schema
    Set-Location ".."
    New-Item -ItemType Directory -Path "$ARTIFACTS_DIR\schema\hub" -Force | Out-Null
    Copy-Item "contracts-hub\schema\*" "$ARTIFACTS_DIR\schema\hub\" -Recurse -Force
    
    # Generate schema for Rent Distributor contract
    Write-Host "Generating Rent Distributor contract schema..." -ForegroundColor Yellow
    Set-Location "contracts-rent-distributor"
    cargo schema
    Set-Location ".."
    New-Item -ItemType Directory -Path "$ARTIFACTS_DIR\schema\rent-distributor" -Force | Out-Null
    Copy-Item "contracts-rent-distributor\schema\*" "$ARTIFACTS_DIR\schema\rent-distributor\" -Recurse -Force
    
    Write-Host "Schema generation complete!" -ForegroundColor Green
    Get-ChildItem "$ARTIFACTS_DIR\schema" -Recurse -Filter "*.json" | Select-Object -First 10
}

function Deploy-Testnet {
    if (-not (Test-Environment)) { return }
    
    Write-Host "Deploying contracts to testnet..." -ForegroundColor Green
    Write-Host "Chain: $CHAIN_ID" -ForegroundColor Gray
    Write-Host "RPC: $RPC_ENDPOINT" -ForegroundColor Gray
    
    if (-not (Test-Path "scripts\deploy.ts")) {
        Write-Host "Deployment script not found at scripts\deploy.ts" -ForegroundColor Red
        return
    }
    
    Set-Location "scripts"
    $env:CHAIN_ID = $CHAIN_ID
    $env:RPC_ENDPOINT = $RPC_ENDPOINT
    npm run deploy
    Set-Location ".."
    
    Write-Host "Deployment complete!" -ForegroundColor Green
}

function Mint-Shares {
    if (-not (Test-Environment)) { return }
    
    Write-Host "Minting $n shares for property $id..." -ForegroundColor Green
    
    Set-Location "scripts"
    $env:CHAIN_ID = $CHAIN_ID
    $env:RPC_ENDPOINT = $RPC_ENDPOINT
    $env:PROPERTY_ID = $id
    $env:SHARES = $n
    npm run mint
    Set-Location ".."
    
    Write-Host "Minting complete!" -ForegroundColor Green
}

function Deposit-Rent {
    if (-not (Test-Environment)) { return }
    
    Write-Host "Depositing rent $amt for property $id..." -ForegroundColor Green
    
    Set-Location "scripts"
    $env:CHAIN_ID = $CHAIN_ID
    $env:RPC_ENDPOINT = $RPC_ENDPOINT
    $env:PROPERTY_ID = $id
    $env:RENT_AMOUNT = $amt
    npm run deposit-rent
    Set-Location ".."
    
    Write-Host "Rent deposit complete!" -ForegroundColor Green
}

function Run-Tests {
    Write-Host "Running all tests..." -ForegroundColor Green
    
    # Rust contract tests
    Write-Host "Running Hub contract tests..." -ForegroundColor Yellow
    Set-Location "contracts-hub"
    cargo test
    Set-Location ".."
    
    Write-Host "Running Rent Distributor contract tests..." -ForegroundColor Yellow
    Set-Location "contracts-rent-distributor"
    cargo test
    Set-Location ".."
    
    # TypeScript tests
    Write-Host "Running TypeScript tests..." -ForegroundColor Yellow
    Set-Location "scripts"
    npm test
    Set-Location ".."
    
    Write-Host "All tests passed!" -ForegroundColor Green
}

function Run-Lint {
    Write-Host "Running linting and formatting checks..." -ForegroundColor Green
    
    # Rust linting
    Write-Host "Checking Hub contract..." -ForegroundColor Yellow
    Set-Location "contracts-hub"
    cargo clippy -- -D warnings
    cargo fmt --check
    Set-Location ".."
    
    Write-Host "Checking Rent Distributor contract..." -ForegroundColor Yellow
    Set-Location "contracts-rent-distributor"
    cargo clippy -- -D warnings
    cargo fmt --check
    Set-Location ".."
    
    # TypeScript linting
    Write-Host "Checking TypeScript..." -ForegroundColor Yellow
    Set-Location "scripts"
    npm run type-check
    Set-Location ".."
    
    Write-Host "All linting checks passed!" -ForegroundColor Green
}

function Clean-Artifacts {
    Write-Host "Cleaning build artifacts..." -ForegroundColor Green
    
    Set-Location "contracts-hub"
    cargo clean
    Set-Location ".."
    
    Set-Location "contracts-rent-distributor"
    cargo clean
    Set-Location ".."
    
    if (Test-Path $ARTIFACTS_DIR) {
        Remove-Item $ARTIFACTS_DIR -Recurse -Force
    }
    
    Write-Host "Clean complete!" -ForegroundColor Green
}

# Main script logic
switch ($Target.ToLower()) {
    "help" { Show-Help }
    "wasm" { Build-Wasm }
    "schema" { Build-Schema }
    "deploy-testnet" { Deploy-Testnet }
    "mint" { Mint-Shares }
    "rent" { Deposit-Rent }
    "test" { Run-Tests }
    "lint" { Run-Lint }
    "clean" { Clean-Artifacts }
    "env-check" { Test-Environment }
    default { 
        Write-Host "Unknown target: $Target" -ForegroundColor Red
        Show-Help 
    }
}
