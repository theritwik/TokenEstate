use cosmwasm_std::{Addr, Coin, Uint128};
use cw_storage_plus::Item;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Global configuration for the rent distributor contract
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Config {
    /// Address of the contracts-hub that manages properties
    pub hub_addr: Addr,
    /// Address of the CW721 contract for property shares
    pub cw721_addr: Addr,
    /// Optional address of Weighted Splitter ADO for complex distributions
    pub splitter_addr: Option<Addr>,
    /// Minimum payout amount to avoid dust transfers
    pub min_payout_amount: Uint128,
}

impl Config {
    pub fn validate(&self) -> Result<(), contracts_utils::ContractError> {
        if self.min_payout_amount.is_zero() {
            return Err(contracts_utils::ContractError::InvalidInput {
                msg: "min_payout_amount must be greater than 0".to_string(),
            });
        }
        Ok(())
    }
}

/// Distribution snapshot for tracking rent distribution events
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct DistributionSnapshot {
    /// Property ID that was distributed
    pub property_id: u64,
    /// Total amount distributed
    pub total_amount: Coin,
    /// Block height when snapshot was taken
    pub snapshot_height: u64,
    /// Number of unique recipients
    pub recipient_count: u32,
    /// Total number of shares at time of distribution
    pub total_shares: u64,
}

/// Storage for contract configuration
pub const CONFIG: Item<Config> = Item::new("config");

/// Storage for distribution history (latest snapshot per property)
pub const DISTRIBUTION_SNAPSHOTS: cw_storage_plus::Map<u64, DistributionSnapshot> = 
    cw_storage_plus::Map::new("distribution_snapshots");

/// Storage for tracking total distributions for statistics
pub const TOTAL_DISTRIBUTED: Item<Uint128> = Item::new("total_distributed");
