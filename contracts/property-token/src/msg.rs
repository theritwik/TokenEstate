use cosmwasm_schema::{cw_serde, QueryResponses};
use cosmwasm_std::{Addr, Decimal, Uint128};
use crate::state::{PropertyInfo, PropertyStatus, TokenHolder, YieldDistribution, Config};

/// Message sent to instantiate the property token contract
/// 
/// This initializes a new property tokenization contract with the specified
/// configuration. Each property gets its own contract instance for isolation
/// and easier management.
#[cw_serde]
pub struct InstantiateMsg {
    /// Initial property information
    pub property_info: PropertyInfo,
    
    /// Contract configuration parameters
    pub config: Config,
    
    /// Optional initial token holders (for pre-sales or founder allocations)
    pub initial_holders: Option<Vec<TokenHolder>>,
}

/// Messages for executing contract state changes
/// 
/// These are the primary interactions users and administrators can have
/// with the property tokenization contract.
#[cw_serde]
pub enum ExecuteMsg {
    /// Purchase tokens for a property
    /// 
    /// Users call this to buy fractional ownership. The contract will:
    /// 1. Validate the purchase amount and availability
    /// 2. Check ownership limits to prevent concentration
    /// 3. Transfer tokens to the buyer
    /// 4. Update property and holder state
    PurchaseTokens {
        /// Number of tokens to purchase
        token_count: Uint128,
        /// Maximum amount willing to pay (slippage protection)
        max_amount: Uint128,
    },
    
    /// Transfer tokens between addresses
    /// 
    /// Allows secondary market trading of property tokens.
    /// The contract validates the transfer and updates holder records.
    TransferTokens {
        /// Recipient address
        to: Addr,
        /// Number of tokens to transfer
        token_count: Uint128,
    },
    
    /// Distribute yield to all token holders
    /// 
    /// Only callable by the property manager. Distributes rental income
    /// or other yields proportionally to all token holders.
    DistributeYield {
        /// Total amount to distribute
        total_amount: Uint128,
        /// Description of the distribution period
        period: String,
        /// Type of yield being distributed
        yield_type: crate::state::YieldType,
        /// Optional notes about this distribution
        notes: Option<String>,
    },
    
    /// Update property information
    /// 
    /// Allows the property manager to update certain property details
    /// like expected yield, status, or metadata URI.
    UpdateProperty {
        /// New property name (optional)
        name: Option<String>,
        /// New expected yield (optional)
        expected_yield: Option<Decimal>,
        /// New property status (optional)
        status: Option<PropertyStatus>,
        /// New metadata URI (optional)
        metadata_uri: Option<String>,
    },
    
    /// Update contract configuration
    /// 
    /// Only callable by admin. Allows updating platform parameters
    /// like fees, investment limits, etc.
    UpdateConfig {
        /// New admin address (optional)
        admin: Option<Addr>,
        /// New minimum investment amount (optional)
        min_investment: Option<Uint128>,
        /// New maximum ownership percentage (optional)
        max_ownership_percentage: Option<Decimal>,
        /// New platform fee percentage (optional)
        platform_fee: Option<Decimal>,
        /// Whether to allow new registrations (optional)
        registration_open: Option<bool>,
        /// New fee recipient address (optional)
        fee_recipient: Option<Addr>,
    },
    
    /// Emergency pause functionality
    /// 
    /// Allows admin to temporarily suspend all operations in case of
    /// security issues or required maintenance.
    Pause {},
    
    /// Resume operations after pause
    /// 
    /// Allows admin to re-enable operations after addressing issues.
    Unpause {},
}

/// Query messages for reading contract state
/// 
/// These allow users to retrieve information about properties,
/// holdings, and distributions without modifying state.
#[cw_serde]
#[derive(QueryResponses)]
pub enum QueryMsg {
    /// Get complete property information
    #[returns(PropertyInfo)]
    GetProperty {},
    
    /// Get information about a specific token holder
    #[returns(Option<TokenHolder>)]
    GetTokenHolder {
        /// Address of the holder to query
        holder: Addr,
    },
    
    /// Get all token holders for the property
    #[returns(Vec<TokenHolder>)]
    GetAllTokenHolders {
        /// Optional pagination start
        start_after: Option<Addr>,
        /// Maximum number of results to return
        limit: Option<u32>,
    },
    
    /// Get yield distribution history
    #[returns(Vec<YieldDistribution>)]
    GetYieldHistory {
        /// Optional start date filter (timestamp)
        start_date: Option<u64>,
        /// Optional end date filter (timestamp)
        end_date: Option<u64>,
        /// Optional pagination start
        start_after: Option<String>,
        /// Maximum number of results to return
        limit: Option<u32>,
    },
    
    /// Get a specific yield distribution by ID
    #[returns(Option<YieldDistribution>)]
    GetYieldDistribution {
        /// Distribution ID to query
        distribution_id: String,
    },
    
    /// Get contract configuration
    #[returns(Config)]
    GetConfig {},
    
    /// Calculate purchase cost for a given number of tokens
    #[returns(PurchaseCostResponse)]
    CalculatePurchaseCost {
        /// Number of tokens to calculate cost for
        token_count: Uint128,
    },
    
    /// Get total yield received by a specific holder
    #[returns(YieldSummaryResponse)]
    GetHolderYieldSummary {
        /// Address of the holder
        holder: Addr,
    },
    
    /// Get property statistics and analytics
    #[returns(PropertyStatsResponse)]
    GetPropertyStats {},
    
    /// Check if contract is currently paused
    #[returns(bool)]
    IsPaused {},
}

/// Response structure for purchase cost calculations
#[cw_serde]
pub struct PurchaseCostResponse {
    /// Base cost of the tokens (without fees)
    pub base_cost: Uint128,
    /// Platform fee amount
    pub platform_fee: Uint128,
    /// Total cost including fees
    pub total_cost: Uint128,
    /// Price per token
    pub price_per_token: Decimal,
    /// Whether the purchase would exceed ownership limits
    pub exceeds_ownership_limit: bool,
}

/// Response structure for holder yield summaries
#[cw_serde]
pub struct YieldSummaryResponse {
    /// Address of the holder
    pub holder: Addr,
    /// Number of tokens currently held
    pub token_count: Uint128,
    /// Ownership percentage
    pub ownership_percentage: Decimal,
    /// Total yield received to date
    pub total_yield_received: Uint128,
    /// Average yield per token
    pub average_yield_per_token: Decimal,
    /// Number of distributions received
    pub distribution_count: u64,
    /// Date of last distribution received
    pub last_distribution_date: Option<u64>,
}

/// Response structure for property statistics
#[cw_serde]
pub struct PropertyStatsResponse {
    /// Total number of unique token holders
    pub total_holders: u64,
    /// Percentage of tokens sold
    pub tokenization_percentage: Decimal,
    /// Total amount raised from token sales
    pub total_raised: Uint128,
    /// Total yield distributed to date
    pub total_yield_distributed: Uint128,
    /// Number of yield distributions made
    pub distribution_count: u64,
    /// Average holding size
    pub average_holding_size: Decimal,
    /// Date of last yield distribution
    pub last_distribution_date: Option<u64>,
    /// Current property valuation
    pub current_valuation: Uint128,
}
