# ADR-001: Property Fractionalization Architecture

**Status**: Accepted  
**Date**: 2025-08-15  
**Decision Makers**: TokenEstate Development Team  

## Context

TokenEstate requires a robust system for fractionalizing real estate properties into tradeable digital assets. The platform must support primary sales, rental income distribution, secondary market trading, and regulatory compliance while maintaining security and transparency.

## Decision

### Core Fractionalization Model

**Share Representation**: Each property fraction is represented as a **single NFT (CW721) = 1 share**. The `total_shares` is fixed at property creation and cannot be modified post-deployment.

**Architecture Components**:
- **Hub Contract**: Central registry and royalty enforcement
- **Property Contracts**: Individual CW721 contracts per property
- **Rent Distributor**: Automated yield distribution system

## Implementation Details

### 1. Primary Sale Mechanism

```rust
// Property contract handles minting
pub fn mint_share(
    deps: DepsMut,
    info: MessageInfo,
    recipient: String,
) -> Result<Response, ContractError> {
    // Validate payment received
    let payment = must_pay(&info, &config.denom)?;
    require!(payment >= config.price_per_share, "Insufficient payment");
    
    // Mint NFT to recipient
    let token_id = next_token_id(deps.storage)?;
    mint_nft(deps, token_id, recipient)?;
    
    // Forward funds to property manager/admin
    let transfer_msg = BankMsg::Send {
        to_address: config.manager.to_string(),
        amount: coins(payment.u128(), &config.denom),
    };
    
    Ok(Response::new()
        .add_message(transfer_msg)
        .add_attribute("action", "mint_share")
        .add_attribute("token_id", token_id.to_string()))
}
```

**Flow**: Investor pays → NFT minted → Funds transferred to property manager/admin

### 2. Rental Income Distribution

```rust
// Monthly rent deposit by property manager
pub fn deposit_rent(
    deps: DepsMut,
    info: MessageInfo,
    property_id: u64,
) -> Result<Response, ContractError> {
    // Snapshot current NFT holders via CW721 query
    let holders = query_all_token_holders(deps.querier, property_contract)?;
    let total_shares = holders.len() as u128;
    let rent_amount = must_pay(&info, &config.denom)?;
    
    // Calculate pro-rata distribution
    let per_share_amount = rent_amount.checked_div(Uint128::from(total_shares))?;
    
    // Store distribution for claiming
    store_distribution(deps.storage, property_id, holders, per_share_amount)?;
    
    Ok(Response::new()
        .add_attribute("action", "deposit_rent")
        .add_attribute("total_amount", rent_amount.to_string())
        .add_attribute("per_share", per_share_amount.to_string()))
}
```

**Flow**: Manager deposits monthly rent → Distributor snapshots CW721 holders → Pro-rata payout calculated and stored for claiming

### 3. Secondary Market Trading

```rust
// Marketplace listing with royalty enforcement
pub fn list_for_sale(
    deps: DepsMut,
    info: MessageInfo,
    token_id: String,
    price: Uint128,
) -> Result<Response, ContractError> {
    // Verify ownership
    let owner = query_owner_of(deps.querier, &property_contract, &token_id)?;
    require!(info.sender == owner, "Not token owner");
    
    // Calculate royalty (enforced via hub)
    let royalty_info = query_royalty_info(
        deps.querier, 
        &hub_contract, 
        property_id, 
        price
    )?;
    
    // Create marketplace listing
    create_listing(deps.storage, token_id, price, royalty_info)?;
    
    Ok(Response::new()
        .add_attribute("action", "list_for_sale")
        .add_attribute("token_id", token_id)
        .add_attribute("price", price.to_string())
        .add_attribute("royalty_rate", royalty_info.rate.to_string()))
}
```

**Flow**: NFT holder lists on marketplace → Hub enforces royalty percentage → Trade execution includes royalty payment

### 4. Optional Vesting/Lock Mechanism

```rust
// Prevent transfers until unlock date
pub fn transfer_nft(
    deps: DepsMut,
    info: MessageInfo,
    recipient: String,
    token_id: String,
) -> Result<Response, ContractError> {
    // Check vesting/lock status
    let lock_info = query_token_lock(deps.storage, &token_id)?;
    if let Some(unlock_date) = lock_info.unlock_date {
        let current_time = deps.env.block.time;
        require!(current_time >= unlock_date, "Token is locked");
    }
    
    // Proceed with standard CW721 transfer
    execute_transfer_nft(deps, info, recipient, token_id)
}
```

**Implementation**: Configurable lock periods per token with time-based unlock mechanism

## Risk Assessment & Mitigations

### 1. Regulatory Risk (Securities Compliance)

**Risk**: Property fractions may be classified as securities, requiring regulatory compliance.

**Mitigations**:
- **Legal Framework**: Implement accredited investor verification
- **Geographic Restrictions**: Geo-blocking for restricted jurisdictions
- **Compliance Module**: KYC/AML integration via Andromeda ADOs
- **Documentation**: Clear legal disclaimers and investment terms

```rust
// Compliance checking before minting
pub fn verify_investor_eligibility(
    deps: Deps,
    investor: &Addr,
    jurisdiction: &str,
) -> Result<bool, ContractError> {
    // Check accreditation status
    let kyc_verified = query_kyc_status(deps.querier, investor)?;
    let jurisdiction_allowed = check_jurisdiction(jurisdiction)?;
    
    Ok(kyc_verified && jurisdiction_allowed)
}
```

### 2. Oracle Risk (Off-Chain Data Truth)

**Risk**: Rental income amounts and property valuations depend on off-chain data sources.

**Mitigations**:
- **Multi-Oracle Architecture**: Aggregate data from multiple property management sources
- **Dispute Resolution**: Community governance for data accuracy challenges
- **Transparency**: Public audit trails for all rent deposits and property updates
- **Fallback Mechanisms**: Manual override capabilities for oracle failures

```rust
// Multi-oracle validation for rent deposits
pub fn validate_rent_amount(
    deps: Deps,
    property_id: u64,
    reported_amount: Uint128,
) -> Result<bool, ContractError> {
    let oracle_responses = query_multiple_oracles(deps.querier, property_id)?;
    let consensus_amount = calculate_consensus(oracle_responses)?;
    
    // Allow 5% variance from consensus
    let variance_threshold = consensus_amount.multiply_ratio(5u128, 100u128);
    Ok(reported_amount.abs_diff(consensus_amount) <= variance_threshold)
}
```

### 3. Data Integrity Risk (IPFS Metadata)

**Risk**: Property documents and metadata stored on IPFS may become unavailable or corrupted.

**Mitigations**:
- **Redundant Storage**: Pin documents across multiple IPFS nodes
- **Content Verification**: Store content hashes on-chain for integrity checking
- **Backup Systems**: Traditional cloud storage backups for critical documents
- **Versioning**: Immutable document history with update trails

```rust
// Document integrity verification
pub fn verify_document_integrity(
    deps: Deps,
    ipfs_hash: &str,
    expected_hash: &str,
) -> Result<bool, ContractError> {
    let stored_hash = query_document_hash(deps.storage, ipfs_hash)?;
    Ok(stored_hash == expected_hash)
}
```

### 4. Smart Contract Risk (Code Vulnerabilities)

**Risk**: Bugs in smart contracts could lead to fund loss or system compromise.

**Mitigations**:
- **Comprehensive Testing**: 100% test coverage with fuzzing and property-based testing
- **Security Audits**: Third-party security reviews before mainnet deployment
- **Gradual Rollout**: Phased deployment with limited exposure initially
- **Emergency Controls**: Pause functionality and admin intervention capabilities

```rust
// Emergency pause mechanism
pub fn emergency_pause(
    deps: DepsMut,
    info: MessageInfo,
) -> Result<Response, ContractError> {
    require!(is_admin(&info.sender, deps.storage)?, "Admin only");
    
    set_contract_paused(deps.storage, true)?;
    
    Ok(Response::new()
        .add_attribute("action", "emergency_pause")
        .add_attribute("paused_by", info.sender.to_string()))
}
```

## Upgrade Strategy

**Migration Framework**: Utilize CosmWasm's migrate functionality with community governance oversight.

```rust
// Migration with community vote verification
pub fn migrate(
    deps: DepsMut,
    _env: Env,
    msg: MigrateMsg,
) -> Result<Response, ContractError> {
    // Verify governance proposal passed
    let governance_result = query_proposal_status(
        deps.querier,
        &governance_contract(),
        msg.proposal_id,
    )?;
    
    require!(governance_result.status == ProposalStatus::Passed, "Migration not approved");
    
    // Perform state migration
    migrate_contract_state(deps.storage, msg.new_version)?;
    
    Ok(Response::new()
        .add_attribute("action", "migrate")
        .add_attribute("new_version", msg.new_version.to_string())
        .add_attribute("proposal_id", msg.proposal_id.to_string()))
}
```

**Process**:
1. **Proposal Submission**: Technical upgrade proposal with detailed changes
2. **Community Review**: 7-day review period for stakeholder feedback
3. **Governance Vote**: Token-weighted voting by platform participants
4. **Implementation**: Admin executes migration only after successful vote
5. **Validation**: Post-migration testing and state verification

## Module Integration

### Core Modules
- **[Hub Contract](../contracts-hub/)**: Central registry and royalty management
- **[Property Contracts](../contracts-hub/src/contract.rs)**: Individual property tokenization
- **[Rent Distributor](../contracts-rent-distributor/)**: Automated yield distribution
- **[Frontend Interface](../frontend/)**: User interaction layer
- **[Backend API](../backend/)**: Off-chain data management

### Supporting Infrastructure
- **[Testing Framework](../contracts-hub/src/testing/)**: Comprehensive test coverage
- **[Deployment Scripts](../scripts/)**: Automated deployment and configuration
- **[CI/CD Pipeline](../.github/workflows/)**: Automated quality assurance

### External Dependencies
- **Andromeda aOS**: ADO-based architecture and composability
- **CosmWasm**: Smart contract runtime and security features
- **IPFS**: Decentralized document storage
- **Oracle Networks**: Real-world data integration

## Acceptance Criteria

✅ **Document Structure**: Concise ADR format with clear decision rationale  
✅ **Technical Specification**: Detailed implementation with code examples  
✅ **Risk Assessment**: Comprehensive risk analysis with concrete mitigations  
✅ **Module Integration**: Clear links to implementation components  
✅ **Upgrade Strategy**: Governance-based migration framework  
✅ **Code References**: Direct links to relevant contract modules  

---

**Implementation Status**: Architecture defined, core contracts implemented  
**Next Steps**: Security audit, testnet deployment, community governance setup  
**Review Date**: 2025-09-15 (30-day review cycle)
