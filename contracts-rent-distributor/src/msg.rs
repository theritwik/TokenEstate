use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::{Addr, Coin, Uint128};
use crate::state::DistributionSnapshot;

/// Message to instantiate the rent distributor contract
#[cw_serde]
pub struct InstantiateMsg {
    /// Address of the contracts-hub that manages properties
    pub hub_addr: String,
    /// Address of the CW721 contract for property shares
    pub cw721_addr: String,
    /// Optional address of Weighted Splitter ADO for complex distributions
    pub splitter_addr: Option<String>,
    /// Minimum payout amount to avoid dust transfers (in lowest denomination)
    pub min_payout_amount: Uint128,
}

impl InstantiateMsg {
    pub fn validate(&self) -> Result<(), contracts_utils::ContractError> {
        if self.hub_addr.trim().is_empty() {
            return Err(contracts_utils::ContractError::InvalidInput {
                msg: "hub_addr cannot be empty".to_string(),
            });
        }
        if self.cw721_addr.trim().is_empty() {
            return Err(contracts_utils::ContractError::InvalidInput {
                msg: "cw721_addr cannot be empty".to_string(),
            });
        }
        if self.min_payout_amount.is_zero() {
            return Err(contracts_utils::ContractError::InvalidInput {
                msg: "min_payout_amount must be greater than 0".to_string(),
            });
        }
        Ok(())
    }
}

/// Execute messages for the rent distributor contract
#[cw_serde]
pub enum ExecuteMsg {
    /// Distribute rent to NFT holders for a specific property
    Distribute {
        /// Property ID to distribute rent for
        property_id: u64,
        /// Total amount to distribute
        total: Coin,
    },
    /// Update configuration (admin only)
    UpdateConfig {
        /// New hub address
        hub_addr: Option<String>,
        /// New CW721 address
        cw721_addr: Option<String>,
        /// New splitter address
        splitter_addr: Option<String>,
        /// New minimum payout amount
        min_payout_amount: Option<Uint128>,
    },
}

impl ExecuteMsg {
    pub fn validate(&self) -> Result<(), contracts_utils::ContractError> {
        match self {
            ExecuteMsg::Distribute { property_id: _, total } => {
                if total.amount.is_zero() {
                    return Err(contracts_utils::ContractError::InvalidInput {
                        msg: "total amount must be greater than 0".to_string(),
                    });
                }
                Ok(())
            }
            ExecuteMsg::UpdateConfig { min_payout_amount, .. } => {
                if let Some(amount) = min_payout_amount {
                    if amount.is_zero() {
                        return Err(contracts_utils::ContractError::InvalidInput {
                            msg: "min_payout_amount must be greater than 0".to_string(),
                        });
                    }
                }
                Ok(())
            }
        }
    }
}

/// Query messages for the rent distributor contract
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Get contract configuration
    #[returns(ConfigResponse)]
    Config {},
    /// Get distribution snapshot for a property
    #[returns(DistributionSnapshotResponse)]
    DistributionSnapshot { property_id: u64 },
    /// Get distribution history for a property with pagination
    #[returns(DistributionHistoryResponse)]
    DistributionHistory {
        property_id: Option<u64>,
        start_after: Option<u64>,
        limit: Option<u32>,
    },
    /// Get total distributed amount across all properties
    #[returns(TotalDistributedResponse)]
    TotalDistributed {},
    /// Preview distribution amounts for a property without executing
    #[returns(DistributionPreviewResponse)]
    DistributionPreview { 
        property_id: u64,
        total: Coin,
    },
}

/// Response for config query
#[cw_serde]
pub struct ConfigResponse {
    pub hub_addr: Addr,
    pub cw721_addr: Addr,
    pub splitter_addr: Option<Addr>,
    pub min_payout_amount: Uint128,
}

/// Response for distribution snapshot query
#[cw_serde]
pub struct DistributionSnapshotResponse {
    pub snapshot: Option<DistributionSnapshot>,
}

/// Response for distribution history query
#[cw_serde]
pub struct DistributionHistoryResponse {
    pub snapshots: Vec<(u64, DistributionSnapshot)>,
}

/// Response for total distributed query
#[cw_serde]
pub struct TotalDistributedResponse {
    pub total_distributed: Uint128,
}

/// Recipient information for distribution preview
#[cw_serde]
pub struct RecipientInfo {
    pub address: Addr,
    pub share_count: u64,
    pub payout_amount: Uint128,
}

/// Response for distribution preview query
#[cw_serde]
pub struct DistributionPreviewResponse {
    pub property_id: u64,
    pub total_amount: Coin,
    pub total_shares: u64,
    pub recipients: Vec<RecipientInfo>,
    pub filtered_recipients: u32, // Recipients below min_payout_amount
}
