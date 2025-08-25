use cosmwasm_std::{Addr, Binary, StdResult};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// CW1-style allowlist contract interface for KYC/AML compliance
/// This provides a simple whitelist mechanism for controlling access to property purchases.

/// Query message to check if an address is allowlisted
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AllowlistQueryMsg {
    /// Check if an address is in the allowlist
    IsAllowed { address: String },
    /// Get all allowlisted addresses (paginated)
    ListAllowed {
        start_after: Option<String>,
        limit: Option<u32>,
    },
    /// Get allowlist configuration
    Config {},
}

/// Execute message for managing the allowlist
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AllowlistExecuteMsg {
    /// Add addresses to the allowlist (admin only)
    AddToAllowlist { addresses: Vec<String> },
    /// Remove addresses from the allowlist (admin only)
    RemoveFromAllowlist { addresses: Vec<String> },
    /// Update admin (admin only)
    UpdateAdmin { new_admin: String },
}

/// Response for IsAllowed query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct IsAllowedResponse {
    /// Whether the address is allowlisted
    pub allowed: bool,
    /// Optional expiration timestamp if supported
    pub expires_at: Option<cosmwasm_std::Timestamp>,
}

/// Response for ListAllowed query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ListAllowedResponse {
    /// List of allowlisted addresses
    pub addresses: Vec<AllowlistEntry>,
}

/// Individual allowlist entry
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AllowlistEntry {
    /// Allowlisted address
    pub address: Addr,
    /// Optional expiration timestamp
    pub expires_at: Option<cosmwasm_std::Timestamp>,
    /// When the address was added
    pub added_at: u64,
}

/// Response for Config query
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AllowlistConfigResponse {
    /// Contract admin
    pub admin: Addr,
    /// Whether the allowlist is currently active
    pub active: bool,
    /// Total number of allowlisted addresses
    pub total_allowed: u64,
}

/// Helper function to query if an address is allowlisted
/// 
/// This function can be used by other contracts to check allowlist status
pub fn is_address_allowed(
    querier: &cosmwasm_std::QuerierWrapper,
    allowlist_contract: &Addr,
    address: &Addr,
) -> StdResult<bool> {
    let query_msg = AllowlistQueryMsg::IsAllowed {
        address: address.to_string(),
    };
    
    let response: IsAllowedResponse = querier.query_wasm_smart(
        allowlist_contract,
        &query_msg,
    )?;
    
    Ok(response.allowed)
}

/// Helper function to batch check multiple addresses
pub fn are_addresses_allowed(
    querier: &cosmwasm_std::QuerierWrapper,
    allowlist_contract: &Addr,
    addresses: &[Addr],
) -> StdResult<Vec<bool>> {
    let mut results = Vec::new();
    
    for address in addresses {
        let allowed = is_address_allowed(querier, allowlist_contract, address)?;
        results.push(allowed);
    }
    
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::{testing::mock_dependencies, Addr};
    
    #[test]
    fn test_allowlist_query_serialization() {
        let query = AllowlistQueryMsg::IsAllowed {
            address: "andr1user".to_string(),
        };
        
        let serialized = cosmwasm_std::to_json_binary(&query).unwrap();
        let deserialized: AllowlistQueryMsg = cosmwasm_std::from_json(&serialized).unwrap();
        
        assert_eq!(query, deserialized);
    }
    
    #[test]
    fn test_is_allowed_response() {
        let response = IsAllowedResponse {
            allowed: true,
            expires_at: None,
        };
        
        assert!(response.allowed);
        assert!(response.expires_at.is_none());
    }
    
    #[test]
    fn test_allowlist_entry() {
        let entry = AllowlistEntry {
            address: Addr::unchecked("andr1user"),
            expires_at: None,
            added_at: 12345,
        };
        
        assert_eq!(entry.address, Addr::unchecked("andr1user"));
        assert_eq!(entry.added_at, 12345);
    }
}
