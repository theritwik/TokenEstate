# Development Build System

## Build Tools

### Unix/Linux/macOS - Makefile
Use the provided `Makefile` for standard build operations:

```bash
# Build optimized WASM contracts
make wasm

# Generate JSON schemas
make schema

# Deploy to testnet
make deploy-testnet

# Mint shares (n=shares, id=property_id)
make mint n=100 id=1

# Deposit rent (id=property_id, amt=amount)
make rent id=1 amt=1000000uandr

# Show all available targets
make help
```

### Windows - PowerShell Script
Use the `build.ps1` PowerShell script for Windows development:

```powershell
# Build optimized WASM contracts
.\build.ps1 wasm

# Generate JSON schemas
.\build.ps1 schema

# Deploy to testnet
.\build.ps1 deploy-testnet

# Mint shares
.\build.ps1 mint -n 100 -id 1

# Deposit rent
.\build.ps1 rent -id 1 -amt "1000000uandr"

# Show all available commands
.\build.ps1 help

# Check environment configuration
.\build.ps1 env-check
```

## Environment Setup

1. Copy the environment template:
   ```bash
   cp .env.example .env
   ```

2. Fill in the required values in `.env`:
   ```bash
   # Blockchain Configuration
   RPC_ENDPOINT=https://rpc.galileo-4.andromedaprotocol.io:443
   REST_ENDPOINT=https://api.galileo-4.andromedaprotocol.io:443
   CHAIN_ID=galileo-4
   DENOM=uandr

   # Wallet Configuration
   MNEMONIC="your test wallet mnemonic here"
   ADMIN_MNEMONIC="your admin wallet mnemonic here"

   # Contract Addresses (filled after deployment)
   HUB_CONTRACT=
   DISTRIBUTOR_CONTRACT=
   # ... other contract addresses
   ```

## CI/CD Pipeline

The project includes GitHub Actions workflows:

- **`wasm-build.yml`**: Builds and validates WASM contracts
- **`lint-test.yml`**: Runs linting, tests, and builds all components
- **`clippy-strict.yml`**: Enforces zero-warning policy with Rust clippy

## Build Artifacts

All build outputs are organized in the `artifacts/` directory:

```
artifacts/
├── contracts_hub.wasm              # Hub contract WASM
├── contracts_hub.wasm.gz           # Compressed version
├── contracts_rent_distributor.wasm # Rent distributor WASM
├── contracts_rent_distributor.wasm.gz
└── schema/                         # JSON schemas
    ├── hub/
    │   ├── instantiate_msg.json
    │   ├── execute_msg.json
    │   └── query_msg.json
    └── rent-distributor/
        ├── instantiate_msg.json
        ├── execute_msg.json
        └── query_msg.json
```

## Development Workflow

1. **Setup Environment**:
   ```bash
   # Copy and configure environment
   cp .env.example .env
   # Edit .env with your values
   
   # Install dependencies
   npm run install:all
   ```

2. **Build Contracts**:
   ```bash
   # Unix/Linux/macOS
   make wasm
   
   # Windows
   .\build.ps1 wasm
   ```

3. **Run Tests**:
   ```bash
   # Unix/Linux/macOS
   make test
   
   # Windows
   .\build.ps1 test
   ```

4. **Deploy to Testnet**:
   ```bash
   # Unix/Linux/macOS
   make deploy-testnet
   
   # Windows
   .\build.ps1 deploy-testnet
   ```

5. **Interact with Contracts**:
   ```bash
   # Mint shares
   make mint n=100 id=1      # Unix/Linux/macOS
   .\build.ps1 mint -n 100 -id 1  # Windows
   
   # Deposit rent
   make rent id=1 amt=1000000uandr      # Unix/Linux/macOS
   .\build.ps1 rent -id 1 -amt "1000000uandr"  # Windows
   ```

## Optimization Settings

The build system uses aggressive optimization settings for production WASM:

- **Optimization Level**: `z` (optimize for size)
- **Link-time Optimization**: Enabled with `-C link-arg=-s`
- **Target**: `wasm32-unknown-unknown`
- **Validation**: `cosmwasm-check` verification
- **Compression**: gzip compression for reduced size

## Prerequisites

- **Rust**: Latest stable + nightly toolchain
- **Node.js**: v18+ for TypeScript scripts
- **cosmwasm-check**: For WASM validation
- **Make**: For Unix/Linux/macOS builds
- **PowerShell**: For Windows builds

Install Rust toolchain:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown
rustup toolchain install nightly
```

Install cosmwasm tools:
```bash
cargo install cosmwasm-check
```
