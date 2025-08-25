# TokenEstate Makefile
# Comprehensive build, deployment, and interaction targets

# Default values (can be overridden by environment variables or command line)
CHAIN_ID ?= galileo-4
RPC_ENDPOINT ?= https://rpc.galileo-4.andromedaprotocol.io:443
REST_ENDPOINT ?= https://rest.galileo-4.andromedaprotocol.io:443
DENOM ?= uandr

# Contract directories
HUB_DIR := contracts-hub
DISTRIBUTOR_DIR := contracts-rent-distributor
ARTIFACTS_DIR := artifacts

# Optimization settings
RUSTFLAGS := '-C link-arg=-s'
OPT_LEVEL := z

# Default target
.PHONY: help
help:
	@echo "TokenEstate Makefile Commands:"
	@echo ""
	@echo "Build Commands:"
	@echo "  make wasm           - Build optimized WASM contracts"
	@echo "  make schema         - Generate JSON schemas for all contracts"
	@echo "  make clean          - Clean build artifacts"
	@echo ""
	@echo "Deployment Commands:"
	@echo "  make deploy-testnet - Deploy all contracts to testnet"
	@echo ""
	@echo "Interaction Commands:"
	@echo "  make mint n=1 id=1              - Mint shares (n=shares, id=property_id)"
	@echo "  make rent id=1 amt=1000000denom - Deposit rent (id=property_id, amt=amount)"
	@echo ""
	@echo "Utility Commands:"
	@echo "  make env-check      - Verify environment configuration"
	@echo "  make test           - Run all tests"
	@echo "  make lint           - Run linting and formatting checks"

# Environment validation
.PHONY: env-check
env-check:
	@echo "Checking environment configuration..."
	@if [ -z "$(MNEMONIC)" ]; then echo "❌ MNEMONIC not set"; exit 1; fi
	@if [ -z "$(ADMIN_MNEMONIC)" ]; then echo "❌ ADMIN_MNEMONIC not set"; exit 1; fi
	@echo "✅ Environment configuration valid"
	@echo "Chain ID: $(CHAIN_ID)"
	@echo "RPC Endpoint: $(RPC_ENDPOINT)"
	@echo "REST Endpoint: $(REST_ENDPOINT)"

# Create artifacts directory
$(ARTIFACTS_DIR):
	@mkdir -p $(ARTIFACTS_DIR)

# Build optimized WASM contracts
.PHONY: wasm
wasm: $(ARTIFACTS_DIR)
	@echo "🔨 Building optimized WASM contracts..."
	@echo "Optimization level: $(OPT_LEVEL)"
	
	# Build Hub Contract
	@echo "Building Hub contract..."
	cd $(HUB_DIR) && \
	RUSTFLAGS=$(RUSTFLAGS) cargo build --release --target wasm32-unknown-unknown --config="opt-level='$(OPT_LEVEL)'"
	
	# Build Rent Distributor Contract
	@echo "Building Rent Distributor contract..."
	cd $(DISTRIBUTOR_DIR) && \
	RUSTFLAGS=$(RUSTFLAGS) cargo build --release --target wasm32-unknown-unknown --config="opt-level='$(OPT_LEVEL)'"
	
	# Copy artifacts to artifacts directory
	@echo "Copying WASM files to artifacts directory..."
	cp $(HUB_DIR)/target/wasm32-unknown-unknown/release/contracts_hub.wasm $(ARTIFACTS_DIR)/
	cp $(DISTRIBUTOR_DIR)/target/wasm32-unknown-unknown/release/contracts_rent_distributor.wasm $(ARTIFACTS_DIR)/
	
	# Strip and compress
	@echo "Optimizing WASM files..."
	@if command -v wasm-strip >/dev/null 2>&1; then \
		wasm-strip $(ARTIFACTS_DIR)/contracts_hub.wasm; \
		wasm-strip $(ARTIFACTS_DIR)/contracts_rent_distributor.wasm; \
		echo "✅ WASM files stripped"; \
	else \
		echo "⚠️  wasm-strip not found, skipping strip optimization"; \
	fi
	
	@if command -v gzip >/dev/null 2>&1; then \
		gzip -k $(ARTIFACTS_DIR)/contracts_hub.wasm; \
		gzip -k $(ARTIFACTS_DIR)/contracts_rent_distributor.wasm; \
		echo "✅ WASM files compressed"; \
	fi
	
	# Verify WASM files
	@echo "Verifying WASM files..."
	@if command -v cosmwasm-check >/dev/null 2>&1; then \
		cosmwasm-check $(ARTIFACTS_DIR)/contracts_hub.wasm; \
		cosmwasm-check $(ARTIFACTS_DIR)/contracts_rent_distributor.wasm; \
		echo "✅ WASM files validated"; \
	else \
		echo "⚠️  cosmwasm-check not found, skipping validation"; \
	fi
	
	@echo "📦 WASM build complete!"
	@ls -la $(ARTIFACTS_DIR)/

# Generate JSON schemas
.PHONY: schema
schema:
	@echo "📋 Generating JSON schemas..."
	
	# Generate schema for Hub contract
	@echo "Generating Hub contract schema..."
	cd $(HUB_DIR) && cargo schema
	@mkdir -p $(ARTIFACTS_DIR)/schema/hub
	cp -r $(HUB_DIR)/schema/* $(ARTIFACTS_DIR)/schema/hub/
	
	# Generate schema for Rent Distributor contract
	@echo "Generating Rent Distributor contract schema..."
	cd $(DISTRIBUTOR_DIR) && cargo schema
	@mkdir -p $(ARTIFACTS_DIR)/schema/rent-distributor
	cp -r $(DISTRIBUTOR_DIR)/schema/* $(ARTIFACTS_DIR)/schema/rent-distributor/
	
	@echo "✅ Schema generation complete!"
	@find $(ARTIFACTS_DIR)/schema -name "*.json" | head -10

# Deploy contracts to testnet
.PHONY: deploy-testnet
deploy-testnet: env-check wasm
	@echo "🚀 Deploying contracts to testnet..."
	@echo "Chain: $(CHAIN_ID)"
	@echo "RPC: $(RPC_ENDPOINT)"
	
	# Ensure deployment scripts exist
	@if [ ! -f "scripts/deploy.ts" ]; then \
		echo "❌ Deployment script not found at scripts/deploy.ts"; \
		exit 1; \
	fi
	
	# Run deployment script
	cd scripts && \
	CHAIN_ID=$(CHAIN_ID) \
	RPC_ENDPOINT=$(RPC_ENDPOINT) \
	MNEMONIC="$(MNEMONIC)" \
	ADMIN_MNEMONIC="$(ADMIN_MNEMONIC)" \
	npm run deploy
	
	@echo "✅ Deployment complete!"

# Mint shares for a property
.PHONY: mint
mint: env-check
	@if [ -z "$(n)" ]; then echo "❌ Usage: make mint n=<shares> id=<property_id>"; exit 1; fi
	@if [ -z "$(id)" ]; then echo "❌ Usage: make mint n=<shares> id=<property_id>"; exit 1; fi
	@echo "🪙 Minting $(n) shares for property $(id)..."
	
	cd scripts && \
	CHAIN_ID=$(CHAIN_ID) \
	RPC_ENDPOINT=$(RPC_ENDPOINT) \
	MNEMONIC="$(MNEMONIC)" \
	PROPERTY_ID=$(id) \
	SHARES=$(n) \
	npm run mint
	
	@echo "✅ Minting complete!"

# Deposit rent for a property
.PHONY: rent
rent: env-check
	@if [ -z "$(amt)" ]; then echo "❌ Usage: make rent id=<property_id> amt=<amount>"; exit 1; fi
	@if [ -z "$(id)" ]; then echo "❌ Usage: make rent id=<property_id> amt=<amount>"; exit 1; fi
	@echo "💰 Depositing rent $(amt) for property $(id)..."
	
	cd scripts && \
	CHAIN_ID=$(CHAIN_ID) \
	RPC_ENDPOINT=$(RPC_ENDPOINT) \
	MNEMONIC="$(MNEMONIC)" \
	PROPERTY_ID=$(id) \
	RENT_AMOUNT=$(amt) \
	npm run deposit-rent
	
	@echo "✅ Rent deposit complete!"

# Run all tests
.PHONY: test
test:
	@echo "🧪 Running all tests..."
	
	# Rust contract tests
	@echo "Running Hub contract tests..."
	cd $(HUB_DIR) && cargo test
	
	@echo "Running Rent Distributor contract tests..."
	cd $(DISTRIBUTOR_DIR) && cargo test
	
	# TypeScript tests
	@echo "Running TypeScript tests..."
	cd scripts && npm test
	
	@echo "✅ All tests passed!"

# Linting and formatting
.PHONY: lint
lint:
	@echo "🔍 Running linting and formatting checks..."
	
	# Rust linting
	@echo "Checking Hub contract..."
	cd $(HUB_DIR) && cargo clippy -- -D warnings
	cd $(HUB_DIR) && cargo fmt --check
	
	@echo "Checking Rent Distributor contract..."
	cd $(DISTRIBUTOR_DIR) && cargo clippy -- -D warnings
	cd $(DISTRIBUTOR_DIR) && cargo fmt --check
	
	# TypeScript linting
	@echo "Checking TypeScript..."
	cd scripts && npm run type-check
	
	@echo "✅ All linting checks passed!"

# Format all code
.PHONY: format
format:
	@echo "🎨 Formatting all code..."
	
	# Format Rust code
	cd $(HUB_DIR) && cargo fmt
	cd $(DISTRIBUTOR_DIR) && cargo fmt
	
	# Format TypeScript code (if prettier is available)
	@if [ -f "scripts/package.json" ] && grep -q "prettier" scripts/package.json; then \
		cd scripts && npx prettier --write .; \
	fi
	
	@echo "✅ Code formatting complete!"

# Clean build artifacts
.PHONY: clean
clean:
	@echo "🧹 Cleaning build artifacts..."
	cd $(HUB_DIR) && cargo clean
	cd $(DISTRIBUTOR_DIR) && cargo clean
	rm -rf $(ARTIFACTS_DIR)
	@echo "✅ Clean complete!"

# Development setup
.PHONY: setup
setup:
	@echo "⚙️  Setting up development environment..."
	
	# Install Rust targets
	rustup target add wasm32-unknown-unknown
	
	# Install required tools
	@if ! command -v cosmwasm-check >/dev/null 2>&1; then \
		echo "Installing cosmwasm-check..."; \
		cargo install cosmwasm-check; \
	fi
	
	# Install Node.js dependencies
	@if [ -f "scripts/package.json" ]; then \
		echo "Installing TypeScript dependencies..."; \
		cd scripts && npm install; \
	fi
	
	@if [ -f "frontend/package.json" ]; then \
		echo "Installing frontend dependencies..."; \
		cd frontend && npm install; \
	fi
	
	@echo "✅ Development environment setup complete!"

# Quick development build (no optimization)
.PHONY: wasm-dev
wasm-dev: $(ARTIFACTS_DIR)
	@echo "🔨 Building development WASM contracts..."
	
	cd $(HUB_DIR) && cargo build --target wasm32-unknown-unknown
	cd $(DISTRIBUTOR_DIR) && cargo build --target wasm32-unknown-unknown
	
	cp $(HUB_DIR)/target/wasm32-unknown-unknown/debug/contracts_hub.wasm $(ARTIFACTS_DIR)/contracts_hub_dev.wasm
	cp $(DISTRIBUTOR_DIR)/target/wasm32-unknown-unknown/debug/contracts_rent_distributor.wasm $(ARTIFACTS_DIR)/contracts_rent_distributor_dev.wasm
	
	@echo "✅ Development WASM build complete!"

# Create property (helper target)
.PHONY: create-property
create-property: env-check
	@echo "🏢 Creating new property..."
	@if [ -z "$(name)" ]; then echo "❌ Usage: make create-property name='Property Name' shares=1000"; exit 1; fi
	@if [ -z "$(shares)" ]; then echo "❌ Usage: make create-property name='Property Name' shares=1000"; exit 1; fi
	
	cd scripts && \
	CHAIN_ID=$(CHAIN_ID) \
	RPC_ENDPOINT=$(RPC_ENDPOINT) \
	MNEMONIC="$(ADMIN_MNEMONIC)" \
	PROPERTY_NAME="$(name)" \
	TOTAL_SHARES=$(shares) \
	npm run create-property
	
	@echo "✅ Property creation complete!"

# Query property information
.PHONY: query-property
query-property:
	@if [ -z "$(id)" ]; then echo "❌ Usage: make query-property id=<property_id>"; exit 1; fi
	@echo "🔍 Querying property $(id)..."
	
	cd scripts && \
	CHAIN_ID=$(CHAIN_ID) \
	RPC_ENDPOINT=$(RPC_ENDPOINT) \
	PROPERTY_ID=$(id) \
	npm run query

# Show contract addresses
.PHONY: addresses
addresses:
	@echo "📍 Contract Addresses:"
	@if [ -n "$(HUB_CONTRACT)" ]; then echo "Hub Contract: $(HUB_CONTRACT)"; fi
	@if [ -n "$(DISTRIBUTOR_CONTRACT)" ]; then echo "Distributor Contract: $(DISTRIBUTOR_CONTRACT)"; fi
	@if [ -n "$(MARKETPLACE_CONTRACT)" ]; then echo "Marketplace Contract: $(MARKETPLACE_CONTRACT)"; fi
	@if [ -n "$(ALLOWLIST_CONTRACT)" ]; then echo "Allowlist Contract: $(ALLOWLIST_CONTRACT)"; fi
	@if [ -n "$(KYC_CONTRACT)" ]; then echo "KYC Contract: $(KYC_CONTRACT)"; fi

# Include environment variables from .env if it exists
-include .env
