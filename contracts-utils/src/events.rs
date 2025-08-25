use cosmwasm_std::{Addr, Event, Uint128, Attribute};
use crate::msg::{PropertyId, CoinLike};

/// Helper functions for emitting standardized events across TokenEstate contracts.
/// These functions ensure consistent event naming, attribute keys, and data formats.

/// Emits a standardized property creation event.
/// 
/// # Arguments
/// * `property_id` - Unique identifier for the created property
/// * `owner` - Address of the property owner
/// * `total_value` - Total valuation of the property
/// * `total_shares` - Total number of shares the property is divided into
/// * `share_price` - Price per individual share
/// 
/// # Returns
/// * `Event` - Formatted event ready to be added to Response
/// 
/// # Example
/// ```rust
/// use contracts_utils::events::event_property_created;
/// use contracts_utils::msg::{PropertyId, CoinLike};
/// use cosmwasm_std::{Addr, Uint128};
/// 
/// let event = event_property_created(
///     PropertyId::from("prop-001"),
///     Addr::unchecked("andr1owner..."),
///     CoinLike::new("uandr", Uint128::from(1000000u128)).unwrap(),
///     10000u64,
///     CoinLike::new("uandr", Uint128::from(100u128)).unwrap(),
/// );
/// ```
pub fn event_property_created(
    property_id: PropertyId,
    owner: Addr,
    total_value: CoinLike,
    total_shares: u64,
    share_price: CoinLike,
) -> Event {
    Event::new("property_created")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("owner", owner.to_string())
        .add_attribute("total_value_amount", total_value.amount.to_string())
        .add_attribute("total_value_denom", total_value.denom)
        .add_attribute("total_shares", total_shares.to_string())
        .add_attribute("share_price_amount", share_price.amount.to_string())
        .add_attribute("share_price_denom", share_price.denom)
        .add_attribute("action", "create_property")
}

/// Emits a standardized rent distribution event.
/// 
/// # Arguments
/// * `property_id` - Property for which rent is being distributed
/// * `total_amount` - Total amount of rent being distributed
/// * `distribution_date` - Block height or timestamp of distribution
/// * `recipients_count` - Number of token holders receiving distributions
/// 
/// # Returns
/// * `Event` - Formatted event ready to be added to Response
/// 
/// # Example
/// ```rust
/// use contracts_utils::events::event_rent_distributed;
/// use contracts_utils::msg::{PropertyId, CoinLike};
/// use cosmwasm_std::Uint128;
/// 
/// let event = event_rent_distributed(
///     PropertyId::from("prop-001"),
///     CoinLike::new("uandr", Uint128::from(5000u128)).unwrap(),
///     12345u64,
///     42u32,
/// );
/// ```
pub fn event_rent_distributed(
    property_id: PropertyId,
    total_amount: CoinLike,
    distribution_date: u64,
    recipients_count: u32,
) -> Event {
    Event::new("rent_distributed")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("total_amount", total_amount.amount.to_string())
        .add_attribute("total_denom", total_amount.denom)
        .add_attribute("distribution_date", distribution_date.to_string())
        .add_attribute("recipients_count", recipients_count.to_string())
        .add_attribute("action", "distribute_rent")
}

/// Emits a standardized rent distribution event (alternative signature for Coin + u64).
/// 
/// # Arguments
/// * `property_id` - Property for which rent is being distributed
/// * `recipients_count` - Number of token holders receiving distributions
/// * `total_amount` - Total amount of rent being distributed (as Coin)
/// * `snapshot_height` - Block height when snapshot was taken
/// 
/// # Returns
/// * `cosmwasm_std::Response` - Response with event attributes
pub fn event_rent_distributed(
    property_id: u64,
    recipients_count: u32,
    total_amount: &cosmwasm_std::Coin,
    snapshot_height: u64,
) -> cosmwasm_std::Response {
    cosmwasm_std::Response::new()
        .add_attribute("event_type", "rent_distributed")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("recipients_count", recipients_count.to_string())
        .add_attribute("total_amount", total_amount.amount.to_string())
        .add_attribute("total_denom", &total_amount.denom)
        .add_attribute("snapshot_height", snapshot_height.to_string())
        .add_attribute("action", "distribute_rent")
}

/// Emits a standardized share minting event.
/// 
/// # Arguments
/// * `property_id` - Property for which shares are being minted
/// * `recipient` - Address receiving the newly minted shares
/// * `token_id` - Unique identifier for the minted NFT token
/// * `shares_amount` - Number of shares represented by this token
/// * `purchase_price` - Amount paid for these shares
/// 
/// # Returns
/// * `Event` - Formatted event ready to be added to Response
/// 
/// # Example
/// ```rust
/// use contracts_utils::events::event_share_minted;
/// use contracts_utils::msg::{PropertyId, CoinLike};
/// use cosmwasm_std::{Addr, Uint128};
/// 
/// let event = event_share_minted(
///     PropertyId::from("prop-001"),
///     Addr::unchecked("andr1buyer..."),
///     "token-123".to_string(),
///     100u64,
///     CoinLike::new("uandr", Uint128::from(10000u128)).unwrap(),
/// );
/// ```
pub fn event_share_minted(
    property_id: PropertyId,
    recipient: Addr,
    token_id: String,
    shares_amount: u64,
    purchase_price: CoinLike,
) -> Event {
    Event::new("share_minted")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("recipient", recipient.to_string())
        .add_attribute("token_id", token_id)
        .add_attribute("shares_amount", shares_amount.to_string())
        .add_attribute("purchase_price_amount", purchase_price.amount.to_string())
        .add_attribute("purchase_price_denom", purchase_price.denom)
        .add_attribute("action", "mint_shares")
}

/// Emits a rent payment received event (for property income tracking).
/// 
/// # Arguments
/// * `property_id` - Property that received rent payment
/// * `amount` - Amount of rent received
/// * `payer` - Address of the rent payer (tenant or property manager)
/// * `payment_period` - Period this payment covers (e.g., "2024-01")
/// 
/// # Returns
/// * `Event` - Formatted event ready to be added to Response
pub fn event_rent_received(
    property_id: PropertyId,
    amount: CoinLike,
    payer: Addr,
    payment_period: String,
) -> Event {
    Event::new("rent_received")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("amount", amount.amount.to_string())
        .add_attribute("denom", amount.denom)
        .add_attribute("payer", payer.to_string())
        .add_attribute("payment_period", payment_period)
        .add_attribute("action", "receive_rent")
}

/// Emits a share transfer event (for secondary market tracking).
/// 
/// # Arguments
/// * `property_id` - Property whose shares are being transferred
/// * `token_id` - Token being transferred
/// * `from` - Previous owner address
/// * `to` - New owner address
/// * `shares_amount` - Number of shares being transferred
/// * `sale_price` - Optional sale price if this was a market transaction
/// 
/// # Returns
/// * `Event` - Formatted event ready to be added to Response
pub fn event_share_transferred(
    property_id: PropertyId,
    token_id: String,
    from: Addr,
    to: Addr,
    shares_amount: u64,
    sale_price: Option<CoinLike>,
) -> Event {
    let mut event = Event::new("share_transferred")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("token_id", token_id)
        .add_attribute("from", from.to_string())
        .add_attribute("to", to.to_string())
        .add_attribute("shares_amount", shares_amount.to_string())
        .add_attribute("action", "transfer_shares");
    
    if let Some(price) = sale_price {
        event = event
            .add_attribute("sale_price_amount", price.amount.to_string())
            .add_attribute("sale_price_denom", price.denom);
    }
    
    event
}

/// Emits a property valuation update event.
/// 
/// # Arguments
/// * `property_id` - Property being revalued
/// * `old_value` - Previous valuation
/// * `new_value` - New valuation
/// * `appraiser` - Address of the appraiser or oracle
/// * `appraisal_date` - Date of the appraisal
/// 
/// # Returns
/// * `Event` - Formatted event ready to be added to Response
pub fn event_property_revalued(
    property_id: PropertyId,
    old_value: CoinLike,
    new_value: CoinLike,
    appraiser: Addr,
    appraisal_date: u64,
) -> Event {
    Event::new("property_revalued")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("old_value_amount", old_value.amount.to_string())
        .add_attribute("old_value_denom", old_value.denom)
        .add_attribute("new_value_amount", new_value.amount.to_string())
        .add_attribute("new_value_denom", new_value.denom)
        .add_attribute("appraiser", appraiser.to_string())
        .add_attribute("appraisal_date", appraisal_date.to_string())
        .add_attribute("action", "revalue_property")
}

/// Helper function to create custom events with consistent formatting.
/// 
/// # Arguments
/// * `event_type` - Type of the event
/// * `attributes` - Vector of key-value pairs for event attributes
/// 
/// # Returns
/// * `Event` - Formatted event ready to be added to Response
/// 
/// # Example
/// ```rust
/// use contracts_utils::events::custom_event;
/// 
/// let event = custom_event(
///     "custom_action",
///     vec![
///         ("property_id", "prop-001"),
///         ("action", "maintenance_scheduled"),
///         ("date", "2024-12-25"),
///     ],
/// );
/// ```
pub fn custom_event(event_type: &str, attributes: Vec<(&str, &str)>) -> Event {
    let mut event = Event::new(event_type);
    
    for (key, value) in attributes {
        event = event.add_attribute(key, value);
    }
    
    event
}

/// Utility function to add common attributes to any event.
/// 
/// # Arguments
/// * `event` - The event to enhance
/// * `block_height` - Current block height
/// * `contract_address` - Address of the contract emitting the event
/// 
/// # Returns
/// * `Event` - Enhanced event with additional metadata
pub fn add_metadata(event: Event, block_height: u64, contract_address: &Addr) -> Event {
    event
        .add_attribute("block_height", block_height.to_string())
        .add_attribute("contract", contract_address.to_string())
        .add_attribute("timestamp", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::{Addr, Uint128};
    
    #[test]
    fn test_property_created_event() {
        let property_id = PropertyId::from("test-property");
        let owner = Addr::unchecked("andr1owner");
        let total_value = CoinLike::new("uandr", Uint128::from(1000000u128)).unwrap();
        let share_price = CoinLike::new("uandr", Uint128::from(100u128)).unwrap();
        
        let event = event_property_created(
            property_id.clone(),
            owner.clone(),
            total_value.clone(),
            10000,
            share_price.clone(),
        );
        
        assert_eq!(event.ty, "property_created");
        
        // Check that all expected attributes are present
        let attrs: std::collections::HashMap<String, String> = event.attributes
            .into_iter()
            .map(|attr| (attr.key, attr.value))
            .collect();
        
        assert_eq!(attrs.get("property_id"), Some(&property_id.to_string()));
        assert_eq!(attrs.get("owner"), Some(&owner.to_string()));
        assert_eq!(attrs.get("total_value_amount"), Some(&"1000000".to_string()));
        assert_eq!(attrs.get("total_shares"), Some(&"10000".to_string()));
        assert_eq!(attrs.get("action"), Some(&"create_property".to_string()));
    }
    
    #[test]
    fn test_rent_distributed_event() {
        let property_id = PropertyId::from("test-property");
        let amount = CoinLike::new("uandr", Uint128::from(5000u128)).unwrap();
        
        let event = event_rent_distributed(
            property_id.clone(),
            amount.clone(),
            12345,
            42,
        );
        
        assert_eq!(event.ty, "rent_distributed");
        
        let attrs: std::collections::HashMap<String, String> = event.attributes
            .into_iter()
            .map(|attr| (attr.key, attr.value))
            .collect();
        
        assert_eq!(attrs.get("property_id"), Some(&property_id.to_string()));
        assert_eq!(attrs.get("total_amount"), Some(&"5000".to_string()));
        assert_eq!(attrs.get("recipients_count"), Some(&"42".to_string()));
        assert_eq!(attrs.get("action"), Some(&"distribute_rent".to_string()));
    }
    
    #[test]
    fn test_share_minted_event() {
        let property_id = PropertyId::from("test-property");
        let recipient = Addr::unchecked("andr1buyer");
        let purchase_price = CoinLike::new("uandr", Uint128::from(10000u128)).unwrap();
        
        let event = event_share_minted(
            property_id.clone(),
            recipient.clone(),
            "token-123".to_string(),
            100,
            purchase_price.clone(),
        );
        
        assert_eq!(event.ty, "share_minted");
        
        let attrs: std::collections::HashMap<String, String> = event.attributes
            .into_iter()
            .map(|attr| (attr.key, attr.value))
            .collect();
        
        assert_eq!(attrs.get("property_id"), Some(&property_id.to_string()));
        assert_eq!(attrs.get("recipient"), Some(&recipient.to_string()));
        assert_eq!(attrs.get("token_id"), Some(&"token-123".to_string()));
        assert_eq!(attrs.get("shares_amount"), Some(&"100".to_string()));
        assert_eq!(attrs.get("action"), Some(&"mint_shares".to_string()));
    }
    
    #[test]
    fn test_custom_event() {
        let event = custom_event(
            "test_event",
            vec![
                ("key1", "value1"),
                ("key2", "value2"),
            ],
        );
        
        assert_eq!(event.ty, "test_event");
        assert_eq!(event.attributes.len(), 2);
    }
    
    #[test]
    fn test_add_metadata() {
        let base_event = Event::new("test");
        let contract_addr = Addr::unchecked("andr1contract");
        
        let enhanced_event = add_metadata(base_event, 12345, &contract_addr);
        
        let attrs: std::collections::HashMap<String, String> = enhanced_event.attributes
            .into_iter()
            .map(|attr| (attr.key, attr.value))
            .collect();
        
        assert_eq!(attrs.get("block_height"), Some(&"12345".to_string()));
        assert_eq!(attrs.get("contract"), Some(&contract_addr.to_string()));
        assert!(attrs.contains_key("timestamp"));
    }
}
