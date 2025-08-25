# TokenEstate Scripts

TypeScript scripts for deploying and interacting with the TokenEstate platform on Andromeda Protocol.

## Setup

1. **Install dependencies:**
   ```bash
   npm install
   ```

2. **Configure environment:**
   ```bash
   cp .env.example .env
   # Edit .env with your configuration
   ```

3. **Compile TypeScript (optional):**
   ```bash
   npm run build
   ```

## Scripts Overview

### 🚀 `deploy.ts`
Upload WASM files and instantiate core contracts.

```bash
# Dry run (no transactions)
npm run deploy:dry
# or
ts-node deploy.ts dry-run

# Actual deployment
npm run deploy
# or
ts-node deploy.ts --wasm-dir=../target/wasm32-unknown-unknown/release
```

**Features:**
- ✅ Uploads contracts-hub and contracts-rent-distributor WASM files
- ✅ Instantiates both contracts with proper configuration
- ✅ Saves addresses to `.env.local` and `addresses.json`
- ✅ Dry-run mode for testing
- ✅ Comprehensive transaction logging

### 🏗️ `createProperty.ts`
Create a new tokenized property with ADO instantiation.

```bash
ts-node createProperty.ts \
  --name="Sunset Villa" \
  --location="Miami, FL" \
  --cid="QmSunsetVilla123" \
  --total-shares=1000 \
  --price-amount=100000 \
  --price-denom=uusd \
  --royalty-bps=250 \
  --enable-vesting
```

**Features:**
- ✅ Instantiates CW721, Marketplace, and Splitter ADOs
- ✅ Registers property with the hub contract
- ✅ Optional vesting contract integration
- ✅ Comprehensive validation and error handling
- ✅ Address tracking in `addresses.json`

### 🪙 `primaryMint.ts`
Mint primary shares for investors.

```bash
ts-node primaryMint.ts \
  --property-id=1 \
  --quantity=10 \
  --buyer=andr1buyer... \
  --details
```

**Features:**
- ✅ Validates property availability and pricing
- ✅ Executes primary minting with payment
- ✅ Verifies NFT balance changes
- ✅ Detailed NFT information display
- ✅ Transaction tracking and validation

### 💰 `depositRent.ts`
Deposit rent and trigger distribution to shareholders.

```bash
ts-node depositRent.ts \
  --property-id=1 \
  --amount=1000000 \
  --denom=uusd \
  --depositor=andr1manager...
```

**Features:**
- ✅ Validates property and authorization
- ✅ Estimates distribution amounts
- ✅ Deposits rent to hub contract
- ✅ Triggers automatic distribution
- ✅ Comprehensive reporting and verification

### 🏪 `marketplace.ts`
List, delist, and purchase NFTs on the marketplace.

```bash
# List an NFT
ts-node marketplace.ts list \
  --property-id=1 \
  --token-id="1_0" \
  --price-amount=500000 \
  --price-denom=uusd \
  --expires-at=12345

# Delist an NFT
ts-node marketplace.ts delist \
  --property-id=1 \
  --token-id="1_0"

# Purchase an NFT
ts-node marketplace.ts buy \
  --property-id=1 \
  --token-id="1_0" \
  --buyer=andr1buyer...
```

**Features:**
- ✅ Complete marketplace lifecycle management
- ✅ Ownership and authorization verification
- ✅ Automatic listing validation
- ✅ Transfer verification and confirmation
- ✅ Comprehensive error handling

## Configuration Files

### Environment Variables (`.env`)
```bash
# Blockchain connection
RPC_URL=https://rpc.andromeda-testnet.andromeda.pro:443
REST_URL=https://rest.andromeda-testnet.andromeda.pro:443
CHAIN_ID=andromeda-testnet-1
MNEMONIC="your mnemonic here"

# ADO Code IDs
CW721_CODE_ID=15
MARKETPLACE_CODE_ID=20
SPLITTER_CODE_ID=25
VESTING_CODE_ID=30
KERNEL_ADDRESS=andr1kernel...
```

### Deployed Addresses (`.env.local`)
```bash
# Automatically populated by deploy.ts
HUB_CODE_ID=101
DISTRIBUTOR_CODE_ID=102
HUB_ADDRESS=andr1hub...
DISTRIBUTOR_ADDRESS=andr1distributor...
```

### Address Book (`addresses.json`)
```json
{
  "hub": "andr1hub...",
  "distributor": "andr1distributor...",
  "properties": {
    "property_1": {
      "id": 1,
      "name": "Sunset Villa",
      "nftAddress": "andr1nft...",
      "marketplaceAddress": "andr1marketplace...",
      "splitterAddress": "andr1splitter..."
    }
  },
  "transactions": [...]
}
```

## Usage Examples

### Complete Property Lifecycle

1. **Deploy core contracts:**
   ```bash
   ts-node deploy.ts
   ```

2. **Create a property:**
   ```bash
   ts-node createProperty.ts \
     --name="Luxury Condo" \
     --location="New York, NY" \
     --cid="QmLuxuryCondo" \
     --total-shares=500 \
     --price-amount=200000 \
     --price-denom=uusd
   ```

3. **Mint shares for investors:**
   ```bash
   ts-node primaryMint.ts --property-id=1 --quantity=25
   ```

4. **List shares on marketplace:**
   ```bash
   ts-node marketplace.ts list \
     --property-id=1 \
     --token-id="1_5" \
     --price-amount=220000
   ```

5. **Deposit and distribute rent:**
   ```bash
   ts-node depositRent.ts \
     --property-id=1 \
     --amount=5000000 \
     --denom=uusd
   ```

### Batch Operations

You can chain operations using shell scripts:

```bash
#!/bin/bash
# create-and-mint.sh

# Create property
ts-node createProperty.ts \
  --name="$1" \
  --location="$2" \
  --cid="$3" \
  --total-shares=1000 \
  --price-amount=100000 \
  --price-denom=uusd

# Mint initial shares
ts-node primaryMint.ts \
  --property-id=1 \
  --quantity=100
```

## Type Safety

All scripts are fully typed with TypeScript:

- ✅ **No `any` types** - Comprehensive type definitions
- ✅ **Interface validation** - All function parameters typed
- ✅ **Compile-time checks** - Catches errors before runtime
- ✅ **IDE support** - Full IntelliSense and auto-completion

### Type Checking

```bash
# Check types without compilation
npm run type-check

# Compile with type checking
npm run build
```

## Error Handling

All scripts include comprehensive error handling:

- **Pre-flight validation** - Check requirements before execution
- **Transaction verification** - Confirm successful execution
- **Detailed error messages** - Clear failure explanations
- **Graceful degradation** - Partial success handling

## Development

### Adding New Scripts

1. Create new TypeScript file in `/scripts`
2. Import shared utilities from `./env` and `./utils`
3. Follow existing patterns for CLI argument parsing
4. Add comprehensive error handling and validation
5. Update `package.json` scripts if needed

### Testing

```bash
# Dry run deployments
ts-node deploy.ts dry-run

# Use testnet for development
# Update RPC_URL and CHAIN_ID in .env
```

## Troubleshooting

### Common Issues

1. **"Cannot find module" errors:**
   ```bash
   npm install
   ```

2. **"MNEMONIC not found" errors:**
   ```bash
   cp .env.example .env
   # Edit .env with your mnemonic
   ```

3. **"Property not found" errors:**
   - Run `deploy.ts` first
   - Check `addresses.json` for property entries

4. **Transaction failures:**
   - Check gas prices and balances
   - Verify contract addresses in environment
   - Ensure proper authorization (admin/manager roles)

### Debug Mode

Set `DEBUG=true` in environment for verbose logging:

```bash
DEBUG=true ts-node deploy.ts
```

## Security Notes

- **Never commit `.env` files** - Contains sensitive mnemonics
- **Use testnet for development** - Avoid mainnet until ready
- **Validate all addresses** - Check contract deployments
- **Monitor gas usage** - Set appropriate limits

## License

MIT License - see LICENSE file for details.
