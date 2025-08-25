#[cfg(test)]
mod compilation_tests {
    use super::*;
    use cosmwasm_std::{Addr, Uint128};
    
    /// Test that demonstrates all major types compile and work together
    #[test]
    fn test_full_integration_compilation() {
        // Test PropertyId creation and validation
        let property_id = PropertyId::new("test-property-001".to_string()).unwrap();
        assert_eq!(property_id.as_str(), "test-property-001");
        
        // Test BasisPoints calculations
        let fee_rate = BasisPoints::new(250).unwrap(); // 2.5%
        let total_amount = Uint128::from(10000u128);
        let fee_amount = fee_rate.apply_to(total_amount);
        assert_eq!(fee_amount, Uint128::from(250u128));
        
        // Test CoinLike operations
        let coin1 = CoinLike::new("uandr", Uint128::from(1000u128)).unwrap();
        let coin2 = CoinLike::new("uandr", Uint128::from(500u128)).unwrap();
        let sum = coin1.add(&coin2).unwrap();
        assert_eq!(sum.amount, Uint128::from(1500u128));
        
        // Test event creation
        let owner = Addr::unchecked("andr1owner123");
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
        assert!(!event.attributes.is_empty());
        
        // Test error creation
        let error = ContractError::property_not_found("nonexistent-property");
        assert!(matches!(error, ContractError::PropertyNotFound { .. }));
        
        // Test error classification
        assert!(error.is_client_error());
        assert_eq!(error.category(), "property");
    }
    
    /// Test that all validation functions work correctly
    #[test]
    fn test_validation_compilation() {
        // PropertyId validation
        assert!(PropertyId::new("".to_string()).is_err());
        assert!(PropertyId::new("valid-property_123".to_string()).is_ok());
        assert!(PropertyId::new("invalid@property".to_string()).is_err());
        
        // BasisPoints validation
        assert!(BasisPoints::new(10001).is_err());
        assert!(BasisPoints::new(5000).is_ok());
        
        // CoinLike validation
        assert!(CoinLike::new("", Uint128::from(100u128)).is_err());
        assert!(CoinLike::new("uandr", Uint128::zero()).is_err());
        assert!(CoinLike::new("uandr", Uint128::from(100u128)).is_ok());
    }
    
    /// Test error macro compilation
    #[test]
    fn test_error_macros_compilation() {
        let _validation_err = validation_error!("amount", "must be positive");
        let _auth_err = unauthorized!("admin required");
        let _generic_err = generic_error!("something failed");
        
        // All macros should compile without issues
    }
    
    /// Test common message types compilation
    #[test]
    fn test_common_messages_compilation() {
        use crate::msg::common::*;
        
        let property_response = PropertyResponse {
            property_id: PropertyId::from("test-property"),
        };
        
        let balance_response = BalanceResponse {
            address: Addr::unchecked("andr1user123"),
            balance: CoinLike::new("uandr", Uint128::from(1000u128)).unwrap(),
        };
        
        let pagination = PaginationParams::default();
        assert_eq!(pagination.limit, Some(30));
        
        // All structures should serialize/deserialize properly
        let _json = serde_json::to_string(&property_response).unwrap();
        let _json = serde_json::to_string(&balance_response).unwrap();
        let _json = serde_json::to_string(&pagination).unwrap();
    }
    
    /// Test all event functions compile
    #[test]
    fn test_all_events_compilation() {
        let property_id = PropertyId::from("test-prop");
        let addr = Addr::unchecked("andr1test");
        let coin = CoinLike::new("uandr", Uint128::from(1000u128)).unwrap();
        
        // Test all event functions
        let _event1 = event_property_created(
            property_id.clone(),
            addr.clone(), 
            coin.clone(),
            1000,
            coin.clone(),
        );
        
        let _event2 = event_rent_distributed(
            property_id.clone(),
            coin.clone(),
            12345,
            10,
        );
        
        let _event3 = event_share_minted(
            property_id.clone(),
            addr.clone(),
            "token-123".to_string(),
            100,
            coin.clone(),
        );
        
        let _event4 = event_rent_received(
            property_id.clone(),
            coin.clone(),
            addr.clone(),
            "2024-01".to_string(),
        );
        
        let _event5 = event_share_transferred(
            property_id.clone(),
            "token-123".to_string(),
            addr.clone(),
            addr.clone(),
            100,
            Some(coin.clone()),
        );
        
        let _event6 = event_property_revalued(
            property_id.clone(),
            coin.clone(),
            coin.clone(),
            addr.clone(),
            12345,
        );
        
        let _event7 = custom_event("test_event", vec![("key", "value")]);
        
        let _event8 = add_metadata(_event7, 12345, &addr);
        
        // All event functions should compile
    }
}

/// Integration test to verify the crate works as a dependency
#[cfg(test)]
mod dependency_tests {
    use super::*;
    
    #[test]
    fn test_crate_exports() {
        // Test that all main exports are accessible
        let _property_id: PropertyId = PropertyId::from("test");
        let _basis_points: BasisPoints = BasisPoints::from(100);
        let _coin: CoinLike = CoinLike::zero("uandr");
        let _error: ContractError = ContractError::generic("test");
        
        // Test that commonly used functions are accessible
        let event = event_property_created(
            PropertyId::from("test"),
            Addr::unchecked("andr1test"),
            CoinLike::zero("uandr"),
            1000,
            CoinLike::zero("uandr"),
        );
        
        assert_eq!(event.ty, "property_created");
    }
}
