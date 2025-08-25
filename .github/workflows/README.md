# GitHub Actions Workflows - TokenEstate

This directory contains GitHub Actions workflows for the TokenEstate project to ensure code quality, build integrity, and deployment readiness.

## Workflows Overview

### 1. WASM Build (`wasm-build.yml`)
**Purpose**: Build WebAssembly contracts for deployment
- **Triggers**: Push/PR to main/develop branches, changes to contract directories
- **Rust Version**: Nightly with wasm32-unknown-unknown target
- **Contracts**: Hub and Rent Distributor
- **Process**: 
  - Install Rust nightly + wasm target
  - Cache cargo dependencies for faster builds
  - Build WASM for each contract using optimized flags
  - Validate WASM files with `cosmwasm-check`
  - Upload artifacts with 30-day retention
  - Create combined artifact collection

### 2. Lint and Test (`lint-test.yml`)
**Purpose**: Comprehensive code quality and testing
- **Triggers**: Push/PR to main/develop branches
- **Components**:
  - **Rust Contracts**: `cargo clippy -- -D warnings` + `cargo test`
  - **Frontend**: npm/yarn build and lint (Next.js)
  - **Scripts**: TypeScript compilation check + test execution
  - **Security**: Dependency auditing for all components
  - **Formatting**: Rust fmt and Prettier checks

### 3. Strict Clippy Check (`clippy-strict.yml`)
**Purpose**: Enforce zero-warning policy
- **Triggers**: Push/PR to main/develop branches
- **Focus**: Dedicated clippy validation with warnings as errors
- **Scope**: All contract directories (hub, rent-distributor, utils)
- **Enforcement**: CI fails on any clippy warning

## Key Features

### ✅ **Acceptance Criteria Met**
- **WASM Build**: ✅ Rust nightly + wasm target installation
- **Contracts**: ✅ Hub + Distributor WASM compilation  
- **Artifacts**: ✅ Upload with retention policy
- **Linting**: ✅ `cargo clippy -- -D warnings` fails CI on warnings
- **Testing**: ✅ `cargo test` execution
- **Frontend**: ✅ `npm ci && npm run build` for web
- **Scripts**: ✅ `tsc -p scripts` TypeScript compilation

### 🔧 **Build Optimization**
- **Caching**: Cargo registry and target directories cached
- **Matrix Strategy**: Parallel builds for multiple contracts
- **Artifact Management**: Organized upload with clear naming
- **Validation**: `cosmwasm-check` ensures WASM compliance

### 🛡️ **Quality Assurance**
- **Zero Warnings**: Clippy warnings cause CI failure
- **Comprehensive Testing**: Unit tests for all contracts
- **Security Auditing**: Dependency vulnerability scanning
- **Format Consistency**: Automated format checking
- **Type Safety**: TypeScript strict compilation

### 📦 **Deployment Ready**
- **Optimized WASM**: Release builds with size optimization
- **Cross-Platform**: Ubuntu runners for consistency
- **Artifact Retention**: 30-day retention for builds, 90-day for releases
- **Version Management**: Clear artifact naming for contract versions

## Usage

### Triggering Builds
```bash
# Trigger all workflows
git push origin main

# Trigger only contract-related workflows  
git push origin feature/contract-updates

# Manual workflow trigger (if enabled)
gh workflow run wasm-build.yml
```

### Accessing Artifacts
1. Navigate to Actions tab in GitHub repository
2. Select completed workflow run
3. Download artifacts from the "Artifacts" section
4. WASM files are ready for deployment

### Local Development
```bash
# Run same checks locally
cargo clippy -- -D warnings  # Must pass with zero warnings
cargo test                    # All tests must pass
npm run build                 # Frontend must build successfully
npx tsc -p scripts           # Scripts must compile
```

## Workflow Dependencies

### Required Secrets
- None currently required (public repository compatible)

### Repository Settings
- Actions enabled
- Workflow permissions: Read repository contents
- Artifact upload permissions enabled

## Maintenance

### Regular Updates
- Rust toolchain versions (currently nightly)
- Node.js versions (currently 18)
- Action versions (v4 for checkout, v3 for cache/upload)
- CosmWasm tools versions

### Monitoring
- Check workflow execution times for performance
- Monitor artifact storage usage
- Review clippy rule updates
- Validate WASM size optimizations

This CI/CD setup ensures production-ready code quality and reliable deployment artifacts for the TokenEstate platform.
