use cosmwasm_std::{Addr, Coin, Uint128, Timestamp};
use cw_storage_plus::{Item, Map};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Contract configuration and admin settings
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Config {
    /// Administrator address with full contract permissions
    pub admin: Addr,
    /// Optional Andromeda modules configuration for ADO instantiation
    pub andromeda_modules: Option<Modules>,
}

/// Andromeda modules configuration for ADO deployment
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Modules {
    /// CW721 ADO code ID for NFT collections
    pub cw721_code_id: u64,
    /// Weighted Splitter ADO code ID for rent distribution
    pub splitter_code_id: u64,
    /// Marketplace ADO code ID for secondary trading
    pub marketplace_code_id: u64,
    /// Optional Vesting ADO code ID for time-locked distributions
    pub vesting_code_id: Option<u64>,
    /// Kernel address for ADO operations
    pub kernel_address: Addr,
}

/// Complete property information stored in the hub
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Property {
    /// Unique numeric identifier for this property
    pub id: u64,
    /// Human-readable property name (e.g., "Downtown Office Complex")
    pub name: String,
    /// Physical location or address of the property
    pub location: String,
    /// IPFS content identifier for property metadata and documents
    pub ipfs_cid: String,
    /// Total number of shares the property is divided into
    pub total_shares: u64,
    /// Number of shares currently minted/sold
    pub minted_shares: u64,
    /// Price per individual share
    pub price_per_share: Coin,
    /// Address of the CW721 NFT contract for this property's shares
    pub nft_addr: Addr,
    /// Address of the marketplace contract for secondary trading
    pub marketplace_addr: Addr,
    /// Address of the weighted splitter for rent distribution
    pub splitter_addr: Addr,
    /// Optional address of vesting contract for time-locked distributions
    pub vesting_addr: Option<Addr>,
    /// Property manager address (can deposit rent and update metadata)
    pub manager: Addr,
    /// Royalty basis points for secondary sales (0-10000)
    pub royalty_bps: u16,
    /// Whether the property is currently active for operations
    pub is_active: bool,
    /// Total rent collected for this property (lifetime)
    pub total_rent_collected: Coin,
    /// Block height when property was created
    pub created_at: u64,
}

impl Property {
    /// Check if the property has any remaining shares to mint
    pub fn has_remaining_shares(&self) -> bool {
        self.minted_shares < self.total_shares
    }
    
    /// Get the number of remaining shares available for minting
    pub fn remaining_shares(&self) -> u64 {
        self.total_shares.saturating_sub(self.minted_shares)
    }
    
    /// Check if the property is fully sold out
    pub fn is_sold_out(&self) -> bool {
        self.minted_shares >= self.total_shares
    }
    
    /// Calculate the total value of this property based on share price
    pub fn total_value(&self) -> cosmwasm_std::Uint128 {
        cosmwasm_std::Uint128::from(self.total_shares) * self.price_per_share.amount
    }
    
    /// Calculate the cost for purchasing a specific quantity of shares
    pub fn calculate_purchase_cost(&self, quantity: u64) -> Result<Coin, String> {
        if quantity == 0 {
            return Err("Quantity must be greater than zero".to_string());
        }
        
        if quantity > self.remaining_shares() {
            return Err(format!(
                "Insufficient shares available: requested {}, available {}",
                quantity,
                self.remaining_shares()
            ));
        }
        
        let total_cost = cosmwasm_std::Uint128::from(quantity) * self.price_per_share.amount;
        
        Ok(Coin {
            denom: self.price_per_share.denom.clone(),
            amount: total_cost,
        })
    }
    
    /// Validate that royalty basis points are within acceptable range
    pub fn validate_royalty_bps(bps: u16) -> Result<(), String> {
        if bps > 10000 {
            return Err("Royalty basis points cannot exceed 10000 (100%)".to_string());
        }
        if bps > 1000 {
            return Err("Royalty basis points should not exceed 1000 (10%) for practical reasons".to_string());
        }
        Ok(())
    }
}

/// KYC allowlist configuration for a property
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct KycConfig {
    /// Address of the allowlist contract (optional)
    pub allowlist_addr: Option<Addr>,
    /// Whether KYC is required for this property
    pub required: bool,
}

/// Transfer lock information for preventing NFT transfers
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct TransferLock {
    /// Property ID this lock applies to
    pub property_id: u64,
    /// NFT token ID that is locked
    pub token_id: String,
    /// Block height when the lock expires (None means permanent lock)
    pub unlock_height: Option<u64>,
    /// Timestamp when the lock expires (None means permanent lock)
    pub unlock_time: Option<Timestamp>,
    /// Address that created the lock (for permissions)
    pub locker: Addr,
    /// Reason for the lock (optional)
    pub reason: Option<String>,
}

impl TransferLock {
    /// Check if the lock is currently active
    pub fn is_active(&self, current_height: u64, current_time: Timestamp) -> bool {
        // If both height and time are None, it's a permanent lock
        if self.unlock_height.is_none() && self.unlock_time.is_none() {
            return true;
        }

        // Check height-based unlock
        if let Some(unlock_height) = self.unlock_height {
            if current_height >= unlock_height {
                return false;
            }
        }

        // Check time-based unlock
        if let Some(unlock_time) = self.unlock_time {
            if current_time >= unlock_time {
                return false;
            }
        }

        true
    }

    /// Validate the lock configuration
    pub fn validate(&self) -> Result<(), contracts_utils::ContractError> {
        if self.token_id.trim().is_empty() {
            return Err(contracts_utils::ContractError::InvalidInput {
                msg: "token_id cannot be empty".to_string(),
            });
        }

        Ok(())
    }
}

/// Marketplace listing information
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct MarketplaceListing {
    /// Property ID this listing belongs to
    pub property_id: u64,
    /// NFT token ID being listed
    pub token_id: String,
    /// Sale price for the NFT
    pub price: Coin,
    /// Address of the seller
    pub seller: Addr,
    /// Block height when listing was created
    pub listed_at: u64,
    /// Optional expiration height for the listing
    pub expires_at: Option<u64>,
    /// Whether the listing is still active
    pub is_active: bool,
}

impl MarketplaceListing {
    /// Check if the listing is still valid/active
    pub fn is_valid(&self, current_height: u64) -> bool {
        if !self.is_active {
            return false;
        }

        if let Some(expires_at) = self.expires_at {
            if current_height >= expires_at {
                return false;
            }
        }

        true
    }

    /// Validate the listing configuration
    pub fn validate(&self) -> Result<(), contracts_utils::ContractError> {
        if self.token_id.trim().is_empty() {
            return Err(contracts_utils::ContractError::InvalidInput {
                msg: "token_id cannot be empty".to_string(),
            });
        }

        if self.price.amount.is_zero() {
            return Err(contracts_utils::ContractError::InvalidInput {
                msg: "price must be greater than 0".to_string(),
            });
        }

        Ok(())
    }
}

// Storage definitions

/// Contract configuration storage
pub const CONFIG: Item<Config> = Item::new("config");

/// Properties mapped by their unique ID
pub const PROPERTIES: Map<u64, Property> = Map::new("properties");

/// Next available property ID (auto-incrementing)
pub const NEXT_ID: Item<u64> = Item::new("next_id");

/// KYC configuration per property
pub const KYC_CONFIGS: Map<u64, KycConfig> = Map::new("kyc_configs");

/// Property manager permissions (property_id -> manager_addr)
pub const PROPERTY_MANAGERS: Map<u64, Addr> = Map::new("property_managers");

/// Emergency pause state
pub const PAUSED: Item<bool> = Item::new("paused");

/// Migration info for contract upgrades
pub const CONTRACT_VERSION: Item<cw2::ContractVersion> = Item::new("contract_version");

/// Transfer locks registry - composite key: (nft_addr, token_id)
pub const TRANSFER_LOCKS: Map<(String, String), TransferLock> = Map::new("transfer_locks");

/// Marketplace listings registry - composite key: (property_id, token_id)
pub const MARKETPLACE_LISTINGS: Map<(u64, String), MarketplaceListing> = Map::new("marketplace_listings");

/// Transfer lock index by property for efficient queries - property_id -> Vec<token_id>
pub const LOCKS_BY_PROPERTY: Map<u64, Vec<String>> = Map::new("locks_by_property");

/// Listings index by seller for efficient queries - seller_addr -> Vec<(property_id, token_id)>
pub const LISTINGS_BY_SELLER: Map<String, Vec<(u64, String)>> = Map::new("listings_by_seller");

// Storage helper functions

/// Get the next property ID and increment the counter
pub fn get_next_property_id(storage: &mut dyn cosmwasm_std::Storage) -> cosmwasm_std::StdResult<u64> {
    let current_id = NEXT_ID.may_load(storage)?.unwrap_or(1);
    NEXT_ID.save(storage, &(current_id + 1))?;
    Ok(current_id)
}

/// Check if a property exists
pub fn property_exists(storage: &dyn cosmwasm_std::Storage, property_id: u64) -> bool {
    PROPERTIES.has(storage, property_id)
}

/// Load property with existence check
pub fn load_property(
    storage: &dyn cosmwasm_std::Storage,
    property_id: u64,
) -> Result<Property, contracts_utils::ContractError> {
    PROPERTIES
        .load(storage, property_id)
        .map_err(|_| contracts_utils::ContractError::property_not_found(property_id.to_string()))
}

/// Update property minted shares count
pub fn increment_minted_shares(
    storage: &mut dyn cosmwasm_std::Storage,
    property_id: u64,
    quantity: u64,
) -> Result<Property, contracts_utils::ContractError> {
    PROPERTIES.update(storage, property_id, |property| {
        match property {
            Some(mut prop) => {
                if prop.minted_shares + quantity > prop.total_shares {
                    return Err(contracts_utils::ContractError::InvalidShareAmount {
                        reason: format!(
                            "Cannot mint {} shares: would exceed total shares ({} + {} > {})",
                            quantity, prop.minted_shares, quantity, prop.total_shares
                        ),
                    });
                }
                prop.minted_shares += quantity;
                Ok(prop)
            }
            None => Err(contracts_utils::ContractError::property_not_found(property_id.to_string())),
        }
    })
}

/// Add rent to property's total collected amount
pub fn add_rent_to_property(
    storage: &mut dyn cosmwasm_std::Storage,
    property_id: u64,
    rent_amount: Coin,
) -> Result<Property, contracts_utils::ContractError> {
    PROPERTIES.update(storage, property_id, |property| {
        match property {
            Some(mut prop) => {
                // Ensure denominations match
                if prop.total_rent_collected.denom != rent_amount.denom {
                    return Err(contracts_utils::ContractError::UnsupportedDenom {
                        denom: rent_amount.denom,
                    });
                }
                prop.total_rent_collected.amount += rent_amount.amount;
                Ok(prop)
            }
            None => Err(contracts_utils::ContractError::property_not_found(property_id.to_string())),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::{Addr, Coin, Uint128};
    
    #[test]
    fn test_property_calculations() {
        let property = Property {
            id: 1,
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            minted_shares: 300,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(100u128),
            },
            nft_addr: Addr::unchecked("nft_addr"),
            marketplace_addr: Addr::unchecked("marketplace_addr"),
            splitter_addr: Addr::unchecked("splitter_addr"),
            vesting_addr: None,
            manager: Addr::unchecked("manager"),
            royalty_bps: 250,
            is_active: true,
            total_rent_collected: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::zero(),
            },
            created_at: 12345,
        };
        
        // Test remaining shares
        assert_eq!(property.remaining_shares(), 700);
        assert!(property.has_remaining_shares());
        assert!(!property.is_sold_out());
        
        // Test total value calculation
        assert_eq!(property.total_value(), Uint128::from(100000u128));
        
        // Test purchase cost calculation
        let cost = property.calculate_purchase_cost(50).unwrap();
        assert_eq!(cost.amount, Uint128::from(5000u128));
        assert_eq!(cost.denom, "uandr");
        
        // Test invalid purchase quantities
        assert!(property.calculate_purchase_cost(0).is_err());
        assert!(property.calculate_purchase_cost(800).is_err());
    }
    
    #[test]
    fn test_royalty_validation() {
        assert!(Property::validate_royalty_bps(250).is_ok());
        assert!(Property::validate_royalty_bps(1000).is_ok());
        assert!(Property::validate_royalty_bps(1001).is_err());
        assert!(Property::validate_royalty_bps(10001).is_err());
    }
    
    #[test]
    fn test_sold_out_property() {
        let property = Property {
            id: 1,
            name: "Sold Out Property".to_string(),
            location: "456 Sold St".to_string(),
            ipfs_cid: "QmSoldOut".to_string(),
            total_shares: 100,
            minted_shares: 100,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(1000u128),
            },
            nft_addr: Addr::unchecked("nft_addr"),
            marketplace_addr: Addr::unchecked("marketplace_addr"),
            splitter_addr: Addr::unchecked("splitter_addr"),
            vesting_addr: None,
            manager: Addr::unchecked("manager"),
            royalty_bps: 500,
            is_active: true,
            total_rent_collected: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::zero(),
            },
            created_at: 12345,
        };
        
        assert_eq!(property.remaining_shares(), 0);
        assert!(!property.has_remaining_shares());
        assert!(property.is_sold_out());
        assert!(property.calculate_purchase_cost(1).is_err());
    }
}
