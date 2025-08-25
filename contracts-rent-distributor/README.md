# TokenEstate Rent Distributor Contract

A CosmWasm smart contract for distributing rental income to property share NFT holders in the TokenEstate platform.

## Overview

The rent distributor contract handles the automated distribution of rental income to NFT holders based on their ownership percentage. It queries the CW721 contract to determine token ownership, calculates proportional payouts, and distributes funds while handling dust amounts and minimum payout thresholds.

## Features

### Core Functionality
- **Automated Distribution**: Distributes rent to all NFT holders proportionally
- **Dust Handling**: Filters out payments below minimum threshold to avoid dust
- **Deterministic Snapshots**: Creates reproducible distribution records
- **Gas Optimization**: Uses pagination to handle large numbers of tokens efficiently
- **Authorization**: Only the hub contract can initiate distributions

### Key Components
- **Read-only Config**: Hub address, CW721 address, optional splitter, minimum payout
- **Distribution Engine**: Queries tokens, aggregates ownership, calculates payouts
- **Event Emission**: Records distribution events with comprehensive metadata
- **Query Interface**: Preview distributions, view history, check configuration

## Contract Interface

### Instantiate Message
```rust
pub struct InstantiateMsg {
    pub hub_addr: String,           // Hub contract address
    pub cw721_addr: String,         // Property shares NFT contract
    pub splitter_addr: Option<String>, // Optional weighted splitter ADO
    pub min_payout_amount: Uint128, // Minimum payout to avoid dust
}
```

### Execute Messages

#### Distribute Rent
```rust
ExecuteMsg::Distribute {
    property_id: u64,    // Property to distribute rent for
    total: Coin,         // Total amount to distribute
}
```

**Process:**
1. Query CW721 for all tokens with pagination
2. Filter tokens belonging to the specified property
3. Aggregate ownership by address (owner → share_count)
4. Calculate proportional payouts
5. Filter out amounts below minimum threshold
6. Execute bank transfers to qualified recipients
7. Record distribution snapshot with metadata

#### Update Configuration
```rust
ExecuteMsg::UpdateConfig {
    hub_addr: Option<String>,
    cw721_addr: Option<String>,
    splitter_addr: Option<String>,
    min_payout_amount: Option<Uint128>,
}
```

### Query Messages

#### Configuration
```rust
QueryMsg::Config {} -> ConfigResponse
```

#### Distribution Preview
```rust
QueryMsg::DistributionPreview {
    property_id: u64,
    total: Coin,
} -> DistributionPreviewResponse
```

Calculates distribution amounts without executing the transaction.

#### Distribution History
```rust
QueryMsg::DistributionHistory {
    property_id: Option<u64>,
    start_after: Option<u64>,
    limit: Option<u32>,
} -> DistributionHistoryResponse
```

#### Total Distributed
```rust
QueryMsg::TotalDistributed {} -> TotalDistributedResponse
```

## Token ID Format

The contract expects property share tokens to follow this naming convention:
```
property_{property_id}_{share_id}
```

Example: `property_1_001`, `property_1_002`, etc.

## Distribution Algorithm

1. **Token Discovery**: Paginate through all tokens in the CW721 contract
2. **Property Filtering**: Include only tokens matching `property_{property_id}_*`
3. **Ownership Aggregation**: Count shares per owner address
4. **Proportional Calculation**: `payout = total_amount * (owner_shares / total_shares)`
5. **Minimum Filtering**: Exclude payouts below `min_payout_amount`
6. **Deterministic Ordering**: Sort recipients by address for consistent results

## Security Features

- **Authorization Control**: Only hub contract can distribute rent
- **Input Validation**: Validates all message parameters
- **Balance Verification**: Ensures contract has sufficient funds before distribution
- **Dust Prevention**: Minimum payout threshold prevents micro-transactions
- **Event Transparency**: Comprehensive event emission for auditability

## Gas Optimization

- **Pagination**: Processes tokens in batches to avoid gas limit issues
- **Efficient Storage**: Minimal state storage with optimized data structures
- **Batch Operations**: Single query per token ownership check
- **Filtered Execution**: Only processes qualifying recipients

## Testing

The contract includes comprehensive integration tests covering:

### Core Scenarios
- **Standard Distribution**: 10 NFTs across 3 owners (30%/40%/30% split)
- **Dust Filtering**: High minimum threshold filtering out small payouts
- **Zero Balance Handling**: Error cases with no tokens or insufficient funds
- **Authorization**: Unauthorized distribution attempts

### Test Data
```rust
// Example test: 300,000 ucoin distributed to 10 NFTs
// Owner1: 3 shares → 90,000 ucoin (30%)
// Owner2: 4 shares → 120,000 ucoin (40%)  
// Owner3: 3 shares → 90,000 ucoin (30%)
```

### Running Tests
```bash
cargo test -p contracts-rent-distributor
cargo test -p contracts-rent-distributor --test integration
```

## Integration with TokenEstate Platform

### Hub Contract Integration
- Hub contract calls `ExecuteMsg::Distribute` after receiving rent payments
- Hub manages property registration and rent collection
- Hub provides authorization for distribution operations

### CW721 Integration
- Queries token ownership using standard CW721 interface
- Supports any CW721-compatible NFT contract
- Handles pagination for large token collections

### Event System
- Emits `event_rent_distributed` using contracts-utils
- Provides detailed distribution metadata
- Enables off-chain tracking and analytics

## Deployment Configuration

### Mainnet Parameters
```rust
InstantiateMsg {
    hub_addr: "terra1...",           // Production hub contract
    cw721_addr: "terra1...",         // Production NFT contract
    splitter_addr: None,             // Direct distribution
    min_payout_amount: Uint128::new(1000), // 0.001 LUNA minimum
}
```

### Testnet Parameters
```rust
InstantiateMsg {
    hub_addr: "terra1...",           // Testnet hub contract
    cw721_addr: "terra1...",         // Testnet NFT contract
    splitter_addr: None,             // Direct distribution
    min_payout_amount: Uint128::new(1), // Minimal threshold for testing
}
```

## Error Handling

The contract provides detailed error messages for common scenarios:

- `"No token holders found for property"` - Property has no issued tokens
- `"Insufficient contract balance"` - Contract lacks funds for distribution
- `"Only hub contract can distribute rent"` - Unauthorized distribution attempt
- `"min_payout_amount must be greater than 0"` - Invalid configuration

## Future Enhancements

### Weighted Splitter Integration
The contract supports optional integration with Andromeda's Weighted Splitter ADO:

```rust
// Option B: Splitter-based distribution
ExecuteMsg::UpdateRecipients { weights }
ExecuteMsg::Distribute { total }
```

### Advanced Features
- Multi-token distributions
- Scheduled distributions
- Yield farming integration
- Cross-chain distribution support

## License

MIT License - see LICENSE file for details.
