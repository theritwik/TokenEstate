pub mod contract;
pub mod error;
pub mod msg;
pub mod state;
pub mod execute;
pub mod query;

// Re-export main types for easier importing
pub use crate::error::{ContractError, ContractResult};
pub use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg};
pub use crate::state::{PropertyInfo, PropertyStatus, TokenHolder, YieldDistribution, Config};
