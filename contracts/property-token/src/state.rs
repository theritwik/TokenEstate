use cosmwasm_schema::cw_serde;
use cosmwasm_std::{Addr, Decimal, Uint128};
use serde::{Deserialize, Serialize};
use cw_storage_plus::{Item, Map};

/// Core state structure for a tokenized property
/// 
/// This struct represents the fundamental information about a real estate property
/// that has been tokenized on the platform. Each property is uniquely identified
/// and contains comprehensive metadata for investor decision-making.
#[cw_serde]
pub struct PropertyInfo {
    /// Unique identifier for the property (e.g., "PROP-NYC-001")
    pub property_id: String,
    
    /// Human-readable name of the property
    pub name: String,
    
    /// Physical address of the property
    pub address: String,
    
    /// Total valuation of the property in USD (stored as micro-units)
    /// Example: $1,000,000 would be stored as 1_000_000_000_000
    pub total_value: Uint128,
    
    /// Total number of tokens representing this property
    /// This determines the granularity of fractional ownership
    pub total_tokens: Uint128,
    
    /// Number of tokens currently available for purchase
    /// Should always be <= total_tokens
    pub available_tokens: Uint128,
    
    /// Address of the property manager/administrator
    /// This entity is responsible for property management and maintenance
    pub manager: Addr,
    
    /// Expected annual yield as a percentage (stored as Decimal)
    /// Example: 8.5% yield would be stored as Decimal::percent(850) = 0.085
    pub expected_yield: Decimal,
    
    /// Current status of the property in the tokenization lifecycle
    pub status: PropertyStatus,
    
    /// Optional IPFS hash containing additional property documents
    /// Can include photos, legal documents, inspection reports, etc.
    pub metadata_uri: Option<String>,
    
    /// Timestamp when the property was listed (in nanoseconds since epoch)
    pub created_at: u64,
    
    /// Timestamp of the last update to property information
    pub updated_at: u64,
}

/// Enum representing the various states a property can be in
/// 
/// The property lifecycle follows a specific flow to ensure proper
/// due diligence and regulatory compliance.
#[cw_serde]
pub enum PropertyStatus {
    /// Property is under review by the platform
    /// No tokens can be purchased in this state
    UnderReview,
    
    /// Property has been approved and tokens are available for purchase
    /// This is the primary active state for investment
    Active,
    
    /// All tokens have been sold - property is fully tokenized
    /// No more token purchases possible, but trading may continue
    FullyTokenized,
    
    /// Property is temporarily suspended (e.g., under maintenance)
    /// Token trading may be limited during this state
    Suspended,
    
    /// Property has been permanently removed from the platform
    /// Typically due to sale of the underlying real estate
    Retired,
}

/// Information about a specific token holder's position
/// 
/// This tracks individual investor positions and is used for
/// yield distribution calculations and voting rights.
#[cw_serde]
pub struct TokenHolder {
    /// Address of the token holder
    pub holder: Addr,
    
    /// Number of tokens owned for this specific property
    pub token_count: Uint128,
    
    /// Total amount invested (in micro-USD)
    /// This helps calculate cost basis for tax purposes
    pub invested_amount: Uint128,
    
    /// Timestamp when tokens were first acquired
    pub first_acquired: u64,
    
    /// Timestamp of most recent token acquisition
    pub last_acquired: u64,
    
    /// Total yield received to date (in micro-USD)
    /// Tracked for reporting and tax purposes
    pub total_yield_received: Uint128,
}

/// Structure for yield distribution events
/// 
/// Each property periodically distributes rental income or other yields
/// to token holders proportional to their ownership percentage.
#[cw_serde]
pub struct YieldDistribution {
    /// Unique identifier for this distribution event
    pub distribution_id: String,
    
    /// Property this distribution relates to
    pub property_id: String,
    
    /// Total amount being distributed (in micro-USD)
    pub total_amount: Uint128,
    
    /// Amount distributed per token (calculated as total_amount / total_tokens)
    pub amount_per_token: Decimal,
    
    /// Distribution period (e.g., "Q1 2024", "January 2024")
    pub period: String,
    
    /// Type of yield being distributed
    pub yield_type: YieldType,
    
    /// Timestamp when distribution was executed
    pub distributed_at: u64,
    
    /// Optional notes about this distribution
    pub notes: Option<String>,
}

/// Types of yield that can be distributed to token holders
#[cw_serde]
pub enum YieldType {
    /// Regular rental income from tenants
    Rental,
    
    /// One-time bonus (e.g., from lease renewal, late fees)
    Bonus,
    
    /// Capital appreciation distribution (rare, typically on property sale)
    Capital,
    
    /// Tax refunds or other miscellaneous income
    Miscellaneous,
}

/// Configuration parameters for the property token contract
/// 
/// These settings control the behavior of the tokenization system
/// and can be updated by governance.
#[cw_serde]
pub struct Config {
    /// Address that can update contract configuration
    /// Typically a DAO or multi-sig wallet
    pub admin: Addr,
    
    /// Minimum investment amount in micro-USD
    /// Helps prevent spam and ensures meaningful investments
    pub min_investment: Uint128,
    
    /// Maximum percentage of a property that can be owned by a single entity
    /// Prevents concentration of ownership (e.g., 25% = Decimal::percent(2500))
    pub max_ownership_percentage: Decimal,
    
    /// Platform fee percentage taken on each transaction
    /// Example: 2.5% = Decimal::percent(250)
    pub platform_fee: Decimal,
    
    /// Whether new property registrations are currently allowed
    /// Can be disabled during maintenance or regulatory reviews
    pub registration_open: bool,
    
    /// Address where platform fees are sent
    pub fee_recipient: Addr,
}

impl PropertyInfo {
    /// Calculate the price per token based on total valuation
    /// 
    /// This helper method ensures consistent pricing calculations
    /// across the platform. Returns the price in micro-USD per token.
    pub fn price_per_token(&self) -> cosmwasm_std::StdResult<Decimal> {
        if self.total_tokens.is_zero() {
            return Err(cosmwasm_std::StdError::generic_err(
                "Cannot calculate price for property with zero tokens"
            ));
        }
        
        // Calculate price as total_value / total_tokens
        // Result is in micro-USD per token
        Ok(Decimal::from_ratio(self.total_value, self.total_tokens))
    }
    
    /// Calculate the ownership percentage for a given number of tokens
    /// 
    /// Returns a Decimal representing the percentage (0.0 to 1.0)
    pub fn ownership_percentage(&self, token_count: Uint128) -> Decimal {
        if self.total_tokens.is_zero() {
            return Decimal::zero();
        }
        
        Decimal::from_ratio(token_count, self.total_tokens)
    }
    
    /// Check if a property is available for investment
    /// 
    /// A property is investable if it's active and has available tokens
    pub fn is_investable(&self) -> bool {
        matches!(self.status, PropertyStatus::Active) 
            && !self.available_tokens.is_zero()
    }
    
    /// Calculate the total amount needed to purchase a specific number of tokens
    /// 
    /// Includes platform fees in the calculation
    pub fn calculate_purchase_amount(
        &self, 
        token_count: Uint128, 
        platform_fee: Decimal
    ) -> cosmwasm_std::StdResult<Uint128> {
        let price_per_token = self.price_per_token()?;
        let base_amount = price_per_token * token_count;
        let fee_amount = base_amount * platform_fee;
        
        Ok(base_amount + fee_amount)
    }
}

// Storage keys for contract state
/// Stores the main property information
pub const PROPERTY_INFO: Item<PropertyInfo> = Item::new("property_info");

/// Stores contract configuration
pub const CONFIG: Item<Config> = Item::new("config");

/// Maps token holder addresses to their holding information
pub const TOKEN_HOLDERS: Map<&Addr, TokenHolder> = Map::new("token_holders");

/// Maps distribution IDs to yield distribution records
pub const YIELD_DISTRIBUTIONS: Map<&str, YieldDistribution> = Map::new("yield_distributions");

/// Stores whether the contract is currently paused
pub const PAUSED: Item<bool> = Item::new("paused");

/// Counter for generating unique distribution IDs
pub const DISTRIBUTION_COUNTER: Item<u64> = Item::new("distribution_counter");
