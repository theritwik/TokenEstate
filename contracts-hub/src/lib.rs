/// TokenEstate Contracts Hub
/// 
/// Central property orchestrator for the TokenEstate platform on Andromeda aOS.
/// This contract manages property creation, tokenization, and coordinates with
/// various Andromeda Decentralized Objects (ADOs) for complete real estate 
/// fractional ownership functionality.
/// 
/// # Key Features
/// 
/// * Property creation and ADO orchestration
/// * Primary share minting with payment collection
/// * Rent deposit and distribution coordination
/// * KYC/AML compliance gating
/// * Property management and metadata updates
/// 
/// # Architecture
/// 
/// The hub contract instantiates and coordinates the following ADOs for each property:
/// * CW721 ADO - NFT tokens representing property shares
/// * Weighted Splitter ADO - Proportional rent distribution
/// * Marketplace ADO - Secondary trading of shares
/// * Vesting ADO (optional) - Time-locked distributions
/// 
/// # Example Usage
/// 
/// ```rust
/// use contracts_hub::msg::{InstantiateMsg, ExecuteMsg};
/// use cosmwasm_std::{Addr, Coin, Uint128};
/// 
/// // Initialize the hub
/// let init_msg = InstantiateMsg {
///     admin: Addr::unchecked("andr1admin"),
///     modules: Some(modules_config),
/// };
/// 
/// // Create a new property
/// let create_msg = ExecuteMsg::CreateProperty {
///     name: "Downtown Office Complex".to_string(),
///     location: "123 Main St, New York".to_string(),
///     ipfs_cid: "QmPropertyMetadata123".to_string(),
///     total_shares: 10000,
///     price_per_share: Coin {
///         denom: "uandr".to_string(),
///         amount: Uint128::from(1000u128),
///     },
///     manager: Addr::unchecked("andr1manager"),
///     royalty_bps: 250, // 2.5%
///     collection_name: "Downtown Office Shares".to_string(),
///     collection_symbol: "DOS".to_string(),
///     enable_vesting: Some(false),
/// };
/// ```

pub mod contract;
pub mod execute;
pub mod query;
pub mod state;
pub mod msg;
pub mod ado_cw721;
pub mod allowlist;

#[cfg(test)]
pub mod tests;

// Re-export commonly used types
pub use contract::{instantiate, execute, query, migrate};
pub use msg::{InstantiateMsg, ExecuteMsg, QueryMsg, MigrateMsg};
pub use state::{Config, Property, Modules};

// Contract metadata
pub const CONTRACT_NAME: &str = "contracts-hub";
pub const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");
