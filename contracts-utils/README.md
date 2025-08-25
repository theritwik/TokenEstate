# TokenEstate Contracts Utils

Shared utilities and types for TokenEstate smart contracts on Andromeda aOS.

## Overview

This crate provides common functionality used across all TokenEstate smart contracts, including:

- **Shared Types**: `PropertyId`, `BasisPoints`, `CoinLike` for consistent data structures
- **Event Helpers**: Standardized event emission functions
- **Error Handling**: Unified `ContractError` type with comprehensive error categories
- **Validation**: Input validation utilities

## Features

### Shared Message Types (`msg.rs`)

```rust
use contracts_utils::{PropertyId, BasisPoints, CoinLike};

// Property identification
let property_id = PropertyId::new("downtown-office-001".to_string())?;

// Percentage calculations
let management_fee = BasisPoints::new(250)?; // 2.5%
let fee_amount = management_fee.apply_to(total_rent);

// Coin-like operations
let rent = CoinLike::new("uandr", Uint128::from(5000u128))?;
let total = rent1.add(&rent2)?;
```

### Event Emission (`events.rs`)

```rust
use contracts_utils::events::*;

// Standardized events
let event = event_property_created(property_id, owner, total_value, shares, price);
let event = event_rent_distributed(property_id, amount, date, recipients);
let event = event_share_minted(property_id, recipient, token_id, shares, price);

// Custom events with metadata
let event = custom_event("maintenance_scheduled", vec![("date", "2024-12-25")]);
let enhanced_event = add_metadata(event, block_height, &contract_addr);
```

### Error Handling (`error.rs`)

```rust
use contracts_utils::{ContractError, ContractResult};

// Unified error types
return Err(ContractError::property_not_found("prop-123"));
return Err(ContractError::insufficient_funds("100uandr", "50uandr"));
return Err(ContractError::unauthorized("Only admin can perform this action"));

// Error classification
if error.is_client_error() { /* 4xx equivalent */ }
if error.is_recoverable() { /* Can retry */ }

// Error categorization for monitoring
match error.category() {
    "property" => handle_property_error(),
    "payment" => handle_payment_error(),
    "compliance" => handle_compliance_error(),
    _ => handle_generic_error(),
}
```

## Type Documentation

### PropertyId

Unique identifier for properties with validation:
- Non-empty strings
- Max 64 characters  
- Alphanumeric, hyphens, and underscores only

### BasisPoints

Precise percentage representation (1/100th of a percent):
- Range: 0-10000 (0% to 100%)
- Built-in calculation helpers
- Overflow-safe arithmetic

### CoinLike

Token representation compatible with CosmWasm Coin:
- Denomination and amount validation
- Arithmetic operations (add, subtract)
- Conversion to/from `cosmwasm_std::Coin`

## Error Categories

| Category | Examples | Description |
|----------|----------|-------------|
| `property` | PropertyNotFound, InvalidPropertyConfig | Property-related errors |
| `payment` | InsufficientFunds, UnsupportedDenom | Financial transaction errors |
| `token` | TokenNotFound, InvalidShareAmount | Token/NFT related errors |
| `compliance` | KycRequired, AmlCheckFailed | Regulatory compliance errors |
| `validation` | InvalidInput, InvalidBasisPoints | Input validation errors |
| `authorization` | Unauthorized | Access control errors |

## Testing

The crate includes comprehensive unit tests and compilation verification:

```bash
cargo test
```

Tests cover:
- Type validation and edge cases
- Event emission formatting
- Error classification and helpers
- Integration examples

## Usage in Smart Contracts

Add to your contract's `Cargo.toml`:

```toml
[dependencies]
contracts-utils = { path = "../contracts-utils" }
```

Import in your contract:

```rust
use contracts_utils::{
    PropertyId, BasisPoints, CoinLike,
    event_property_created, event_rent_distributed,
    ContractError, ContractResult,
};
```

## Examples

See `examples/usage.rs` for complete usage examples including:
- Property creation with validation
- Rent distribution with fee calculations  
- Error handling patterns
- Event emission in contract responses

## Development

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### Documentation

```bash
cargo doc --open
```

## License

MIT License - see [LICENSE](../LICENSE) file for details.
