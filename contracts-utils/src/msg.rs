use cosmwasm_std::{Addr, Uint128};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Unique identifier for a property in the TokenEstate system.
/// This is used consistently across all contracts to reference specific real estate assets.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash, JsonSchema)]
pub struct PropertyId(pub String);

impl PropertyId {
    /// Creates a new PropertyId with validation
    /// 
    /// # Arguments
    /// * `id` - String identifier that must be non-empty and contain only alphanumeric characters, hyphens, and underscores
    /// 
    /// # Returns
    /// * `Result<PropertyId, String>` - Ok with PropertyId or Err with validation message
    pub fn new(id: String) -> Result<Self, String> {
        if id.is_empty() {
            return Err("Property ID cannot be empty".to_string());
        }
        
        if id.len() > 64 {
            return Err("Property ID cannot exceed 64 characters".to_string());
        }
        
        if !id.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return Err("Property ID can only contain alphanumeric characters, hyphens, and underscores".to_string());
        }
        
        Ok(PropertyId(id))
    }
    
    /// Returns the inner string value
    pub fn as_str(&self) -> &str {
        &self.0
    }
    
    /// Converts to owned String
    pub fn into_string(self) -> String {
        self.0
    }
}

impl std::fmt::Display for PropertyId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<String> for PropertyId {
    fn from(id: String) -> Self {
        PropertyId(id)
    }
}

impl From<&str> for PropertyId {
    fn from(id: &str) -> Self {
        PropertyId(id.to_string())
    }
}

/// Represents basis points (1/100th of a percent) for precise percentage calculations.
/// Used for fees, ownership percentages, and yield distributions.
/// 
/// # Examples
/// * 100 basis points = 1%
/// * 250 basis points = 2.5%
/// * 10000 basis points = 100%
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct BasisPoints(pub u16);

impl BasisPoints {
    /// Maximum basis points value (100%)
    pub const MAX: u16 = 10000;
    
    /// Zero basis points (0%)
    pub const ZERO: BasisPoints = BasisPoints(0);
    
    /// One hundred percent in basis points
    pub const ONE_HUNDRED_PERCENT: BasisPoints = BasisPoints(Self::MAX);
    
    /// Creates new BasisPoints with validation
    /// 
    /// # Arguments
    /// * `points` - Basis points value (0-10000)
    /// 
    /// # Returns
    /// * `Result<BasisPoints, String>` - Ok with BasisPoints or Err if value exceeds maximum
    pub fn new(points: u16) -> Result<Self, String> {
        if points > Self::MAX {
            return Err(format!("Basis points cannot exceed {} (100%)", Self::MAX));
        }
        Ok(BasisPoints(points))
    }
    
    /// Returns the raw basis points value
    pub fn value(&self) -> u16 {
        self.0
    }
    
    /// Converts basis points to decimal (e.g., 250 -> 0.025)
    pub fn to_decimal(&self) -> f64 {
        f64::from(self.0) / f64::from(Self::MAX)
    }
    
    /// Converts basis points to percentage (e.g., 250 -> 2.5)
    pub fn to_percentage(&self) -> f64 {
        f64::from(self.0) / 100.0
    }
    
    /// Applies this percentage to a Uint128 amount
    /// 
    /// # Arguments
    /// * `amount` - The amount to calculate percentage of
    /// 
    /// # Returns
    /// * `Uint128` - The calculated percentage amount
    pub fn apply_to(&self, amount: Uint128) -> Uint128 {
        amount * Uint128::from(self.0) / Uint128::from(Self::MAX)
    }
}

impl std::fmt::Display for BasisPoints {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}bp ({}%)", self.0, self.to_percentage())
    }
}

impl From<u16> for BasisPoints {
    fn from(points: u16) -> Self {
        BasisPoints(points)
    }
}

/// Represents a coin-like structure with denomination and amount.
/// Used for consistent token representation across contracts, compatible with CosmWasm Coin.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct CoinLike {
    /// The denomination of the token (e.g., "uandr", "uusd")
    pub denom: String,
    /// The amount of tokens
    pub amount: Uint128,
}

impl CoinLike {
    /// Creates a new CoinLike with validation
    /// 
    /// # Arguments
    /// * `denom` - Token denomination string
    /// * `amount` - Token amount
    /// 
    /// # Returns
    /// * `Result<CoinLike, String>` - Ok with CoinLike or Err with validation message
    pub fn new<S: Into<String>>(denom: S, amount: Uint128) -> Result<Self, String> {
        let denom = denom.into();
        
        if denom.is_empty() {
            return Err("Denomination cannot be empty".to_string());
        }
        
        if amount.is_zero() {
            return Err("Amount must be greater than zero".to_string());
        }
        
        Ok(CoinLike { denom, amount })
    }
    
    /// Creates a CoinLike with zero amount (useful for initialization)
    pub fn zero<S: Into<String>>(denom: S) -> Self {
        CoinLike {
            denom: denom.into(),
            amount: Uint128::zero(),
        }
    }
    
    /// Checks if the amount is zero
    pub fn is_zero(&self) -> bool {
        self.amount.is_zero()
    }
    
    /// Adds another CoinLike of the same denomination
    /// 
    /// # Arguments
    /// * `other` - Another CoinLike to add
    /// 
    /// # Returns
    /// * `Result<CoinLike, String>` - Ok with new CoinLike or Err if denominations don't match
    pub fn add(&self, other: &CoinLike) -> Result<CoinLike, String> {
        if self.denom != other.denom {
            return Err(format!(
                "Cannot add different denominations: {} and {}",
                self.denom, other.denom
            ));
        }
        
        Ok(CoinLike {
            denom: self.denom.clone(),
            amount: self.amount + other.amount,
        })
    }
    
    /// Subtracts another CoinLike of the same denomination
    /// 
    /// # Arguments
    /// * `other` - Another CoinLike to subtract
    /// 
    /// # Returns
    /// * `Result<CoinLike, String>` - Ok with new CoinLike or Err if denominations don't match or insufficient funds
    pub fn sub(&self, other: &CoinLike) -> Result<CoinLike, String> {
        if self.denom != other.denom {
            return Err(format!(
                "Cannot subtract different denominations: {} and {}",
                self.denom, other.denom
            ));
        }
        
        if self.amount < other.amount {
            return Err("Insufficient funds for subtraction".to_string());
        }
        
        Ok(CoinLike {
            denom: self.denom.clone(),
            amount: self.amount - other.amount,
        })
    }
}

impl std::fmt::Display for CoinLike {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.amount, self.denom)
    }
}

impl From<cosmwasm_std::Coin> for CoinLike {
    fn from(coin: cosmwasm_std::Coin) -> Self {
        CoinLike {
            denom: coin.denom,
            amount: coin.amount,
        }
    }
}

impl From<CoinLike> for cosmwasm_std::Coin {
    fn from(coin_like: CoinLike) -> Self {
        cosmwasm_std::Coin {
            denom: coin_like.denom,
            amount: coin_like.amount,
        }
    }
}

/// Common message types used across TokenEstate contracts
pub mod common {
    use super::*;
    
    /// Standard response for operations that return a property ID
    #[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
    pub struct PropertyResponse {
        pub property_id: PropertyId,
    }
    
    /// Standard response for operations that affect token balances
    #[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
    pub struct BalanceResponse {
        pub address: Addr,
        pub balance: CoinLike,
    }
    
    /// Standard pagination parameters
    #[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
    pub struct PaginationParams {
        pub start_after: Option<String>,
        pub limit: Option<u32>,
    }
    
    impl Default for PaginationParams {
        fn default() -> Self {
            Self {
                start_after: None,
                limit: Some(30), // Default limit
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::Uint128;
    
    #[test]
    fn test_property_id_validation() {
        // Valid IDs
        assert!(PropertyId::new("property-1".to_string()).is_ok());
        assert!(PropertyId::new("property_123".to_string()).is_ok());
        assert!(PropertyId::new("ABC123".to_string()).is_ok());
        
        // Invalid IDs
        assert!(PropertyId::new("".to_string()).is_err());
        assert!(PropertyId::new("property with spaces".to_string()).is_err());
        assert!(PropertyId::new("property@special".to_string()).is_err());
        assert!(PropertyId::new("a".repeat(65)).is_err());
    }
    
    #[test]
    fn test_basis_points_calculations() {
        let bp = BasisPoints::new(250).unwrap(); // 2.5%
        
        assert_eq!(bp.value(), 250);
        assert_eq!(bp.to_percentage(), 2.5);
        assert_eq!(bp.apply_to(Uint128::from(1000u128)), Uint128::from(25u128));
        
        // Test edge cases
        assert!(BasisPoints::new(10001).is_err());
        assert_eq!(BasisPoints::ZERO.apply_to(Uint128::from(1000u128)), Uint128::zero());
    }
    
    #[test]
    fn test_coin_like_operations() {
        let coin1 = CoinLike::new("uandr", Uint128::from(100u128)).unwrap();
        let coin2 = CoinLike::new("uandr", Uint128::from(50u128)).unwrap();
        let coin3 = CoinLike::new("uusd", Uint128::from(25u128)).unwrap();
        
        // Addition
        let sum = coin1.add(&coin2).unwrap();
        assert_eq!(sum.amount, Uint128::from(150u128));
        assert_eq!(sum.denom, "uandr");
        
        // Subtraction
        let diff = coin1.sub(&coin2).unwrap();
        assert_eq!(diff.amount, Uint128::from(50u128));
        
        // Different denominations should fail
        assert!(coin1.add(&coin3).is_err());
        assert!(coin1.sub(&coin3).is_err());
        
        // Insufficient funds should fail
        assert!(coin2.sub(&coin1).is_err());
    }
    
    #[test]
    fn test_coin_like_validation() {
        // Valid coin
        assert!(CoinLike::new("uandr", Uint128::from(100u128)).is_ok());
        
        // Invalid coins
        assert!(CoinLike::new("", Uint128::from(100u128)).is_err());
        assert!(CoinLike::new("uandr", Uint128::zero()).is_err());
        
        // Zero coin should work
        let zero_coin = CoinLike::zero("uandr");
        assert!(zero_coin.is_zero());
    }
}
