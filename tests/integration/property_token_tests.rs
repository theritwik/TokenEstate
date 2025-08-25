use cosmwasm_std::{
    coins, from_json, Addr, Decimal, Uint128
};
use cw_multi_test::{App, ContractWrapper, Executor};

use property_token::{
    contract::{execute, instantiate, query},
    msg::{ExecuteMsg, InstantiateMsg, QueryMsg, PurchaseCostResponse},
    state::{PropertyInfo, PropertyStatus, TokenHolder, Config, YieldType},
    error::ContractError,
};

/**
 * Comprehensive integration tests for TokenEstate property tokenization contract
 * 
 * These tests verify the complete functionality of the smart contract,
 * including edge cases, error conditions, and complex workflows.
 * They ensure the contract behaves correctly in production scenarios.
 */

/// Test helper struct to manage contract interactions
struct TestSetup {
    app: App,
    contract_addr: Addr,
    admin: Addr,
    manager: Addr,
    user1: Addr,
    user2: Addr,
}

impl TestSetup {
    /// Initialize a new test environment with deployed contract
    fn new() -> Self {
        let mut app = App::default();
        
        // Define test addresses
        let admin = Addr::unchecked("admin");
        let manager = Addr::unchecked("manager");
        let user1 = Addr::unchecked("user1");
        let user2 = Addr::unchecked("user2");
        
        // Initialize balances for test users
        app.update_balance(&admin, coins(1_000_000_000_000, "uusd")).unwrap();
        app.update_balance(&manager, coins(1_000_000_000_000, "uusd")).unwrap();
        app.update_balance(&user1, coins(1_000_000_000_000, "uusd")).unwrap();
        app.update_balance(&user2, coins(1_000_000_000_000, "uusd")).unwrap();
        
        // Create contract wrapper
        let contract = ContractWrapper::new(execute, instantiate, query);
        let code_id = app.store_code(Box::new(contract));
        
        // Create test property info
        let property_info = PropertyInfo {
            property_id: "TEST-PROP-001".to_string(),
            name: "Luxury Downtown Apartment Complex".to_string(),
            address: "123 Main Street, New York, NY 10001".to_string(),
            total_value: Uint128::new(5_000_000_000_000), // $5M in micro-USD
            total_tokens: Uint128::new(5000),
            available_tokens: Uint128::new(5000),
            manager: manager.clone(),
            expected_yield: Decimal::percent(8), // 8% annual yield
            status: PropertyStatus::Active,
            metadata_uri: Some("ipfs://QmTestHash123".to_string()),
            created_at: 1640995200, // 2022-01-01
            updated_at: 1640995200,
        };
        
        // Create test configuration
        let config = Config {
            admin: admin.clone(),
            min_investment: Uint128::new(1_000_000_000), // $1,000 minimum
            max_ownership_percentage: Decimal::percent(20), // 20% max ownership
            platform_fee: Decimal::percent(2), // 2% platform fee
            registration_open: true,
            fee_recipient: admin.clone(),
        };
        
        // Instantiate contract
        let instantiate_msg = InstantiateMsg {
            property_info,
            config,
            initial_holders: None,
        };
        
        let contract_addr = app
            .instantiate_contract(
                code_id,
                manager.clone(),
                &instantiate_msg,
                &[],
                "TokenEstate Property Contract",
                None,
            )
            .unwrap();
        
        Self {
            app,
            contract_addr,
            admin,
            manager,
            user1,
            user2,
        }
    }
    
    /// Helper method to purchase tokens
    fn purchase_tokens(
        &mut self,
        buyer: &Addr,
        token_count: Uint128,
        max_amount: Uint128,
    ) -> Result<cosmwasm_std::Response, ContractError> {
        // First, calculate the required payment
        let cost_response: PurchaseCostResponse = self.app
            .wrap()
            .query_wasm_smart(
                &self.contract_addr,
                &QueryMsg::CalculatePurchaseCost { token_count },
            )
            .unwrap();
        
        // Execute purchase with payment
        let purchase_msg = ExecuteMsg::PurchaseTokens {
            token_count,
            max_amount,
        };
        
        let funds = coins(cost_response.total_cost.u128(), "uusd");
        
        self.app.execute_contract(
            buyer.clone(),
            self.contract_addr.clone(),
            &purchase_msg,
            &funds,
        )
        .map_err(|err| ContractError::operation_failed(err.to_string()))
    }
}

#[test]
fn test_contract_instantiation() {
    let setup = TestSetup::new();
    
    // Query property info to verify instantiation
    let property: PropertyInfo = setup.app
        .wrap()
        .query_wasm_smart(&setup.contract_addr, &QueryMsg::GetProperty {})
        .unwrap();
    
    assert_eq!(property.property_id, "TEST-PROP-001");
    assert_eq!(property.name, "Luxury Downtown Apartment Complex");
    assert_eq!(property.total_value, Uint128::new(5_000_000_000_000));
    assert_eq!(property.total_tokens, Uint128::new(5000));
    assert_eq!(property.available_tokens, Uint128::new(5000));
    assert_eq!(property.status, PropertyStatus::Active);
}

#[test]
fn test_purchase_cost_calculation() {
    let setup = TestSetup::new();
    
    // Test cost calculation for 100 tokens
    let cost_response: PurchaseCostResponse = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::CalculatePurchaseCost {
                token_count: Uint128::new(100),
            },
        )
        .unwrap();
    
    // Expected calculations:
    // Price per token = $5M / 5000 = $1000
    // Base cost = 100 * $1000 = $100,000 = 100_000_000_000 micro-USD
    // Platform fee = $100,000 * 2% = $2,000 = 2_000_000_000 micro-USD
    // Total cost = $102,000 = 102_000_000_000 micro-USD
    
    assert_eq!(cost_response.base_cost, Uint128::new(100_000_000_000));
    assert_eq!(cost_response.platform_fee, Uint128::new(2_000_000_000));
    assert_eq!(cost_response.total_cost, Uint128::new(102_000_000_000));
    assert!(!cost_response.exceeds_ownership_limit); // 2% < 20% limit
}

#[test]
fn test_ownership_limit_calculation() {
    let setup = TestSetup::new();
    
    // Test cost calculation for 1500 tokens (30% ownership)
    let cost_response: PurchaseCostResponse = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::CalculatePurchaseCost {
                token_count: Uint128::new(1500),
            },
        )
        .unwrap();
    
    assert!(cost_response.exceeds_ownership_limit); // 30% > 20% limit
}

#[test]
fn test_successful_token_purchase() {
    let mut setup = TestSetup::new();
    
    // Purchase 100 tokens
    let token_count = Uint128::new(100);
    let max_amount = Uint128::new(200_000_000_000); // $200k max (includes buffer)
    
    let result = setup.purchase_tokens(&setup.user1, token_count, max_amount);
    assert!(result.is_ok());
    
    // Verify token holder record
    let holder: Option<TokenHolder> = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetTokenHolder {
                holder: setup.user1.clone(),
            },
        )
        .unwrap();
    
    assert!(holder.is_some());
    let holder = holder.unwrap();
    assert_eq!(holder.token_count, token_count);
    assert_eq!(holder.invested_amount, Uint128::new(102_000_000_000));
    
    // Verify property state update
    let property: PropertyInfo = setup.app
        .wrap()
        .query_wasm_smart(&setup.contract_addr, &QueryMsg::GetProperty {})
        .unwrap();
    
    assert_eq!(property.available_tokens, Uint128::new(4900)); // 5000 - 100
}

#[test]
fn test_purchase_exceeds_availability() {
    let mut setup = TestSetup::new();
    
    // Try to purchase more tokens than available
    let token_count = Uint128::new(6000); // More than 5000 available
    let max_amount = Uint128::new(10_000_000_000_000);
    
    let result = setup.purchase_tokens(&setup.user1, token_count, max_amount);
    assert!(result.is_err());
}

#[test]
fn test_purchase_below_minimum() {
    let mut setup = TestSetup::new();
    
    // Try to purchase tokens below minimum investment ($1000)
    let token_count = Uint128::new(1); // Only $1000 worth (before fees)
    let max_amount = Uint128::new(2_000_000_000);
    
    let result = setup.purchase_tokens(&setup.user1, token_count, max_amount);
    assert!(result.is_err()); // Should fail due to minimum investment requirement
}

#[test]
fn test_multiple_purchases_ownership_limit() {
    let mut setup = TestSetup::new();
    
    // First purchase: 800 tokens (16% ownership)
    let result1 = setup.purchase_tokens(
        &setup.user1,
        Uint128::new(800),
        Uint128::new(1_000_000_000_000),
    );
    assert!(result1.is_ok());
    
    // Second purchase: 300 more tokens (would total 22% ownership)
    let result2 = setup.purchase_tokens(
        &setup.user1,
        Uint128::new(300),
        Uint128::new(500_000_000_000),
    );
    assert!(result2.is_err()); // Should fail due to ownership limit
}

#[test]
fn test_token_transfer() {
    let mut setup = TestSetup::new();
    
    // First, user1 purchases tokens
    let _ = setup.purchase_tokens(
        &setup.user1,
        Uint128::new(200),
        Uint128::new(300_000_000_000),
    );
    
    // Transfer 50 tokens to user2
    let transfer_msg = ExecuteMsg::TransferTokens {
        to: setup.user2.clone(),
        token_count: Uint128::new(50),
    };
    
    let result = setup.app.execute_contract(
        setup.user1.clone(),
        setup.contract_addr.clone(),
        &transfer_msg,
        &[],
    );
    assert!(result.is_ok());
    
    // Verify user1's balance
    let holder1: Option<TokenHolder> = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetTokenHolder {
                holder: setup.user1.clone(),
            },
        )
        .unwrap();
    assert_eq!(holder1.unwrap().token_count, Uint128::new(150));
    
    // Verify user2's balance
    let holder2: Option<TokenHolder> = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetTokenHolder {
                holder: setup.user2.clone(),
            },
        )
        .unwrap();
    assert_eq!(holder2.unwrap().token_count, Uint128::new(50));
}

#[test]
fn test_yield_distribution() {
    let mut setup = TestSetup::new();
    
    // Setup: Multiple users purchase tokens
    let _ = setup.purchase_tokens(
        &setup.user1,
        Uint128::new(300),
        Uint128::new(500_000_000_000),
    );
    let _ = setup.purchase_tokens(
        &setup.user2,
        Uint128::new(200),
        Uint128::new(300_000_000_000),
    );
    
    // Manager distributes yield
    let yield_amount = Uint128::new(50_000_000_000); // $50,000
    let distribute_msg = ExecuteMsg::DistributeYield {
        total_amount: yield_amount,
        period: "Q1 2024".to_string(),
        yield_type: YieldType::Rental,
        notes: Some("Monthly rental income".to_string()),
    };
    
    let funds = coins(yield_amount.u128(), "uusd");
    let result = setup.app.execute_contract(
        setup.manager.clone(),
        setup.contract_addr.clone(),
        &distribute_msg,
        &funds,
    );
    assert!(result.is_ok());
    
    // Verify yield was recorded for holders
    let holder1: Option<TokenHolder> = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetTokenHolder {
                holder: setup.user1.clone(),
            },
        )
        .unwrap();
    
    let holder2: Option<TokenHolder> = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetTokenHolder {
                holder: setup.user2.clone(),
            },
        )
        .unwrap();
    
    // Expected distribution:
    // Total tokens in circulation: 500
    // User1 has 300 tokens (60%), should receive $30,000
    // User2 has 200 tokens (40%), should receive $20,000
    
    assert_eq!(holder1.unwrap().total_yield_received, Uint128::new(30_000_000_000));
    assert_eq!(holder2.unwrap().total_yield_received, Uint128::new(20_000_000_000));
}

#[test]
fn test_property_status_updates() {
    let mut setup = TestSetup::new();
    
    // Manager updates property status
    let update_msg = ExecuteMsg::UpdateProperty {
        name: Some("Updated Property Name".to_string()),
        expected_yield: Some(Decimal::percent(9)), // Update to 9%
        status: Some(PropertyStatus::Suspended),
        metadata_uri: Some("ipfs://NewHash456".to_string()),
    };
    
    let result = setup.app.execute_contract(
        setup.manager.clone(),
        setup.contract_addr.clone(),
        &update_msg,
        &[],
    );
    assert!(result.is_ok());
    
    // Verify updates
    let property: PropertyInfo = setup.app
        .wrap()
        .query_wasm_smart(&setup.contract_addr, &QueryMsg::GetProperty {})
        .unwrap();
    
    assert_eq!(property.name, "Updated Property Name");
    assert_eq!(property.expected_yield, Decimal::percent(9));
    assert_eq!(property.status, PropertyStatus::Suspended);
    assert_eq!(property.metadata_uri, Some("ipfs://NewHash456".to_string()));
}

#[test]
fn test_contract_pause_functionality() {
    let mut setup = TestSetup::new();
    
    // Admin pauses the contract
    let pause_msg = ExecuteMsg::Pause {};
    let result = setup.app.execute_contract(
        setup.admin.clone(),
        setup.contract_addr.clone(),
        &pause_msg,
        &[],
    );
    assert!(result.is_ok());
    
    // Verify contract is paused
    let is_paused: bool = setup.app
        .wrap()
        .query_wasm_smart(&setup.contract_addr, &QueryMsg::IsPaused {})
        .unwrap();
    assert!(is_paused);
    
    // Try to purchase tokens while paused (should fail)
    let purchase_result = setup.purchase_tokens(
        &setup.user1,
        Uint128::new(100),
        Uint128::new(200_000_000_000),
    );
    assert!(purchase_result.is_err());
    
    // Admin unpauses the contract
    let unpause_msg = ExecuteMsg::Unpause {};
    let result = setup.app.execute_contract(
        setup.admin.clone(),
        setup.contract_addr.clone(),
        &unpause_msg,
        &[],
    );
    assert!(result.is_ok());
    
    // Verify contract is unpaused
    let is_paused: bool = setup.app
        .wrap()
        .query_wasm_smart(&setup.contract_addr, &QueryMsg::IsPaused {})
        .unwrap();
    assert!(!is_paused);
    
    // Now purchases should work again
    let purchase_result = setup.purchase_tokens(
        &setup.user1,
        Uint128::new(100),
        Uint128::new(200_000_000_000),
    );
    assert!(purchase_result.is_ok());
}

#[test]
fn test_unauthorized_operations() {
    let mut setup = TestSetup::new();
    
    // Non-manager tries to distribute yield
    let distribute_msg = ExecuteMsg::DistributeYield {
        total_amount: Uint128::new(1000_000_000),
        period: "Test".to_string(),
        yield_type: YieldType::Rental,
        notes: None,
    };
    
    let result = setup.app.execute_contract(
        setup.user1.clone(), // Not the manager
        setup.contract_addr.clone(),
        &distribute_msg,
        &coins(1000_000_000, "uusd"),
    );
    assert!(result.is_err());
    
    // Non-admin tries to pause contract
    let pause_msg = ExecuteMsg::Pause {};
    let result = setup.app.execute_contract(
        setup.user1.clone(), // Not the admin
        setup.contract_addr.clone(),
        &pause_msg,
        &[],
    );
    assert!(result.is_err());
}

#[test]
fn test_property_statistics() {
    let mut setup = TestSetup::new();
    
    // Setup some activity
    let _ = setup.purchase_tokens(
        &setup.user1,
        Uint128::new(1000),
        Uint128::new(1_500_000_000_000),
    );
    let _ = setup.purchase_tokens(
        &setup.user2,
        Uint128::new(500),
        Uint128::new(800_000_000_000),
    );
    
    // Query statistics
    let stats = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetPropertyStats {},
        )
        .unwrap();
    
    // Parse the response (exact structure depends on your implementation)
    // This is a placeholder for the actual assertion structure
    // You would verify things like:
    // - Total holders count
    // - Tokenization percentage
    // - Total raised amount
    // - etc.
}

/// Integration test for the complete investment workflow
#[test]
fn test_complete_investment_workflow() {
    let mut setup = TestSetup::new();
    
    // Step 1: Investor queries property information
    let property: PropertyInfo = setup.app
        .wrap()
        .query_wasm_smart(&setup.contract_addr, &QueryMsg::GetProperty {})
        .unwrap();
    assert_eq!(property.status, PropertyStatus::Active);
    
    // Step 2: Investor calculates investment cost
    let token_count = Uint128::new(250);
    let cost_response: PurchaseCostResponse = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::CalculatePurchaseCost { token_count },
        )
        .unwrap();
    assert!(!cost_response.exceeds_ownership_limit);
    
    // Step 3: Investor purchases tokens
    let purchase_result = setup.purchase_tokens(
        &setup.user1,
        token_count,
        cost_response.total_cost + Uint128::new(1_000_000), // Small buffer
    );
    assert!(purchase_result.is_ok());
    
    // Step 4: Verify investment is recorded
    let holder: Option<TokenHolder> = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetTokenHolder {
                holder: setup.user1.clone(),
            },
        )
        .unwrap();
    assert!(holder.is_some());
    assert_eq!(holder.unwrap().token_count, token_count);
    
    // Step 5: Property manager distributes yield
    let yield_amount = Uint128::new(25_000_000_000); // $25,000
    let distribute_msg = ExecuteMsg::DistributeYield {
        total_amount: yield_amount,
        period: "Q1 2024".to_string(),
        yield_type: YieldType::Rental,
        notes: Some("Quarterly rental income".to_string()),
    };
    
    let distribute_result = setup.app.execute_contract(
        setup.manager.clone(),
        setup.contract_addr.clone(),
        &distribute_msg,
        &coins(yield_amount.u128(), "uusd"),
    );
    assert!(distribute_result.is_ok());
    
    // Step 6: Verify yield was received
    let updated_holder: Option<TokenHolder> = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetTokenHolder {
                holder: setup.user1.clone(),
            },
        )
        .unwrap();
    assert!(updated_holder.unwrap().total_yield_received > Uint128::zero());
    
    // Step 7: Investor transfers some tokens
    let transfer_msg = ExecuteMsg::TransferTokens {
        to: setup.user2.clone(),
        token_count: Uint128::new(50),
    };
    
    let transfer_result = setup.app.execute_contract(
        setup.user1.clone(),
        setup.contract_addr.clone(),
        &transfer_msg,
        &[],
    );
    assert!(transfer_result.is_ok());
    
    // Step 8: Verify transfer completed successfully
    let final_holder1: Option<TokenHolder> = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetTokenHolder {
                holder: setup.user1.clone(),
            },
        )
        .unwrap();
    
    let final_holder2: Option<TokenHolder> = setup.app
        .wrap()
        .query_wasm_smart(
            &setup.contract_addr,
            &QueryMsg::GetTokenHolder {
                holder: setup.user2.clone(),
            },
        )
        .unwrap();
    
    assert_eq!(final_holder1.unwrap().token_count, Uint128::new(200));
    assert_eq!(final_holder2.unwrap().token_count, Uint128::new(50));
}
