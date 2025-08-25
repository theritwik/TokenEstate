use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};
use cosmwasm_std::{coins, from_json, Addr, Coin, Uint128};

use contracts_hub::contract::{instantiate, execute, query};
use contracts_hub::msg::{InstantiateMsg, ExecuteMsg, QueryMsg};
use contracts_hub::state::Modules;

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_full_property_creation_flow() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // 1. Instantiate the contract
        let admin = Addr::unchecked("andr1admin");
        let modules = Modules {
            cw721_code_id: 1,
            splitter_code_id: 2,
            marketplace_code_id: 3,
            vesting_code_id: Some(4),
            kernel_address: Addr::unchecked("andr1kernel"),
        };
        
        let init_msg = InstantiateMsg {
            admin: admin.clone(),
            modules: Some(modules),
        };
        
        let info = mock_info("creator", &[]);
        let res = instantiate(deps.as_mut(), env.clone(), info, init_msg).unwrap();
        assert_eq!(res.attributes.len(), 3);
        
        // 2. Create a property
        let create_msg = ExecuteMsg::CreateProperty {
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(100u128),
            },
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            collection_name: "Test Collection".to_string(),
            collection_symbol: "TEST".to_string(),
            enable_vesting: Some(false),
        };
        
        let info = mock_info(admin.as_str(), &[]);
        let res = execute(deps.as_mut(), env.clone(), info, create_msg).unwrap();
        
        // Verify property creation event
        assert!(res.attributes.iter().any(|attr| attr.key == "action" && attr.value == "create_property"));
        assert!(res.attributes.iter().any(|attr| attr.key == "property_id" && attr.value == "1"));
        
        // 3. Query the created property
        let query_msg = QueryMsg::GetProperty { property_id: 1 };
        let res = query(deps.as_ref(), env.clone(), query_msg).unwrap();
        let property_response: contracts_hub::msg::PropertyResponse = from_json(&res).unwrap();
        
        assert_eq!(property_response.property.id, 1);
        assert_eq!(property_response.property.name, "Test Property");
        assert_eq!(property_response.property.total_shares, 1000);
        assert_eq!(property_response.property.minted_shares, 0);
        
        // 4. Mint some shares
        let mint_msg = ExecuteMsg::MintPrimary {
            property_id: 1,
            quantity: 10,
        };
        
        let buyer_info = mock_info("andr1buyer", &coins(1000, "uandr")); // 10 * 100
        let res = execute(deps.as_mut(), env.clone(), buyer_info, mint_msg).unwrap();
        
        assert!(res.attributes.iter().any(|attr| attr.key == "action" && attr.value == "mint_primary"));
        assert!(res.attributes.iter().any(|attr| attr.key == "quantity" && attr.value == "10"));
        
        // 5. Query property stats after minting
        let stats_query = QueryMsg::GetPropertyStats { property_id: 1 };
        let res = query(deps.as_ref(), env.clone(), stats_query).unwrap();
        let stats_response: contracts_hub::msg::PropertyStatsResponse = from_json(&res).unwrap();
        
        assert_eq!(stats_response.minted_shares, 10);
        assert_eq!(stats_response.remaining_shares, 990);
        assert!(!stats_response.is_sold_out);
    }
    
    #[test]
    fn test_rent_deposit_and_distribution() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup: instantiate and create property
        let admin = Addr::unchecked("andr1admin");
        let manager = Addr::unchecked("andr1manager");
        
        let init_msg = InstantiateMsg {
            admin: admin.clone(),
            modules: None,
        };
        
        let info = mock_info("creator", &[]);
        instantiate(deps.as_mut(), env.clone(), info, init_msg).unwrap();
        
        let create_msg = ExecuteMsg::CreateProperty {
            name: "Rental Property".to_string(),
            location: "456 Rental Ave".to_string(),
            ipfs_cid: "QmRental456".to_string(),
            total_shares: 100,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(1000u128),
            },
            manager: manager.clone(),
            royalty_bps: 500,
            collection_name: "Rental Shares".to_string(),
            collection_symbol: "RENT".to_string(),
            enable_vesting: Some(true),
        };
        
        let info = mock_info(admin.as_str(), &[]);
        execute(deps.as_mut(), env.clone(), info, create_msg).unwrap();
        
        // Mint some shares first
        let mint_msg = ExecuteMsg::MintPrimary {
            property_id: 1,
            quantity: 50,
        };
        let buyer_info = mock_info("andr1buyer", &coins(50000, "uandr"));
        execute(deps.as_mut(), env.clone(), buyer_info, mint_msg).unwrap();
        
        // Deposit rent
        let deposit_msg = ExecuteMsg::DepositRent { property_id: 1 };
        let manager_info = mock_info(manager.as_str(), &coins(5000, "uandr"));
        let res = execute(deps.as_mut(), env.clone(), manager_info, deposit_msg).unwrap();
        
        assert!(res.attributes.iter().any(|attr| attr.key == "action" && attr.value == "deposit_rent"));
        assert!(res.attributes.iter().any(|attr| attr.key == "amount" && attr.value == "5000"));
        
        // Trigger distribution
        let distribute_msg = ExecuteMsg::DistributeRent { property_id: 1 };
        let admin_info = mock_info(admin.as_str(), &[]);
        let res = execute(deps.as_mut(), env.clone(), admin_info, distribute_msg).unwrap();
        
        assert!(res.attributes.iter().any(|attr| attr.key == "action" && attr.value == "distribute_rent"));
    }
    
    #[test]
    fn test_property_management_operations() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup
        let admin = Addr::unchecked("andr1admin");
        let manager = Addr::unchecked("andr1manager");
        
        let init_msg = InstantiateMsg {
            admin: admin.clone(),
            modules: None,
        };
        
        let info = mock_info("creator", &[]);
        instantiate(deps.as_mut(), env.clone(), info, init_msg).unwrap();
        
        let create_msg = ExecuteMsg::CreateProperty {
            name: "Managed Property".to_string(),
            location: "789 Managed Blvd".to_string(),
            ipfs_cid: "QmManaged789".to_string(),
            total_shares: 500,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(200u128),
            },
            manager: manager.clone(),
            royalty_bps: 300,
            collection_name: "Managed Shares".to_string(),
            collection_symbol: "MGD".to_string(),
            enable_vesting: None,
        };
        
        let info = mock_info(admin.as_str(), &[]);
        execute(deps.as_mut(), env.clone(), info, create_msg).unwrap();
        
        // Test KYC gate setting
        let kyc_msg = ExecuteMsg::SetKycGate {
            property_id: 1,
            allowlist_addr: Some(Addr::unchecked("andr1kyc")),
        };
        let manager_info = mock_info(manager.as_str(), &[]);
        let res = execute(deps.as_mut(), env.clone(), manager_info, kyc_msg).unwrap();
        
        assert!(res.attributes.iter().any(|attr| attr.key == "kyc_required" && attr.value == "true"));
        
        // Test royalty update
        let royalty_msg = ExecuteMsg::SetRoyaltyBps {
            property_id: 1,
            bps: 400,
        };
        let admin_info = mock_info(admin.as_str(), &[]);
        let res = execute(deps.as_mut(), env.clone(), admin_info, royalty_msg).unwrap();
        
        assert!(res.attributes.iter().any(|attr| attr.key == "royalty_bps" && attr.value == "400"));
        
        // Test metadata update
        let metadata_msg = ExecuteMsg::UpdateMetadataCid {
            property_id: 1,
            ipfs_cid: "QmUpdatedMetadata".to_string(),
        };
        let manager_info = mock_info(manager.as_str(), &[]);
        let res = execute(deps.as_mut(), env.clone(), manager_info, metadata_msg).unwrap();
        
        assert!(res.attributes.iter().any(|attr| attr.key == "ipfs_cid" && attr.value == "QmUpdatedMetadata"));
        
        // Test property deactivation
        let deactivate_msg = ExecuteMsg::SetPropertyActive {
            property_id: 1,
            active: false,
        };
        let admin_info = mock_info(admin.as_str(), &[]);
        let res = execute(deps.as_mut(), env.clone(), admin_info, deactivate_msg).unwrap();
        
        assert!(res.attributes.iter().any(|attr| attr.key == "active" && attr.value == "false"));
    }
    
    #[test]
    fn test_query_operations() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup with multiple properties
        let admin = Addr::unchecked("andr1admin");
        
        let init_msg = InstantiateMsg {
            admin: admin.clone(),
            modules: None,
        };
        
        let info = mock_info("creator", &[]);
        instantiate(deps.as_mut(), env.clone(), info, init_msg).unwrap();
        
        // Create multiple properties
        for i in 1..=3 {
            let create_msg = ExecuteMsg::CreateProperty {
                name: format!("Property {}", i),
                location: format!("{} Property St", i),
                ipfs_cid: format!("QmProperty{}", i),
                total_shares: 1000 * i as u64,
                price_per_share: Coin {
                    denom: "uandr".to_string(),
                    amount: Uint128::from(100u128 * i as u128),
                },
                manager: Addr::unchecked("andr1manager"),
                royalty_bps: 250,
                collection_name: format!("Collection {}", i),
                collection_symbol: format!("PROP{}", i),
                enable_vesting: None,
            };
            
            let info = mock_info(admin.as_str(), &[]);
            execute(deps.as_mut(), env.clone(), info, create_msg).unwrap();
        }
        
        // Test list properties
        let list_query = QueryMsg::ListProperties {
            start_after: None,
            limit: Some(2),
        };
        let res = query(deps.as_ref(), env.clone(), list_query).unwrap();
        let list_response: contracts_hub::msg::PropertiesResponse = from_json(&res).unwrap();
        
        assert_eq!(list_response.properties.len(), 2);
        assert_eq!(list_response.properties[0].id, 1);
        assert_eq!(list_response.properties[1].id, 2);
        
        // Test pagination
        let list_query = QueryMsg::ListProperties {
            start_after: Some(2),
            limit: None,
        };
        let res = query(deps.as_ref(), env.clone(), list_query).unwrap();
        let list_response: contracts_hub::msg::PropertiesResponse = from_json(&res).unwrap();
        
        assert_eq!(list_response.properties.len(), 1);
        assert_eq!(list_response.properties[0].id, 3);
        
        // Test platform stats
        let stats_query = QueryMsg::GetPlatformStats {};
        let res = query(deps.as_ref(), env.clone(), stats_query).unwrap();
        let stats_response: contracts_hub::msg::PlatformStatsResponse = from_json(&res).unwrap();
        
        assert_eq!(stats_response.total_properties, 3);
        assert_eq!(stats_response.active_properties, 3);
        
        // Test projected payout
        let payout_query = QueryMsg::ProjectedPayout {
            property_id: 1,
            amount: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(1000u128),
            },
        };
        let res = query(deps.as_ref(), env.clone(), payout_query).unwrap();
        let payout_response: contracts_hub::msg::PayoutResponse = from_json(&res).unwrap();
        
        assert_eq!(payout_response.property_id, 1);
        assert_eq!(payout_response.total_rent.amount, Uint128::from(1000u128));
    }
    
    #[test]
    fn test_error_conditions() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup
        let admin = Addr::unchecked("andr1admin");
        
        let init_msg = InstantiateMsg {
            admin: admin.clone(),
            modules: None,
        };
        
        let info = mock_info("creator", &[]);
        instantiate(deps.as_mut(), env.clone(), info, init_msg).unwrap();
        
        // Test unauthorized property creation
        let create_msg = ExecuteMsg::CreateProperty {
            name: "Unauthorized Property".to_string(),
            location: "Unauthorized St".to_string(),
            ipfs_cid: "QmUnauth".to_string(),
            total_shares: 1000,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(100u128),
            },
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            collection_name: "Unauth Collection".to_string(),
            collection_symbol: "UNAUTH".to_string(),
            enable_vesting: None,
        };
        
        let unauthorized_info = mock_info("andr1unauthorized", &[]);
        let err = execute(deps.as_mut(), env.clone(), unauthorized_info, create_msg).unwrap_err();
        assert!(matches!(err, contracts_utils::ContractError::Unauthorized { .. }));
        
        // Test minting nonexistent property
        let mint_msg = ExecuteMsg::MintPrimary {
            property_id: 999,
            quantity: 10,
        };
        let buyer_info = mock_info("andr1buyer", &coins(1000, "uandr"));
        let err = execute(deps.as_mut(), env.clone(), buyer_info, mint_msg).unwrap_err();
        assert!(matches!(err, contracts_utils::ContractError::PropertyNotFound { .. }));
        
        // Test querying nonexistent property
        let query_msg = QueryMsg::GetProperty { property_id: 999 };
        let err = query(deps.as_ref(), env.clone(), query_msg).unwrap_err();
        assert!(err.to_string().contains("not found"));
    }
}
