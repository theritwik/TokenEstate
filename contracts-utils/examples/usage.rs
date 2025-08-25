/// Example usage of contracts-utils
/// 
/// This file demonstrates how to use the shared utilities in a smart contract context.

#[cfg(test)]
mod examples {
    use cosmwasm_std::{Addr, Uint128, Response};
    use contracts_utils::{
        PropertyId, BasisPoints, CoinLike,
        event_property_created, event_rent_distributed,
        ContractError, ContractResult,
    };

    /// Example: Creating a new property with validation and event emission
    fn example_create_property(
        owner: Addr,
        property_name: String,
        total_value: Uint128,
        total_shares: u64,
    ) -> ContractResult<Response> {
        // Validate and create property ID
        let property_id = PropertyId::new(property_name)?;
        
        // Calculate share price
        let share_price = CoinLike::new("uandr", total_value / Uint128::from(total_shares))?;
        let total_value_coin = CoinLike::new("uandr", total_value)?;
        
        // Create event
        let event = event_property_created(
            property_id.clone(),
            owner.clone(),
            total_value_coin,
            total_shares,
            share_price,
        );
        
        Ok(Response::new()
            .add_event(event)
            .add_attribute("action", "create_property")
            .add_attribute("property_id", property_id.to_string())
            .add_attribute("owner", owner.to_string()))
    }

    /// Example: Calculating and distributing rent with fees
    fn example_distribute_rent(
        property_id: PropertyId,
        total_rent: Uint128,
        management_fee_bp: u16,
        recipients_count: u32,
    ) -> ContractResult<Response> {
        // Calculate management fee
        let fee_rate = BasisPoints::new(management_fee_bp)?;
        let management_fee = fee_rate.apply_to(total_rent);
        let distributable_amount = total_rent - management_fee;
        
        // Create rent payment structure
        let rent_payment = CoinLike::new("uandr", distributable_amount)?;
        
        // Create distribution event
        let event = event_rent_distributed(
            property_id.clone(),
            rent_payment,
            12345u64, // block height or timestamp
            recipients_count,
        );
        
        Ok(Response::new()
            .add_event(event)
            .add_attribute("action", "distribute_rent")
            .add_attribute("property_id", property_id.to_string())
            .add_attribute("total_rent", total_rent.to_string())
            .add_attribute("management_fee", management_fee.to_string()))
    }

    /// Example: Error handling patterns
    fn example_error_handling(property_id: String) -> ContractResult<()> {
        // Validate property ID
        let _validated_id = PropertyId::new(property_id.clone())
            .map_err(|e| ContractError::invalid_input("property_id", e))?;
        
        // Simulate property lookup that might fail
        if property_id == "nonexistent" {
            return Err(ContractError::property_not_found(property_id));
        }
        
        // Simulate authorization check
        if property_id == "unauthorized" {
            return Err(ContractError::unauthorized("Only property owner can perform this action"));
        }
        
        Ok(())
    }

    #[test]
    fn test_property_creation_example() {
        let owner = Addr::unchecked("andr1owner123");
        let result = example_create_property(
            owner,
            "downtown-office-001".to_string(),
            Uint128::from(1000000u128),
            10000,
        );
        
        assert!(result.is_ok());
        let response = result.unwrap();
        assert!(!response.events.is_empty());
        assert_eq!(response.events[0].ty, "property_created");
    }

    #[test]
    fn test_rent_distribution_example() {
        let property_id = PropertyId::from("test-property");
        let result = example_distribute_rent(
            property_id,
            Uint128::from(10000u128),
            250, // 2.5% management fee
            50,  // 50 recipients
        );
        
        assert!(result.is_ok());
        let response = result.unwrap();
        assert!(!response.events.is_empty());
        assert_eq!(response.events[0].ty, "rent_distributed");
    }

    #[test]
    fn test_error_handling_example() {
        // Valid case
        assert!(example_error_handling("valid-property".to_string()).is_ok());
        
        // Invalid property ID
        assert!(example_error_handling("".to_string()).is_err());
        
        // Nonexistent property
        let result = example_error_handling("nonexistent".to_string());
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ContractError::PropertyNotFound { .. }));
        
        // Unauthorized access
        let result = example_error_handling("unauthorized".to_string());
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ContractError::Unauthorized { .. }));
    }

    #[test]
    fn test_basis_points_calculations() {
        // Test various fee calculations
        let fee_rates = vec![
            (100, 1.0),   // 1%
            (250, 2.5),   // 2.5%
            (500, 5.0),   // 5%
            (1000, 10.0), // 10%
        ];
        
        let amount = Uint128::from(100000u128);
        
        for (bp, expected_percentage) in fee_rates {
            let fee_rate = BasisPoints::new(bp).unwrap();
            let fee_amount = fee_rate.apply_to(amount);
            let expected_amount = Uint128::from((100000.0 * expected_percentage / 100.0) as u128);
            assert_eq!(fee_amount, expected_amount);
        }
    }

    #[test]
    fn test_coin_operations() {
        let rent1 = CoinLike::new("uandr", Uint128::from(5000u128)).unwrap();
        let rent2 = CoinLike::new("uandr", Uint128::from(3000u128)).unwrap();
        let fee = CoinLike::new("uandr", Uint128::from(200u128)).unwrap();
        
        // Total rent collection
        let total_rent = rent1.add(&rent2).unwrap();
        assert_eq!(total_rent.amount, Uint128::from(8000u128));
        
        // Net rent after fees
        let net_rent = total_rent.sub(&fee).unwrap();
        assert_eq!(net_rent.amount, Uint128::from(7800u128));
        
        // Test different denominations fail
        let usd_rent = CoinLike::new("uusd", Uint128::from(1000u128)).unwrap();
        assert!(rent1.add(&usd_rent).is_err());
    }
}
