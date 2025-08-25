use cosmwasm_std::StdError;
use thiserror::Error;

/// Custom error types for the property tokenization contract
/// 
/// These errors provide clear, actionable feedback to users and help
/// with debugging. Each error includes context about what went wrong
/// and often suggests how to fix the issue.
#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    /// Standard CosmWasm errors
    #[error("{0}")]
    Std(#[from] StdError),

    /// Unauthorized operation attempted
    #[error("Unauthorized: {action} can only be performed by {required_role}")]
    Unauthorized { 
        action: String, 
        required_role: String 
    },

    /// Property-related errors
    #[error("Property not found: {property_id}")]
    PropertyNotFound { property_id: String },

    #[error("Property is not available for investment. Status: {status}")]
    PropertyNotAvailable { status: String },

    #[error("Property has no available tokens for purchase")]
    NoAvailableTokens,

    /// Token purchase and transfer errors
    #[error("Insufficient tokens available. Requested: {requested}, Available: {available}")]
    InsufficientTokens { 
        requested: u128, 
        available: u128 
    },

    #[error("Purchase amount {amount} exceeds maximum allowed {max_amount}")]
    ExceedsMaxAmount { 
        amount: u128, 
        max_amount: u128 
    },

    #[error("Investment amount {amount} is below minimum required {min_amount}")]
    BelowMinInvestment { 
        amount: u128, 
        min_amount: u128 
    },

    #[error("Purchase would result in {resulting_percentage}% ownership, exceeding limit of {max_percentage}%")]
    ExceedsOwnershipLimit { 
        resulting_percentage: String,
        max_percentage: String
    },

    #[error("Cannot transfer {requested} tokens, holder only has {available}")]
    InsufficientBalance { 
        requested: u128, 
        available: u128 
    },

    #[error("Cannot transfer tokens to the same address")]
    SelfTransfer,

    /// Yield distribution errors
    #[error("Invalid yield distribution amount: {amount}")]
    InvalidYieldAmount { amount: u128 },

    #[error("Yield distribution {distribution_id} not found")]
    YieldDistributionNotFound { distribution_id: String },

    #[error("Cannot distribute yield: no token holders found")]
    NoTokenHolders,

    #[error("Yield distribution failed: insufficient contract balance")]
    InsufficientContractBalance,

    /// Configuration and validation errors
    #[error("Invalid configuration: {reason}")]
    InvalidConfig { reason: String },

    #[error("Invalid property data: {field} is required")]
    MissingPropertyField { field: String },

    #[error("Invalid price calculation: total tokens cannot be zero")]
    InvalidPriceCalculation,

    #[error("Property value must be greater than zero")]
    InvalidPropertyValue,

    #[error("Total tokens must be greater than zero")]
    InvalidTokenCount,

    #[error("Expected yield must be between 0% and 100%")]
    InvalidYieldPercentage,

    /// Operational errors
    #[error("Contract is currently paused")]
    ContractPaused,

    #[error("Registration of new properties is currently closed")]
    RegistrationClosed,

    #[error("Operation failed: {reason}")]
    OperationFailed { reason: String },

    /// State consistency errors
    #[error("State inconsistency detected: {description}")]
    StateInconsistency { description: String },

    #[error("Token holder {holder} not found")]
    TokenHolderNotFound { holder: String },

    #[error("Duplicate distribution ID: {distribution_id}")]
    DuplicateDistributionId { distribution_id: String },

    /// Query and pagination errors
    #[error("Invalid query parameters: {reason}")]
    InvalidQueryParams { reason: String },

    #[error("Pagination limit {limit} exceeds maximum allowed {max_limit}")]
    ExceedsPaginationLimit { 
        limit: u32, 
        max_limit: u32 
    },

    /// Mathematical and overflow errors
    #[error("Arithmetic overflow in calculation: {operation}")]
    ArithmeticOverflow { operation: String },

    #[error("Division by zero in calculation: {operation}")]
    DivisionByZero { operation: String },

    /// External integration errors
    #[error("Failed to interact with external service: {service}")]
    ExternalServiceError { service: String },

    #[error("Invalid IPFS hash format: {hash}")]
    InvalidIpfsHash { hash: String },
}

/// Helper type for contract results
pub type ContractResult<T> = Result<T, ContractError>;

impl ContractError {
    /// Create an unauthorized error with context
    pub fn unauthorized(action: impl Into<String>, required_role: impl Into<String>) -> Self {
        ContractError::Unauthorized {
            action: action.into(),
            required_role: required_role.into(),
        }
    }

    /// Create an invalid config error with reason
    pub fn invalid_config(reason: impl Into<String>) -> Self {
        ContractError::InvalidConfig {
            reason: reason.into(),
        }
    }

    /// Create an operation failed error with reason
    pub fn operation_failed(reason: impl Into<String>) -> Self {
        ContractError::OperationFailed {
            reason: reason.into(),
        }
    }

    /// Create a state inconsistency error
    pub fn state_inconsistency(description: impl Into<String>) -> Self {
        ContractError::StateInconsistency {
            description: description.into(),
        }
    }
}
