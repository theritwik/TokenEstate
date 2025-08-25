use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};
use cosmwasm_std::{
    coins, from_json, Addr, Coin, CosmosMsg, Decimal, DepsMut, MessageInfo, Response, StdError,
    Uint128, WasmMsg,
};

use crate::contract::{execute, instantiate, query};
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg};
use crate::state::{Config, Property, Modules};

// Test constants
const ADMIN: &str = "andr1admin";
const MANAGER: &str = "andr1manager";
const USER: &str = "andr1user";
const INVALID_USER: &str = "andr1invalid";

// Helper function to create default instantiate message
fn default_instantiate_msg() -> InstantiateMsg {
    InstantiateMsg {
        admin: Some(Addr::unchecked(ADMIN)),
        modules: Some(Modules {
            cw721_code_id: 1,
            splitter_code_id: 2,
            marketplace_code_id: 3,
            vesting_code_id: 4,
        }),
    }
}

// Helper function to create default property creation message
fn default_create_property_msg() -> ExecuteMsg {
    ExecuteMsg::CreateProperty {
        name: "Test Property".to_string(),
        location: "123 Test St".to_string(),
        ipfs_cid: "QmTestCID123".to_string(),
        total_shares: 1000,
        price_per_share: Coin {
            denom: "uandr".to_string(),
            amount: Uint128::from(1000000u128), // 1 ANDR
        },
        manager: Addr::unchecked(MANAGER),
        royalty_bps: 250, // 2.5%
        collection_name: "Test Property Shares".to_string(),
        collection_symbol: "TPS".to_string(),
        enable_vesting: Some(false),
    }
}

// Helper function to setup instantiated contract
fn setup_contract(deps: DepsMut) -> Result<Response, StdError> {
    let msg = default_instantiate_msg();
    let info = mock_info(ADMIN, &[]);
    instantiate(deps, mock_env(), info, msg)
}

#[cfg(test)]
mod hub_tests {
    use super::*;

    #[test]
    fn test_instantiate_success() {
        let mut deps = mock_dependencies();
        let res = setup_contract(deps.as_mut()).unwrap();
        
        assert_eq!(res.messages.len(), 0);
        assert_eq!(res.attributes.len(), 2);
        
        // Verify config is stored correctly
        let config: Config = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Config {}).unwrap()
        ).unwrap();
        
        assert_eq!(config.admin, Addr::unchecked(ADMIN));
        assert!(config.modules.is_some());
    }

    #[test]
    fn test_create_property_success() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        let msg = default_create_property_msg();
        let info = mock_info(ADMIN, &[]);
        let res = execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // Should create multiple ADO instances
        assert!(res.messages.len() >= 2); // At least CW721 and Splitter
        
        // Verify property is stored
        let properties: Vec<Property> = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Properties { 
                start_after: None, 
                limit: None 
            }).unwrap()
        ).unwrap();
        
        assert_eq!(properties.len(), 1);
        assert_eq!(properties[0].name, "Test Property");
        assert_eq!(properties[0].total_shares, 1000);
        assert_eq!(properties[0].available_shares, 1000);
    }

    #[test]
    fn test_create_property_unauthorized() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        let msg = default_create_property_msg();
        let info = mock_info(USER, &[]); // Non-admin user
        let err = execute(deps.as_mut(), mock_env(), info, msg).unwrap_err();

        assert!(err.to_string().contains("Unauthorized"));
    }

    #[test]
    fn test_create_property_invalid_royalty_bps() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        let mut msg = default_create_property_msg();
        if let ExecuteMsg::CreateProperty { royalty_bps, .. } = &mut msg {
            *royalty_bps = 10001; // Invalid: > 10000 (100%)
        }

        let info = mock_info(ADMIN, &[]);
        let err = execute(deps.as_mut(), mock_env(), info, msg).unwrap_err();

        assert!(err.to_string().contains("Royalty basis points cannot exceed 10000"));
    }

    #[test]
    fn test_create_property_zero_shares() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        let mut msg = default_create_property_msg();
        if let ExecuteMsg::CreateProperty { total_shares, .. } = &mut msg {
            *total_shares = 0;
        }

        let info = mock_info(ADMIN, &[]);
        let err = execute(deps.as_mut(), mock_env(), info, msg).unwrap_err();

        assert!(err.to_string().contains("Total shares must be greater than 0"));
    }

    #[test]
    fn test_mint_shares_success() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // First create a property
        let create_msg = default_create_property_msg();
        let info = mock_info(ADMIN, &[]);
        execute(deps.as_mut(), mock_env(), info, create_msg).unwrap();

        // Then mint shares
        let mint_msg = ExecuteMsg::MintShares {
            property_id: "property_1".to_string(),
            recipient: Addr::unchecked(USER),
            quantity: 10,
        };

        let payment = coins(10_000_000, "uandr"); // 10 ANDR for 10 shares
        let info = mock_info(USER, &payment);
        let res = execute(deps.as_mut(), mock_env(), info, mint_msg).unwrap();

        // Should have forwarded mint message to CW721
        assert!(res.messages.len() >= 1);
        
        // Verify property shares are updated
        let property: Property = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Property {
                property_id: "property_1".to_string()
            }).unwrap()
        ).unwrap();
        
        assert_eq!(property.available_shares, 990); // 1000 - 10
    }

    #[test]
    fn test_mint_shares_exceeds_total() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Create property with limited shares
        let create_msg = default_create_property_msg();
        let info = mock_info(ADMIN, &[]);
        execute(deps.as_mut(), mock_env(), info, create_msg).unwrap();

        // Try to mint more than total shares
        let mint_msg = ExecuteMsg::MintShares {
            property_id: "property_1".to_string(),
            recipient: Addr::unchecked(USER),
            quantity: 1001, // More than 1000 total
        };

        let payment = coins(1_001_000_000, "uandr");
        let info = mock_info(USER, &payment);
        let err = execute(deps.as_mut(), mock_env(), info, mint_msg).unwrap_err();

        assert!(err.to_string().contains("Cannot mint more than total shares"));
    }

    #[test]
    fn test_mint_shares_exceeds_available() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Create property
        let create_msg = default_create_property_msg();
        let info = mock_info(ADMIN, &[]);
        execute(deps.as_mut(), mock_env(), info, create_msg).unwrap();

        // Mint some shares first
        let mint_msg1 = ExecuteMsg::MintShares {
            property_id: "property_1".to_string(),
            recipient: Addr::unchecked(USER),
            quantity: 800,
        };
        let payment1 = coins(800_000_000, "uandr");
        let info1 = mock_info(USER, &payment1);
        execute(deps.as_mut(), mock_env(), info1, mint_msg1).unwrap();

        // Try to mint more than remaining available
        let mint_msg2 = ExecuteMsg::MintShares {
            property_id: "property_1".to_string(),
            recipient: Addr::unchecked("andr1user2"),
            quantity: 300, // Only 200 left available
        };
        let payment2 = coins(300_000_000, "uandr");
        let info2 = mock_info("andr1user2", &payment2);
        let err = execute(deps.as_mut(), mock_env(), info2, mint_msg2).unwrap_err();

        assert!(err.to_string().contains("Insufficient shares available"));
    }

    #[test]
    fn test_mint_shares_insufficient_payment() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Create property
        let create_msg = default_create_property_msg();
        let info = mock_info(ADMIN, &[]);
        execute(deps.as_mut(), mock_env(), info, create_msg).unwrap();

        // Try to mint with insufficient payment
        let mint_msg = ExecuteMsg::MintShares {
            property_id: "property_1".to_string(),
            recipient: Addr::unchecked(USER),
            quantity: 10,
        };

        let insufficient_payment = coins(5_000_000, "uandr"); // Only 5 ANDR for 10 shares
        let info = mock_info(USER, &insufficient_payment);
        let err = execute(deps.as_mut(), mock_env(), info, mint_msg).unwrap_err();

        assert!(err.to_string().contains("Insufficient payment"));
    }

    #[test]
    fn test_deposit_rent_success() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Create property first
        let create_msg = default_create_property_msg();
        let info = mock_info(ADMIN, &[]);
        execute(deps.as_mut(), mock_env(), info, create_msg).unwrap();

        // Deposit rent
        let deposit_msg = ExecuteMsg::DepositRent {
            property_id: "property_1".to_string(),
            distribution_type: "rental".to_string(),
        };

        let rent_payment = coins(5_000_000, "uandr"); // 5 ANDR rent
        let info = mock_info(MANAGER, &rent_payment);
        let res = execute(deps.as_mut(), mock_env(), info, deposit_msg).unwrap();

        // Should forward to splitter ADO
        assert!(res.messages.len() >= 1);
    }

    #[test]
    fn test_deposit_rent_zero_amount() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Create property
        let create_msg = default_create_property_msg();
        let info = mock_info(ADMIN, &[]);
        execute(deps.as_mut(), mock_env(), info, create_msg).unwrap();

        // Try to deposit zero rent
        let deposit_msg = ExecuteMsg::DepositRent {
            property_id: "property_1".to_string(),
            distribution_type: "rental".to_string(),
        };

        let zero_payment = vec![]; // No payment
        let info = mock_info(MANAGER, &zero_payment);
        let err = execute(deps.as_mut(), mock_env(), info, deposit_msg).unwrap_err();

        assert!(err.to_string().contains("Cannot distribute 0 amount"));
    }

    #[test]
    fn test_deposit_rent_unauthorized() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Create property
        let create_msg = default_create_property_msg();
        let info = mock_info(ADMIN, &[]);
        execute(deps.as_mut(), mock_env(), info, create_msg).unwrap();

        // Try to deposit rent as unauthorized user
        let deposit_msg = ExecuteMsg::DepositRent {
            property_id: "property_1".to_string(),
            distribution_type: "rental".to_string(),
        };

        let rent_payment = coins(5_000_000, "uandr");
        let info = mock_info(INVALID_USER, &rent_payment); // Not manager or admin
        let err = execute(deps.as_mut(), mock_env(), info, deposit_msg).unwrap_err();

        assert!(err.to_string().contains("Only property manager or admin can deposit rent"));
    }

    #[test]
    fn test_property_not_found() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Try to mint shares for non-existent property
        let mint_msg = ExecuteMsg::MintShares {
            property_id: "nonexistent".to_string(),
            recipient: Addr::unchecked(USER),
            quantity: 10,
        };

        let payment = coins(10_000_000, "uandr");
        let info = mock_info(USER, &payment);
        let err = execute(deps.as_mut(), mock_env(), info, mint_msg).unwrap_err();

        assert!(err.to_string().contains("Property not found"));
    }

    #[test]
    fn test_query_properties_pagination() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Create multiple properties
        for i in 1..=5 {
            let mut msg = default_create_property_msg();
            if let ExecuteMsg::CreateProperty { name, .. } = &mut msg {
                *name = format!("Property {}", i);
            }
            let info = mock_info(ADMIN, &[]);
            execute(deps.as_mut(), mock_env(), info, msg).unwrap();
        }

        // Test pagination with limit
        let properties: Vec<Property> = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Properties {
                start_after: None,
                limit: Some(3),
            }).unwrap()
        ).unwrap();

        assert_eq!(properties.len(), 3);

        // Test pagination with start_after
        let more_properties: Vec<Property> = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Properties {
                start_after: Some("property_3".to_string()),
                limit: Some(3),
            }).unwrap()
        ).unwrap();

        assert_eq!(more_properties.len(), 2); // Only 2 remaining after property_3
    }

    #[test]
    fn test_royalty_bps_boundary_values() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Test valid boundary value (exactly 10000)
        let mut valid_msg = default_create_property_msg();
        if let ExecuteMsg::CreateProperty { royalty_bps, .. } = &mut valid_msg {
            *royalty_bps = 10000; // Exactly 100%
        }

        let info = mock_info(ADMIN, &[]);
        let res = execute(deps.as_mut(), mock_env(), info, valid_msg);
        assert!(res.is_ok());

        // Test invalid boundary value (10001)
        let mut invalid_msg = default_create_property_msg();
        if let ExecuteMsg::CreateProperty { royalty_bps, name, .. } = &mut invalid_msg {
            *royalty_bps = 10001;
            *name = "Property 2".to_string(); // Different name to avoid conflicts
        }

        let info = mock_info(ADMIN, &[]);
        let err = execute(deps.as_mut(), mock_env(), info, invalid_msg).unwrap_err();
        assert!(err.to_string().contains("Royalty basis points cannot exceed 10000"));
    }

    #[test]
    fn test_manager_vs_admin_permissions() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Create property
        let create_msg = default_create_property_msg();
        let info = mock_info(ADMIN, &[]);
        execute(deps.as_mut(), mock_env(), info, create_msg).unwrap();

        // Test manager can deposit rent
        let deposit_msg = ExecuteMsg::DepositRent {
            property_id: "property_1".to_string(),
            distribution_type: "rental".to_string(),
        };
        let rent_payment = coins(5_000_000, "uandr");
        let manager_info = mock_info(MANAGER, &rent_payment);
        let res = execute(deps.as_mut(), mock_env(), manager_info, deposit_msg.clone());
        assert!(res.is_ok());

        // Test admin can also deposit rent
        let admin_info = mock_info(ADMIN, &rent_payment);
        let res = execute(deps.as_mut(), mock_env(), admin_info, deposit_msg);
        assert!(res.is_ok());
    }
}
