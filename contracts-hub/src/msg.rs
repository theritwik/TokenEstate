use cosmwasm_std::{Addr, Coin, Uint128};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use crate::state::Modules;

/// Message to instantiate the contracts-hub
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct InstantiateMsg {
    /// Administrator address with full contract permissions
    pub admin: Addr,
    /// Optional Andromeda modules configuration for ADO instantiation
    pub modules: Option<Modules>,
}

/// Execute messages for contract operations
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    /// Create a new property and instantiate associated ADOs
    CreateProperty {
        /// Human-readable property name
        name: String,
        /// Physical location or address
        location: String,
        /// IPFS content identifier for metadata
        ipfs_cid: String,
        /// Total number of shares to create
        total_shares: u64,
        /// Price per individual share
        price_per_share: Coin,
        /// Property manager address (can manage rent and metadata)
        manager: Addr,
        /// Royalty basis points for secondary sales (0-1000 recommended)
        royalty_bps: u16,
        /// NFT collection name for CW721 ADO
        collection_name: String,
        /// NFT collection symbol for CW721 ADO
        collection_symbol: String,
        /// Whether to create an optional vesting contract
        enable_vesting: Option<bool>,
    },
    
    /// Mint primary shares to the sender (requires payment)
    MintPrimary {
        /// Property ID to mint shares for
        property_id: u64,
        /// Number of shares to mint
        quantity: u64,
    },
    
    /// Deposit rent for a property (forwards to distributor or stores for later)
    DepositRent {
        /// Property ID to deposit rent for
        property_id: u64,
    },
    
    /// Trigger rent distribution for a property
    DistributeRent {
        /// Property ID to distribute rent for
        property_id: u64,
    },
    
    /// Set KYC allowlist for a property (admin/manager only)
    SetKycGate {
        /// Property ID to configure
        property_id: u64,
        /// Optional allowlist contract address (None to disable KYC)
        allowlist_addr: Option<Addr>,
    },
    
    /// Update royalty basis points for a property (admin/manager only)
    SetRoyaltyBps {
        /// Property ID to update
        property_id: u64,
        /// New royalty basis points (0-1000)
        bps: u16,
    },
    
    /// Update property metadata IPFS CID (manager only)
    UpdateMetadataCid {
        /// Property ID to update
        property_id: u64,
        /// New IPFS content identifier
        ipfs_cid: String,
    },
    
    /// Pause/unpause the contract (admin only)
    SetPaused {
        /// Whether to pause the contract
        paused: bool,
    },
    
    /// Update contract admin (admin only)
    UpdateAdmin {
        /// New admin address
        new_admin: Addr,
    },
    
    /// Update property manager (admin/current manager only)
    UpdatePropertyManager {
        /// Property ID to update
        property_id: u64,
        /// New manager address
        new_manager: Addr,
    },
    
    /// Activate or deactivate a property (admin/manager only)
    SetPropertyActive {
        /// Property ID to update
        property_id: u64,
        /// Whether the property should be active
        active: bool,
    },
    
    /// List an NFT on the marketplace
    ListOnMarketplace {
        /// Property ID the NFT belongs to
        property_id: u64,
        /// Token ID to list
        token_id: String,
        /// Sale price for the NFT
        price: Coin,
        /// Optional expiration height for the listing
        expires_at: Option<u64>,
    },
    
    /// Remove an NFT listing from the marketplace
    DelistFromMarketplace {
        /// Property ID the NFT belongs to
        property_id: u64,
        /// Token ID to delist
        token_id: String,
    },
    
    /// Lock an NFT to prevent transfers
    LockTransfer {
        /// Property ID the NFT belongs to
        property_id: u64,
        /// Token ID to lock
        token_id: String,
        /// Optional block height when lock expires
        unlock_height: Option<u64>,
        /// Optional timestamp when lock expires
        unlock_time: Option<cosmwasm_std::Timestamp>,
        /// Optional reason for the lock
        reason: Option<String>,
    },
    
    /// Unlock an NFT to allow transfers
    UnlockTransfer {
        /// Property ID the NFT belongs to
        property_id: u64,
        /// Token ID to unlock
        token_id: String,
    },
}

/// Query messages for contract information
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    /// Get detailed information about a specific property
    GetProperty {
        /// Property ID to query
        property_id: u64,
    },
    
    /// List properties with optional pagination
    ListProperties {
        /// Start after this property ID for pagination
        start_after: Option<u64>,
        /// Maximum number of properties to return (default: 30, max: 100)
        limit: Option<u32>,
    },
    
    /// Get share ownership information for a specific owner and property
    MyShares {
        /// Property ID to check
        property_id: u64,
        /// Owner address to check shares for
        owner: Addr,
    },
    
    /// Calculate projected payout for a given rent amount
    ProjectedPayout {
        /// Property ID for calculation
        property_id: u64,
        /// Rent amount to distribute
        amount: Coin,
    },
    
    /// Get contract configuration
    GetConfig {},
    
    /// Get KYC configuration for a property
    GetKycConfig {
        /// Property ID to query
        property_id: u64,
    },
    
    /// Check if the contract is paused
    IsPaused {},
    
    /// Get property statistics
    GetPropertyStats {
        /// Property ID to get stats for
        property_id: u64,
    },
    
    /// Get global platform statistics
    GetPlatformStats {},
    
    /// Check if an NFT transfer is locked
    IsTransferLocked {
        /// Property ID the NFT belongs to
        property_id: u64,
        /// Token ID to check
        token_id: String,
    },
    
    /// Get all transfer locks for a property
    GetTransferLocks {
        /// Property ID to query locks for
        property_id: u64,
        /// Start after this token ID for pagination
        start_after: Option<String>,
        /// Maximum number of locks to return
        limit: Option<u32>,
    },
    
    /// Get marketplace listing information
    GetMarketplaceListing {
        /// Property ID the NFT belongs to
        property_id: u64,
        /// Token ID to query
        token_id: String,
    },
    
    /// Get all marketplace listings for a property
    GetMarketplaceListings {
        /// Property ID to query listings for
        property_id: u64,
        /// Start after this token ID for pagination
        start_after: Option<String>,
        /// Maximum number of listings to return
        limit: Option<u32>,
    },
    
    /// Get all marketplace listings by a seller
    GetListingsBySeller {
        /// Seller address to query
        seller: Addr,
        /// Start after this (property_id, token_id) for pagination
        start_after: Option<(u64, String)>,
        /// Maximum number of listings to return
        limit: Option<u32>,
    },
}

// Response types for queries

/// Response for GetProperty query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct PropertyResponse {
    pub property: crate::state::Property,
}

/// Response for ListProperties query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct PropertiesResponse {
    pub properties: Vec<crate::state::Property>,
}

/// Response for MyShares query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct SharesResponse {
    /// Property ID
    pub property_id: u64,
    /// Owner address
    pub owner: Addr,
    /// Number of shares owned
    pub shares_owned: u64,
    /// Total number of tokens owned (may be different from shares if tokens represent multiple shares)
    pub tokens_owned: Vec<String>,
    /// Percentage ownership of the property
    pub ownership_percentage: String,
}

/// Response for ProjectedPayout query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct PayoutResponse {
    /// Property ID
    pub property_id: u64,
    /// Total rent amount being distributed
    pub total_rent: Coin,
    /// Amount per share (before any fees)
    pub amount_per_share: Coin,
    /// Estimated payout for the queried owner
    pub estimated_payout: Coin,
}

/// Response for GetConfig query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ConfigResponse {
    pub config: crate::state::Config,
}

/// Response for GetKycConfig query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct KycConfigResponse {
    pub property_id: u64,
    pub kyc_config: Option<crate::state::KycConfig>,
}

/// Response for property statistics
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct PropertyStatsResponse {
    pub property_id: u64,
    pub total_shares: u64,
    pub minted_shares: u64,
    pub remaining_shares: u64,
    pub total_value: Coin,
    pub total_rent_collected: Coin,
    pub unique_shareholders: u64,
    pub average_holding: u64,
    pub is_sold_out: bool,
}

/// Response for platform statistics
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct PlatformStatsResponse {
    pub total_properties: u64,
    pub total_value_locked: Vec<Coin>,
    pub total_rent_distributed: Vec<Coin>,
    pub total_shareholders: u64,
    pub active_properties: u64,
}

/// Response for transfer lock status
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct TransferLockResponse {
    /// Whether the NFT is currently locked
    pub is_locked: bool,
    /// Transfer lock details if locked
    pub lock_info: Option<crate::state::TransferLock>,
}

/// Response for transfer locks query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct TransferLocksResponse {
    /// List of transfer locks
    pub locks: Vec<crate::state::TransferLock>,
}

/// Response for marketplace listing query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct MarketplaceListingResponse {
    /// Listing information if exists
    pub listing: Option<crate::state::MarketplaceListing>,
}

/// Response for marketplace listings query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct MarketplaceListingsResponse {
    /// List of marketplace listings
    pub listings: Vec<crate::state::MarketplaceListing>,
}

/// Response indicating an NFT transfer guard should be enforced
/// This is used by UIs to prevent transfers of locked NFTs
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NftTransferGuardResponse {
    /// Whether the transfer should be blocked
    pub blocked: bool,
    /// Reason for blocking the transfer
    pub reason: Option<String>,
    /// Lock information if applicable
    pub lock_info: Option<crate::state::TransferLock>,
}

/// Migration message for contract upgrades
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct MigrateMsg {
    /// Migration version
    pub version: String,
}

// Validation helpers

impl InstantiateMsg {
    /// Validate the instantiate message
    pub fn validate(&self) -> Result<(), contracts_utils::ContractError> {
        if self.admin.as_str().is_empty() {
            return Err(contracts_utils::ContractError::invalid_input(
                "admin",
                "Admin address cannot be empty",
            ));
        }
        Ok(())
    }
}

impl ExecuteMsg {
    /// Validate execute messages that have common validation requirements
    pub fn validate(&self) -> Result<(), contracts_utils::ContractError> {
        match self {
            ExecuteMsg::CreateProperty {
                name,
                location,
                ipfs_cid,
                total_shares,
                price_per_share,
                royalty_bps,
                collection_name,
                collection_symbol,
                ..
            } => {
                if name.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "name",
                        "Property name cannot be empty",
                    ));
                }
                if name.len() > 100 {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "name",
                        "Property name cannot exceed 100 characters",
                    ));
                }
                if location.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "location",
                        "Location cannot be empty",
                    ));
                }
                if ipfs_cid.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "ipfs_cid",
                        "IPFS CID cannot be empty",
                    ));
                }
                if *total_shares == 0 {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "total_shares",
                        "Total shares must be greater than zero",
                    ));
                }
                if *total_shares > 1_000_000 {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "total_shares",
                        "Total shares cannot exceed 1,000,000",
                    ));
                }
                if price_per_share.amount.is_zero() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "price_per_share",
                        "Price per share must be greater than zero",
                    ));
                }
                crate::state::Property::validate_royalty_bps(*royalty_bps)
                    .map_err(|e| contracts_utils::ContractError::invalid_input("royalty_bps", e))?;
                if collection_name.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "collection_name",
                        "Collection name cannot be empty",
                    ));
                }
                if collection_symbol.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "collection_symbol",
                        "Collection symbol cannot be empty",
                    ));
                }
            }
            ExecuteMsg::MintPrimary { quantity, .. } => {
                if *quantity == 0 {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "quantity",
                        "Quantity must be greater than zero",
                    ));
                }
                if *quantity > 10000 {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "quantity",
                        "Cannot mint more than 10,000 shares in a single transaction",
                    ));
                }
            }
            ExecuteMsg::SetRoyaltyBps { bps, .. } => {
                crate::state::Property::validate_royalty_bps(*bps)
                    .map_err(|e| contracts_utils::ContractError::invalid_input("bps", e))?;
            }
            ExecuteMsg::UpdateMetadataCid { ipfs_cid, .. } => {
                if ipfs_cid.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "ipfs_cid",
                        "IPFS CID cannot be empty",
                    ));
                }
            }
            ExecuteMsg::ListOnMarketplace { token_id, price, .. } => {
                if token_id.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "token_id",
                        "Token ID cannot be empty",
                    ));
                }
                if price.amount.is_zero() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "price",
                        "Price must be greater than 0",
                    ));
                }
            }
            ExecuteMsg::DelistFromMarketplace { token_id, .. } => {
                if token_id.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "token_id",
                        "Token ID cannot be empty",
                    ));
                }
            }
            ExecuteMsg::LockTransfer { token_id, unlock_height, unlock_time, .. } => {
                if token_id.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "token_id",
                        "Token ID cannot be empty",
                    ));
                }
                // Validate that at least one unlock condition is reasonable
                if let (Some(height), Some(time)) = (unlock_height, unlock_time) {
                    // Both conditions present is allowed
                    if *height == 0 {
                        return Err(contracts_utils::ContractError::invalid_input(
                            "unlock_height",
                            "Unlock height must be greater than 0",
                        ));
                    }
                }
            }
            ExecuteMsg::UnlockTransfer { token_id, .. } => {
                if token_id.trim().is_empty() {
                    return Err(contracts_utils::ContractError::invalid_input(
                        "token_id",
                        "Token ID cannot be empty",
                    ));
                }
            }
            _ => {} // Other messages don't need validation here
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::{Addr, Coin, Uint128};
    
    #[test]
    fn test_instantiate_msg_validation() {
        let valid_msg = InstantiateMsg {
            admin: Addr::unchecked("andr1admin"),
            modules: None,
        };
        assert!(valid_msg.validate().is_ok());
        
        let invalid_msg = InstantiateMsg {
            admin: Addr::unchecked(""),
            modules: None,
        };
        assert!(invalid_msg.validate().is_err());
    }
    
    #[test]
    fn test_create_property_validation() {
        let valid_msg = ExecuteMsg::CreateProperty {
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(100u128),
            },
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            collection_name: "Test Collection".to_string(),
            collection_symbol: "TEST".to_string(),
            enable_vesting: None,
        };
        assert!(valid_msg.validate().is_ok());
        
        // Test invalid name
        let invalid_name = ExecuteMsg::CreateProperty {
            name: "".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(100u128),
            },
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            collection_name: "Test Collection".to_string(),
            collection_symbol: "TEST".to_string(),
            enable_vesting: None,
        };
        assert!(invalid_name.validate().is_err());
        
        // Test invalid total shares
        let invalid_shares = ExecuteMsg::CreateProperty {
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 0,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(100u128),
            },
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            collection_name: "Test Collection".to_string(),
            collection_symbol: "TEST".to_string(),
            enable_vesting: None,
        };
        assert!(invalid_shares.validate().is_err());
    }
    
    #[test]
    fn test_mint_primary_validation() {
        let valid_msg = ExecuteMsg::MintPrimary {
            property_id: 1,
            quantity: 100,
        };
        assert!(valid_msg.validate().is_ok());
        
        let invalid_quantity = ExecuteMsg::MintPrimary {
            property_id: 1,
            quantity: 0,
        };
        assert!(invalid_quantity.validate().is_err());
        
        let too_many_shares = ExecuteMsg::MintPrimary {
            property_id: 1,
            quantity: 20000,
        };
        assert!(too_many_shares.validate().is_err());
    }
}
