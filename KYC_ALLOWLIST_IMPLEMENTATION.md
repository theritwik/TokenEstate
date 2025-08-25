# KYC Allowlist Implementation

## Overview

The TokenEstate contracts-hub now includes a comprehensive KYC (Know Your Customer) allowlist system that enables property managers and administrators to restrict token minting to pre-approved addresses. This implementation follows the CW1-style whitelist pattern for maximum compatibility with existing Cosmos ecosystem tools.

## Architecture

### Core Components

1. **Allowlist Interface** (`src/allowlist.rs`)
   - CW1-style contract interface for address verification
   - Helper functions for querying allowlist contracts
   - Comprehensive test coverage

2. **KYC Configuration** (`src/state.rs`)
   - Per-property KYC settings storage
   - Optional allowlist contract address
   - Enable/disable KYC requirement flag

3. **Mint Protection** (`src/execute.rs`)
   - Allowlist verification in `mint_primary` function
   - Detailed error messages for compliance failures
   - Seamless integration with existing minting logic

## Key Features

### ✅ CW1-Style Compatibility
- Standard `IsAllowed` query interface
- Compatible with existing allowlist contracts
- Follows Cosmos ecosystem best practices

### ✅ Flexible Configuration
- Per-property KYC settings
- Optional allowlist addresses (can be disabled)
- Admin and property manager authorization

### ✅ Comprehensive Testing
- Unit tests for all components
- Integration tests for KYC workflows
- Mock allowlist contract for testing

### ✅ Security & Compliance
- Prevents unauthorized minting
- Clear audit trail in events/attributes
- Regulatory compliance support

## Usage

### 1. Enable KYC Gate

```rust
// Set allowlist for property (admin or manager only)
let msg = ExecuteMsg::SetKycGate {
    property_id: 1,
    allowlist_addr: Some(Addr::unchecked("andr1allowlist")),
};
```

### 2. Query KYC Configuration

```rust
// Check KYC settings for a property
let query = QueryMsg::GetKycConfig { property_id: 1 };

// Response
KycConfigResponse {
    property_id: 1,
    kyc_config: Some(KycConfig {
        allowlist_addr: Some(Addr::unchecked("andr1allowlist")),
        required: true,
    }),
}
```

### 3. Mint with KYC Protection

```rust
// Minting automatically checks allowlist if enabled
let msg = ExecuteMsg::MintPrimary {
    property_id: 1,
    quantity: 10,
};

// Success: Address is in allowlist
// Error: "Address {sender} is not in the KYC allowlist for property {id}"
```

### 4. Disable KYC Gate

```rust
// Remove KYC requirement
let msg = ExecuteMsg::SetKycGate {
    property_id: 1,
    allowlist_addr: None,
};
```

## Technical Implementation

### State Management

```rust
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct KycConfig {
    /// Address of the allowlist contract (optional)
    pub allowlist_addr: Option<Addr>,
    /// Whether KYC is required for this property
    pub required: bool,
}

// Storage
pub const KYC_CONFIGS: Map<u64, KycConfig> = Map::new("kyc_configs");
```

### Allowlist Interface

```rust
/// Standard CW1-style allowlist query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AllowlistQueryMsg {
    IsAllowed { address: Addr },
}

/// Response indicating if address is allowed
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct IsAllowedResponse {
    pub allowed: bool,
}
```

### Mint Protection Logic

```rust
// Check KYC allowlist if enabled for this property
if let Ok(kyc_config) = KYC_CONFIGS.load(deps.storage, property_id) {
    if let Some(allowlist_addr) = kyc_config.allowlist_addr {
        // Query the allowlist contract to check if sender is allowed
        let is_allowed = is_address_allowed(
            &deps.querier,
            &allowlist_addr,
            &info.sender,
        )?;
        
        if !is_allowed {
            return Err(ContractError::Unauthorized {
                reason: format!(
                    "Address {} is not in the KYC allowlist for property {}",
                    info.sender, property_id
                ),
            });
        }
    }
}
```

## Authorization Matrix

| Action | Admin | Property Manager | Others |
|--------|-------|------------------|--------|
| `SetKycGate` | ✅ | ✅ | ❌ |
| `MintPrimary` (KYC enabled) | ✅ (if in allowlist) | ✅ (if in allowlist) | ✅ (if in allowlist) |
| `MintPrimary` (KYC disabled) | ✅ | ✅ | ✅ |

## Testing

### Unit Tests
- `test_set_kyc_gate_success` - Verify KYC gate configuration
- `test_set_kyc_gate_by_manager` - Manager authorization
- `test_set_kyc_gate_unauthorized` - Access control
- `test_disable_kyc_gate` - KYC disabling

### Integration Tests
- `test_mint_primary_with_kyc_allowed` - Approved address minting
- `test_mint_primary_with_kyc_denied` - Blocked minting
- `test_mint_primary_without_kyc_gate` - Unrestricted minting
- `test_mint_primary_with_kyc_disabled` - Disabled KYC minting

## Error Handling

### Common Errors

1. **Unauthorized KYC Configuration**
   ```
   ContractError::Unauthorized { 
       reason: "Only admin or property manager can set KYC gate" 
   }
   ```

2. **KYC Allowlist Rejection**
   ```
   ContractError::Unauthorized { 
       reason: "Address {addr} is not in the KYC allowlist for property {id}" 
   }
   ```

3. **Invalid Allowlist Address**
   ```
   ContractError::InvalidInput { 
       reason: "Invalid allowlist contract address" 
   }
   ```

## Security Considerations

### ✅ Access Control
- Only admin and property managers can configure KYC
- Proper address validation for allowlist contracts
- Clear authorization matrix

### ✅ State Management
- Atomic KYC configuration updates
- Consistent storage patterns
- Proper error handling

### ✅ Integration Safety
- Graceful handling of missing KYC configs
- Backward compatibility with existing properties
- Non-breaking changes to existing functionality

## Compliance Benefits

### Regulatory Compliance
- **AML (Anti-Money Laundering)**: Pre-screening of investors
- **KYC (Know Your Customer)**: Identity verification requirements
- **Securities Regulation**: Accredited investor restrictions

### Audit Trail
- All KYC configuration changes logged in events
- Clear rejection reasons for failed minting attempts
- Immutable on-chain compliance records

### Flexibility
- Per-property KYC settings
- Easy enable/disable without data loss
- Compatible with various allowlist implementations

## Migration & Deployment

### Existing Properties
- Default: No KYC requirement (backward compatible)
- Can enable KYC on any existing property
- No data migration required

### New Properties
- Optional KYC configuration during creation
- Can be configured post-deployment
- Full flexibility in compliance requirements

## Future Enhancements

### Potential Extensions
1. **Multi-tier Allowlists**: Different access levels
2. **Time-based Restrictions**: Temporary allowlist entries
3. **Batch Operations**: Bulk allowlist management
4. **Integration APIs**: Third-party KYC service integration
5. **Dynamic Compliance**: Rule-based allowlist updates

### Andromeda ADO Integration
- **CW1 ADO**: Direct integration with Andromeda's whitelist ADO
- **Rates ADO**: Tax compliance and reporting
- **Validator Staking**: Delegated compliance verification

## Conclusion

The KYC allowlist implementation provides a robust, flexible, and compliant solution for restricting token access while maintaining full compatibility with the Cosmos ecosystem. The CW1-style interface ensures maximum interoperability, while the comprehensive testing and error handling provide confidence in production deployments.

This implementation successfully balances regulatory compliance requirements with user experience, providing clear feedback and maintaining the security posture of the TokenEstate platform.
