/// TokenEstate shared utilities and types
/// 
/// This crate provides common functionality used across all TokenEstate smart contracts,
/// including shared message types, event emission helpers, error handling, and validation utilities.
/// 
/// # Modules
/// 
/// * `msg` - Shared message types and structures
/// * `events` - Event emission helpers for consistent logging
/// * `error` - Unified error handling across contracts
/// 
/// # Examples
/// 
/// ```rust
/// use contracts_utils::msg::{PropertyId, BasisPoints, CoinLike};
/// use contracts_utils::events::event_property_created;
/// use contracts_utils::error::ContractError;
/// use cosmwasm_std::{Addr, Uint128};
/// 
/// // Create a property ID
/// let property_id = PropertyId::new("downtown-office-001".to_string())?;
/// 
/// // Work with basis points for fees
/// let fee = BasisPoints::new(250)?; // 2.5%
/// let fee_amount = fee.apply_to(Uint128::from(10000u128)); // 250
/// 
/// // Create coin-like structures
/// let rent_payment = CoinLike::new("uandr", Uint128::from(5000u128))?;
/// 
/// // Emit standardized events
/// let event = event_property_created(
///     property_id,
///     Addr::unchecked("andr1owner..."),
///     CoinLike::new("uandr", Uint128::from(1000000u128))?,
///     10000,
///     CoinLike::new("uandr", Uint128::from(100u128))?,
/// );
/// ```

pub mod msg;
pub mod events;
pub mod error;

#[cfg(test)]
mod test_compilation;

// Re-export commonly used types for convenience
pub use msg::{PropertyId, BasisPoints, CoinLike};
pub use error::{ContractError, ContractResult};
pub use events::{
    event_property_created, 
    event_rent_distributed, 
    event_share_minted,
    custom_event,
    add_metadata,
};

// Version information
pub const CONTRACT_NAME: &str = "contracts-utils";
pub const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");
