use cosmwasm_std::StdError;
use thiserror::Error;

/// Unified error type for all TokenEstate smart contracts.
/// This provides consistent error handling and messaging across the platform.
#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    /// Standard CosmWasm errors (e.g., serialization, storage issues)
    #[error("{0}")]
    Std(#[from] StdError),

    /// Authorization and permission errors
    #[error("Unauthorized: {reason}")]
    Unauthorized { reason: String },

    /// Property-related errors
    #[error("Property not found: {property_id}")]
    PropertyNotFound { property_id: String },

    #[error("Property already exists: {property_id}")]
    PropertyAlreadyExists { property_id: String },

    #[error("Invalid property configuration: {reason}")]
    InvalidPropertyConfig { reason: String },

    #[error("Property is not active: {property_id}")]
    PropertyNotActive { property_id: String },

    /// Token and share-related errors
    #[error("Invalid share amount: {reason}")]
    InvalidShareAmount { reason: String },

    #[error("Insufficient shares: required {required}, available {available}")]
    InsufficientShares { required: u64, available: u64 },

    #[error("Invalid token ID: {token_id}")]
    InvalidTokenId { token_id: String },

    #[error("Token not found: {token_id}")]
    TokenNotFound { token_id: String },

    #[error("Token already exists: {token_id}")]
    TokenAlreadyExists { token_id: String },

    /// Financial and payment errors
    #[error("Insufficient funds: required {required}, sent {sent}")]
    InsufficientFunds { required: String, sent: String },

    #[error("Invalid payment amount: {reason}")]
    InvalidPaymentAmount { reason: String },

    #[error("Unsupported denomination: {denom}")]
    UnsupportedDenom { denom: String },

    #[error("Invalid price: {reason}")]
    InvalidPrice { reason: String },

    /// Distribution and yield errors
    #[error("No rent available for distribution")]
    NoRentAvailable,

    #[error("Distribution already executed for period: {period}")]
    DistributionAlreadyExecuted { period: String },

    #[error("Invalid distribution period: {period}")]
    InvalidDistributionPeriod { period: String },

    #[error("Distribution calculation failed: {reason}")]
    DistributionCalculationFailed { reason: String },

    /// Validation errors
    #[error("Invalid input: {field} - {reason}")]
    InvalidInput { field: String, reason: String },

    #[error("Missing required field: {field}")]
    MissingRequiredField { field: String },

    #[error("Invalid basis points: {value} (must be 0-10000)")]
    InvalidBasisPoints { value: u16 },

    #[error("Invalid address format: {address}")]
    InvalidAddress { address: String },

    /// Contract state errors
    #[error("Contract is paused")]
    ContractPaused,

    #[error("Contract not initialized")]
    ContractNotInitialized,

    #[error("Invalid contract state: {reason}")]
    InvalidContractState { reason: String },

    /// ADO (Andromeda Decentralized Object) related errors
    #[error("ADO operation failed: {reason}")]
    AdoOperationFailed { reason: String },

    #[error("ADO not found: {ado_type}")]
    AdoNotFound { ado_type: String },

    #[error("Invalid ADO configuration: {reason}")]
    InvalidAdoConfig { reason: String },

    #[error("ADO communication error: {reason}")]
    AdoCommunicationError { reason: String },

    /// Marketplace and trading errors
    #[error("Invalid listing: {reason}")]
    InvalidListing { reason: String },

    #[error("Listing not found: {listing_id}")]
    ListingNotFound { listing_id: String },

    #[error("Listing expired: {listing_id}")]
    ListingExpired { listing_id: String },

    #[error("Cannot purchase own listing")]
    CannotPurchaseOwnListing,

    /// Time and scheduling errors
    #[error("Invalid timestamp: {timestamp}")]
    InvalidTimestamp { timestamp: u64 },

    #[error("Operation not allowed at this time: {reason}")]
    InvalidTiming { reason: String },

    #[error("Deadline exceeded: {deadline}")]
    DeadlineExceeded { deadline: u64 },

    /// IPFS and metadata errors
    #[error("Invalid IPFS hash: {hash}")]
    InvalidIpfsHash { hash: String },

    #[error("Metadata validation failed: {reason}")]
    MetadataValidationFailed { reason: String },

    #[error("Failed to store metadata: {reason}")]
    MetadataStorageFailed { reason: String },

    /// Migration and upgrade errors
    #[error("Invalid migration version: expected {expected}, got {actual}")]
    InvalidMigrationVersion { expected: String, actual: String },

    #[error("Migration not allowed: {reason}")]
    MigrationNotAllowed { reason: String },

    /// Custom business logic errors
    #[error("KYC verification required")]
    KycRequired,

    #[error("AML check failed: {reason}")]
    AmlCheckFailed { reason: String },

    #[error("Geographic restriction: operation not allowed in {region}")]
    GeographicRestriction { region: String },

    #[error("Accredited investor verification required")]
    AccreditedInvestorRequired,

    #[error("Investment limits exceeded: {reason}")]
    InvestmentLimitsExceeded { reason: String },

    /// Generic error for cases not covered above
    #[error("Operation failed: {reason}")]
    Generic { reason: String },
}

impl ContractError {
    /// Helper function to create an unauthorized error with a reason
    pub fn unauthorized<S: Into<String>>(reason: S) -> Self {
        Self::Unauthorized {
            reason: reason.into(),
        }
    }

    /// Helper function to create a property not found error
    pub fn property_not_found<S: Into<String>>(property_id: S) -> Self {
        Self::PropertyNotFound {
            property_id: property_id.into(),
        }
    }

    /// Helper function to create an insufficient funds error
    pub fn insufficient_funds<S: Into<String>>(required: S, sent: S) -> Self {
        Self::InsufficientFunds {
            required: required.into(),
            sent: sent.into(),
        }
    }

    /// Helper function to create an invalid input error
    pub fn invalid_input<S: Into<String>>(field: S, reason: S) -> Self {
        Self::InvalidInput {
            field: field.into(),
            reason: reason.into(),
        }
    }

    /// Helper function to create a generic error
    pub fn generic<S: Into<String>>(reason: S) -> Self {
        Self::Generic {
            reason: reason.into(),
        }
    }

    /// Helper function to create an ADO operation failed error
    pub fn ado_operation_failed<S: Into<String>>(reason: S) -> Self {
        Self::AdoOperationFailed {
            reason: reason.into(),
        }
    }

    /// Check if this is a recoverable error (client can retry)
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            ContractError::ContractPaused
                | ContractError::InvalidTiming { .. }
                | ContractError::AdoCommunicationError { .. }
        )
    }

    /// Check if this is a client error (4xx equivalent)
    pub fn is_client_error(&self) -> bool {
        matches!(
            self,
            ContractError::Unauthorized { .. }
                | ContractError::InvalidInput { .. }
                | ContractError::InvalidPaymentAmount { .. }
                | ContractError::InsufficientFunds { .. }
                | ContractError::PropertyNotFound { .. }
                | ContractError::TokenNotFound { .. }
                | ContractError::KycRequired
                | ContractError::AmlCheckFailed { .. }
                | ContractError::GeographicRestriction { .. }
                | ContractError::AccreditedInvestorRequired
        )
    }

    /// Check if this is a server error (5xx equivalent)
    pub fn is_server_error(&self) -> bool {
        matches!(
            self,
            ContractError::Std(_)
                | ContractError::ContractNotInitialized
                | ContractError::AdoOperationFailed { .. }
                | ContractError::MetadataStorageFailed { .. }
        )
    }

    /// Get error category for logging/monitoring
    pub fn category(&self) -> &'static str {
        match self {
            ContractError::Std(_) => "system",
            ContractError::Unauthorized { .. } => "authorization",
            ContractError::PropertyNotFound { .. }
            | ContractError::PropertyAlreadyExists { .. }
            | ContractError::InvalidPropertyConfig { .. }
            | ContractError::PropertyNotActive { .. } => "property",
            ContractError::InvalidShareAmount { .. }
            | ContractError::InsufficientShares { .. }
            | ContractError::InvalidTokenId { .. }
            | ContractError::TokenNotFound { .. }
            | ContractError::TokenAlreadyExists { .. } => "token",
            ContractError::InsufficientFunds { .. }
            | ContractError::InvalidPaymentAmount { .. }
            | ContractError::UnsupportedDenom { .. }
            | ContractError::InvalidPrice { .. } => "payment",
            ContractError::NoRentAvailable
            | ContractError::DistributionAlreadyExecuted { .. }
            | ContractError::InvalidDistributionPeriod { .. }
            | ContractError::DistributionCalculationFailed { .. } => "distribution",
            ContractError::InvalidInput { .. }
            | ContractError::MissingRequiredField { .. }
            | ContractError::InvalidBasisPoints { .. }
            | ContractError::InvalidAddress { .. } => "validation",
            ContractError::ContractPaused
            | ContractError::ContractNotInitialized
            | ContractError::InvalidContractState { .. } => "state",
            ContractError::AdoOperationFailed { .. }
            | ContractError::AdoNotFound { .. }
            | ContractError::InvalidAdoConfig { .. }
            | ContractError::AdoCommunicationError { .. } => "ado",
            ContractError::InvalidListing { .. }
            | ContractError::ListingNotFound { .. }
            | ContractError::ListingExpired { .. }
            | ContractError::CannotPurchaseOwnListing => "marketplace",
            ContractError::InvalidTimestamp { .. }
            | ContractError::InvalidTiming { .. }
            | ContractError::DeadlineExceeded { .. } => "timing",
            ContractError::InvalidIpfsHash { .. }
            | ContractError::MetadataValidationFailed { .. }
            | ContractError::MetadataStorageFailed { .. } => "metadata",
            ContractError::InvalidMigrationVersion { .. }
            | ContractError::MigrationNotAllowed { .. } => "migration",
            ContractError::KycRequired
            | ContractError::AmlCheckFailed { .. }
            | ContractError::GeographicRestriction { .. }
            | ContractError::AccreditedInvestorRequired
            | ContractError::InvestmentLimitsExceeded { .. } => "compliance",
            ContractError::Generic { .. } => "generic",
        }
    }
}

/// Result type alias for contract operations
pub type ContractResult<T> = Result<T, ContractError>;

/// Helper macro for creating validation errors
#[macro_export]
macro_rules! validation_error {
    ($field:expr, $reason:expr) => {
        ContractError::InvalidInput {
            field: $field.to_string(),
            reason: $reason.to_string(),
        }
    };
}

/// Helper macro for creating unauthorized errors
#[macro_export]
macro_rules! unauthorized {
    ($reason:expr) => {
        ContractError::Unauthorized {
            reason: $reason.to_string(),
        }
    };
}

/// Helper macro for creating generic errors
#[macro_export]
macro_rules! generic_error {
    ($reason:expr) => {
        ContractError::Generic {
            reason: $reason.to_string(),
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::StdError;

    #[test]
    fn test_error_creation_helpers() {
        let error = ContractError::unauthorized("test reason");
        assert!(matches!(error, ContractError::Unauthorized { .. }));

        let error = ContractError::property_not_found("prop-123");
        assert!(matches!(error, ContractError::PropertyNotFound { .. }));

        let error = ContractError::insufficient_funds("100uandr", "50uandr");
        assert!(matches!(error, ContractError::InsufficientFunds { .. }));
    }

    #[test]
    fn test_error_classification() {
        let client_error = ContractError::Unauthorized {
            reason: "test".to_string(),
        };
        assert!(client_error.is_client_error());
        assert!(!client_error.is_server_error());
        assert!(!client_error.is_recoverable());

        let server_error = ContractError::Std(StdError::generic_err("test"));
        assert!(!server_error.is_client_error());
        assert!(server_error.is_server_error());

        let recoverable_error = ContractError::ContractPaused;
        assert!(recoverable_error.is_recoverable());
    }

    #[test]
    fn test_error_categories() {
        assert_eq!(
            ContractError::PropertyNotFound {
                property_id: "test".to_string()
            }
            .category(),
            "property"
        );

        assert_eq!(
            ContractError::InsufficientFunds {
                required: "100".to_string(),
                sent: "50".to_string()
            }
            .category(),
            "payment"
        );

        assert_eq!(ContractError::KycRequired.category(), "compliance");
    }

    #[test]
    fn test_macros() {
        let error = validation_error!("amount", "must be positive");
        assert!(matches!(error, ContractError::InvalidInput { .. }));

        let error = unauthorized!("admin required");
        assert!(matches!(error, ContractError::Unauthorized { .. }));

        let error = generic_error!("something went wrong");
        assert!(matches!(error, ContractError::Generic { .. }));
    }

    #[test]
    fn test_std_error_conversion() {
        let std_error = StdError::generic_err("test error");
        let contract_error: ContractError = std_error.into();
        assert!(matches!(contract_error, ContractError::Std(_)));
    }

    #[test]
    fn test_error_display() {
        let error = ContractError::PropertyNotFound {
            property_id: "prop-123".to_string(),
        };
        let display_string = format!("{}", error);
        assert!(display_string.contains("Property not found: prop-123"));

        let error = ContractError::InsufficientShares {
            required: 100,
            available: 50,
        };
        let display_string = format!("{}", error);
        assert!(display_string.contains("required 100, available 50"));
    }
}
