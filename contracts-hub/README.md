# TokenEstate Contracts Hub

Central property orchestrator for the TokenEstate platform on Andromeda aOS.

## Overview

The contracts-hub serves as the central coordination point for all TokenEstate properties. It manages property creation, tokenization, and orchestrates various Andromeda Decentralized Objects (ADOs) to provide complete fractional real estate ownership functionality.

## Key Features

### Property Management
- **Property Creation**: Instantiate new properties with complete ADO ecosystem
- **Metadata Management**: IPFS-based property documentation and updates
- **Lifecycle Management**: Activate/deactivate properties as needed

### Tokenization
- **Primary Minting**: Mint property share NFTs with payment collection
- **Share Tracking**: Monitor minted vs. total shares across all properties
- **Ownership Validation**: Ensure proper payment for share purchases

### Rent Distribution
- **Rent Deposits**: Accept rent payments from property managers
- **Distribution Coordination**: Trigger proportional distribution to shareholders
- **Yield Tracking**: Monitor total rent collected per property

### Compliance & Security
- **KYC Integration**: Optional allowlist-based access control
- **Authorization**: Role-based permissions (admin, manager)
- **Emergency Controls**: Contract pause functionality

## Architecture

For each property, the hub instantiates and coordinates:

```
Property Creation
        ↓
┌─────────────────┐
│ Contracts Hub   │ ← Central orchestrator
└─────────────────┘
        ↓
┌─────────────────┐
│ CW721 ADO       │ ← NFT tokens for shares
├─────────────────┤
│ Splitter ADO    │ ← Rent distribution
├─────────────────┤
│ Marketplace ADO │ ← Secondary trading
├─────────────────┤
│ Vesting ADO     │ ← Time-locked rewards (optional)
└─────────────────┘
```

## State Management

### Core Structures

- **`Config`**: Contract configuration and admin settings
- **`Property`**: Complete property information including ADO addresses
- **`Modules`**: Andromeda ADO code IDs for instantiation

### Storage Maps

- **`PROPERTIES`**: `Map<u64, Property>` - All property data indexed by ID
- **`KYC_CONFIGS`**: `Map<u64, KycConfig>` - KYC settings per property
- **`NEXT_ID`**: `Item<u64>` - Auto-incrementing property counter

## Message Types

### Instantiation
```rust
InstantiateMsg {
    admin: Addr,
    modules: Option<Modules>, // ADO code IDs
}
```

### Key Execute Messages
```rust
// Create new property with ADO instantiation
CreateProperty {
    name: String,
    location: String,
    ipfs_cid: String,
    total_shares: u64,
    price_per_share: Coin,
    manager: Addr,
    royalty_bps: u16,
    collection_name: String,
    collection_symbol: String,
    enable_vesting: Option<bool>,
}

// Purchase primary shares
MintPrimary {
    property_id: u64,
    quantity: u64,
}

// Deposit rent for distribution
DepositRent {
    property_id: u64,
}

// Trigger rent distribution
DistributeRent {
    property_id: u64,
}
```

### Query Operations
```rust
// Get property details
GetProperty { property_id: u64 }

// List all properties with pagination
ListProperties { start_after: Option<u64>, limit: Option<u32> }

// Check user's share ownership
MyShares { property_id: u64, owner: Addr }

// Calculate projected rent payout
ProjectedPayout { property_id: u64, amount: Coin }

// Platform statistics
GetPlatformStats {}
```

## Usage Examples

### 1. Property Creation
```rust
let msg = ExecuteMsg::CreateProperty {
    name: "Downtown Office Complex".to_string(),
    location: "123 Main St, New York, NY".to_string(),
    ipfs_cid: "QmPropertyMetadata123".to_string(),
    total_shares: 10000,
    price_per_share: coin(1000, "uandr"),
    manager: Addr::unchecked("andr1manager"),
    royalty_bps: 250, // 2.5%
    collection_name: "Downtown Office Shares".to_string(),
    collection_symbol: "DOS".to_string(),
    enable_vesting: Some(false),
};
```

### 2. Share Purchase
```rust
let msg = ExecuteMsg::MintPrimary {
    property_id: 1,
    quantity: 100, // Buy 100 shares
};
// Must send 100,000 uandr (100 shares * 1000 uandr each)
```

### 3. Rent Management
```rust
// Deposit rent (manager only)
let deposit_msg = ExecuteMsg::DepositRent {
    property_id: 1,
};
// Must send rent amount in info.funds

// Trigger distribution (admin/manager)
let distribute_msg = ExecuteMsg::DistributeRent {
    property_id: 1,
};
```

## Security Features

### Authorization Levels
- **Admin**: Create properties, manage contract settings, emergency controls
- **Property Manager**: Deposit rent, update metadata, manage property settings
- **Users**: Purchase shares, query information

### Validation
- Input validation on all parameters
- Payment verification for share purchases
- Share availability checks before minting
- Royalty basis points limits (max 10%)

### Emergency Controls
- Contract pause functionality
- Admin transfer capabilities
- Property activation/deactivation

## Gas Optimization

- **No Owner Iteration**: Delegates share enumeration to distributor contract
- **Efficient Storage**: Minimal state updates during operations
- **Batch Operations**: Single transaction for ADO instantiation
- **Query Optimization**: Paginated responses for large datasets

## Integration Points

### With Other Contracts
- **contracts-rent-distributor**: For actual rent distribution logic
- **Andromeda ADOs**: CW721, Splitter, Marketplace, Vesting contracts
- **KYC Providers**: Optional allowlist contract integration

### External Services
- **IPFS**: Property metadata and document storage
- **Oracles**: Property valuation updates (future)
- **Payment Processors**: Fiat on/off ramps (future)

## Testing

### Unit Tests
```bash
cargo test -p contracts-hub
```

### Integration Tests
```bash
cargo test -p contracts-hub --test integration
```

### Schema Generation
```bash
cargo run --example schema
```

## Deployment

### Testnet
```bash
# Build optimized contract
cargo build --release --target wasm32-unknown-unknown

# Deploy with instantiation
# (See deployment scripts in /scripts directory)
```

### Configuration
```rust
// Example module configuration
let modules = Modules {
    cw721_code_id: 123,      // NFT contract code
    splitter_code_id: 456,   // Distribution contract code  
    marketplace_code_id: 789, // Trading contract code
    vesting_code_id: Some(101), // Optional vesting code
    kernel_address: Addr::unchecked("andr1kernel..."),
};
```

## Error Handling

The contract uses the unified error system from `contracts-utils`:

- **PropertyNotFound**: Querying nonexistent properties
- **Unauthorized**: Permission violations
- **InsufficientFunds**: Incorrect payment amounts
- **InvalidShareAmount**: Attempting to mint more shares than available
- **ContractPaused**: Operations during emergency pause

## Future Enhancements

- **Oracle Integration**: Automated property valuation updates
- **Governance**: DAO-based property management decisions
- **Insurance**: Property insurance claim integration
- **Cross-Chain**: Multi-chain property tokenization
- **Regulatory**: Enhanced compliance frameworks

## License

MIT License - see [LICENSE](../LICENSE) file for details.
