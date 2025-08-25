use cosmwasm_std::{
    coin, coins, to_json_binary, Addr, BankMsg, Coin, CosmosMsg, Empty, Uint128,
};
use cw721::{Cw721ExecuteMsg, Cw721QueryMsg, OwnerOfResponse, TokensResponse};
use cw721_base::msg::InstantiateMsg as Cw721InstantiateMsg;
use cw_multi_test::{App, Contract, ContractWrapper, Executor};

use contracts_rent_distributor::msg::{
    ConfigResponse, DistributionPreviewResponse, ExecuteMsg, InstantiateMsg, QueryMsg,
    TotalDistributedResponse,
};

/// Create CW721 contract for testing
fn cw721_contract() -> Box<dyn Contract<Empty>> {
    let contract = ContractWrapper::new(
        cw721_base::entry::execute,
        cw721_base::entry::instantiate,
        cw721_base::entry::query,
    );
    Box::new(contract)
}

/// Create rent distributor contract for testing
fn rent_distributor_contract() -> Box<dyn Contract<Empty>> {
    let contract = ContractWrapper::new(
        contracts_rent_distributor::contract::execute,
        contracts_rent_distributor::contract::instantiate,
        contracts_rent_distributor::contract::query,
    );
    Box::new(contract)
}

#[test]
fn test_rent_distribution_flow() {
    let mut app = App::default();

    // Store contract codes
    let cw721_code_id = app.store_code(cw721_contract());
    let distributor_code_id = app.store_code(rent_distributor_contract());

    // Set up test addresses
    let hub_addr = "hub_contract";
    let owner1 = "owner1";
    let owner2 = "owner2";  
    let owner3 = "owner3";

    // Fund the hub contract (for distribution)
    app.sudo(cw_multi_test::SudoMsg::Bank(
        cw_multi_test::BankSudo::Mint {
            to_address: hub_addr.to_string(),
            amount: coins(1_000_000, "ucoin"),
        },
    ))
    .unwrap();

    // Instantiate CW721 contract
    let cw721_addr = app
        .instantiate_contract(
            cw721_code_id,
            Addr::unchecked("admin"),
            &Cw721InstantiateMsg {
                name: "Property Shares".to_string(),
                symbol: "PROP".to_string(),
                minter: hub_addr.to_string(),
            },
            &[],
            "property-shares",
            None,
        )
        .unwrap();

    // Instantiate rent distributor
    let distributor_addr = app
        .instantiate_contract(
            distributor_code_id,
            Addr::unchecked("admin"),
            &InstantiateMsg {
                hub_addr: hub_addr.to_string(),
                cw721_addr: cw721_addr.to_string(),
                splitter_addr: None,
                min_payout_amount: Uint128::new(1000), // Minimum 1000 ucoin
            },
            &[],
            "rent-distributor",
            None,
        )
        .unwrap();

    // Mint 10 NFTs across 3 owners for property 1
    // Owner1: 3 shares (30%)
    for i in 1..=3 {
        app.execute_contract(
            Addr::unchecked(hub_addr),
            cw721_addr.clone(),
            &Cw721ExecuteMsg::Mint {
                token_id: format!("property_1_{}", i),
                owner: owner1.to_string(),
                token_uri: None,
                extension: Empty {},
            },
            &[],
        )
        .unwrap();
    }

    // Owner2: 4 shares (40%)
    for i in 4..=7 {
        app.execute_contract(
            Addr::unchecked(hub_addr),
            cw721_addr.clone(),
            &Cw721ExecuteMsg::Mint {
                token_id: format!("property_1_{}", i),
                owner: owner2.to_string(),
                token_uri: None,
                extension: Empty {},
            },
            &[],
        )
        .unwrap();
    }

    // Owner3: 3 shares (30%)
    for i in 8..=10 {
        app.execute_contract(
            Addr::unchecked(hub_addr),
            cw721_addr.clone(),
            &Cw721ExecuteMsg::Mint {
                token_id: format!("property_1_{}", i),
                owner: owner3.to_string(),
                token_uri: None,
                extension: Empty {},
            },
            &[],
        )
        .unwrap();
    }

    // Fund the distributor contract for rent distribution
    app.send_tokens(
        Addr::unchecked(hub_addr),
        distributor_addr.clone(),
        &coins(300_000, "ucoin"),
    )
    .unwrap();

    // Test distribution preview first
    let preview: DistributionPreviewResponse = app
        .wrap()
        .query_wasm_smart(
            &distributor_addr,
            &QueryMsg::DistributionPreview {
                property_id: 1,
                total: coin(300_000, "ucoin"),
            },
        )
        .unwrap();

    assert_eq!(preview.property_id, 1);
    assert_eq!(preview.total_shares, 10);
    assert_eq!(preview.recipients.len(), 3);
    assert_eq!(preview.filtered_recipients, 0);

    // Verify proportional distribution (30%, 40%, 30%)
    let owner1_payout = preview.recipients.iter()
        .find(|r| r.address == owner1)
        .unwrap().payout_amount;
    let owner2_payout = preview.recipients.iter()
        .find(|r| r.address == owner2)
        .unwrap().payout_amount;
    let owner3_payout = preview.recipients.iter()
        .find(|r| r.address == owner3)
        .unwrap().payout_amount;

    assert_eq!(owner1_payout, Uint128::new(90_000)); // 30% of 300,000
    assert_eq!(owner2_payout, Uint128::new(120_000)); // 40% of 300,000
    assert_eq!(owner3_payout, Uint128::new(90_000)); // 30% of 300,000

    // Execute the distribution
    let response = app
        .execute_contract(
            Addr::unchecked(hub_addr),
            distributor_addr.clone(),
            &ExecuteMsg::Distribute {
                property_id: 1,
                total: coin(300_000, "ucoin"),
            },
            &[],
        )
        .unwrap();

    // Verify response attributes
    let attributes = &response.events[1].attributes; // Skip the wasm event type
    assert!(attributes.iter().any(|attr| attr.key == "method" && attr.value == "distribute_rent"));
    assert!(attributes.iter().any(|attr| attr.key == "property_id" && attr.value == "1"));
    assert!(attributes.iter().any(|attr| attr.key == "recipient_count" && attr.value == "3"));
    assert!(attributes.iter().any(|attr| attr.key == "total_shares" && attr.value == "10"));

    // Check final balances
    let owner1_balance = app.wrap().query_balance(owner1, "ucoin").unwrap();
    let owner2_balance = app.wrap().query_balance(owner2, "ucoin").unwrap();
    let owner3_balance = app.wrap().query_balance(owner3, "ucoin").unwrap();

    assert_eq!(owner1_balance.amount, Uint128::new(90_000));
    assert_eq!(owner2_balance.amount, Uint128::new(120_000));
    assert_eq!(owner3_balance.amount, Uint128::new(90_000));

    // Check total distributed tracking
    let total_distributed: TotalDistributedResponse = app
        .wrap()
        .query_wasm_smart(&distributor_addr, &QueryMsg::TotalDistributed {})
        .unwrap();
    assert_eq!(total_distributed.total_distributed, Uint128::new(300_000));
}

#[test]
fn test_dust_filtering_and_min_payout() {
    let mut app = App::default();

    let cw721_code_id = app.store_code(cw721_contract());
    let distributor_code_id = app.store_code(rent_distributor_contract());

    let hub_addr = "hub_contract";
    let owner1 = "owner1";
    let owner2 = "owner2";

    // Fund the hub contract
    app.sudo(cw_multi_test::SudoMsg::Bank(
        cw_multi_test::BankSudo::Mint {
            to_address: hub_addr.to_string(),
            amount: coins(1_000_000, "ucoin"),
        },
    ))
    .unwrap();

    // Instantiate CW721 contract
    let cw721_addr = app
        .instantiate_contract(
            cw721_code_id,
            Addr::unchecked("admin"),
            &Cw721InstantiateMsg {
                name: "Property Shares".to_string(),
                symbol: "PROP".to_string(),
                minter: hub_addr.to_string(),
            },
            &[],
            "property-shares",
            None,
        )
        .unwrap();

    // Instantiate distributor with high minimum payout
    let distributor_addr = app
        .instantiate_contract(
            distributor_code_id,
            Addr::unchecked("admin"),
            &InstantiateMsg {
                hub_addr: hub_addr.to_string(),
                cw721_addr: cw721_addr.to_string(),
                splitter_addr: None,
                min_payout_amount: Uint128::new(50_000), // High minimum
            },
            &[],
            "rent-distributor",
            None,
        )
        .unwrap();

    // Mint tokens with very uneven distribution
    // Owner1: 99 shares
    for i in 1..=99 {
        app.execute_contract(
            Addr::unchecked(hub_addr),
            cw721_addr.clone(),
            &Cw721ExecuteMsg::Mint {
                token_id: format!("property_2_{}", i),
                owner: owner1.to_string(),
                token_uri: None,
                extension: Empty {},
            },
            &[],
        )
        .unwrap();
    }

    // Owner2: 1 share (will be below minimum)
    app.execute_contract(
        Addr::unchecked(hub_addr),
        cw721_addr.clone(),
        &Cw721ExecuteMsg::Mint {
            token_id: "property_2_100".to_string(),
            owner: owner2.to_string(),
            token_uri: None,
            extension: Empty {},
        },
        &[],
    )
    .unwrap();

    // Fund the distributor contract
    app.send_tokens(
        Addr::unchecked(hub_addr),
        distributor_addr.clone(),
        &coins(100_000, "ucoin"),
    )
    .unwrap();

    // Test distribution preview
    let preview: DistributionPreviewResponse = app
        .wrap()
        .query_wasm_smart(
            &distributor_addr,
            &QueryMsg::DistributionPreview {
                property_id: 2,
                total: coin(100_000, "ucoin"),
            },
        )
        .unwrap();

    assert_eq!(preview.total_shares, 100);
    assert_eq!(preview.recipients.len(), 1); // Only owner1 meets minimum
    assert_eq!(preview.filtered_recipients, 1); // Owner2 filtered out

    // Owner1 should get ~99% = 99,000 (above minimum)
    // Owner2 should get ~1% = 1,000 (below minimum of 50,000)
    let owner1_recipient = &preview.recipients[0];
    assert_eq!(owner1_recipient.address, owner1);
    assert_eq!(owner1_recipient.payout_amount, Uint128::new(99_000));

    // Execute distribution
    app.execute_contract(
        Addr::unchecked(hub_addr),
        distributor_addr.clone(),
        &ExecuteMsg::Distribute {
            property_id: 2,
            total: coin(100_000, "ucoin"),
        },
        &[],
    )
    .unwrap();

    // Check balances - only owner1 should receive payment
    let owner1_balance = app.wrap().query_balance(owner1, "ucoin").unwrap();
    let owner2_balance = app.wrap().query_balance(owner2, "ucoin").unwrap();

    assert_eq!(owner1_balance.amount, Uint128::new(99_000));
    assert_eq!(owner2_balance.amount, Uint128::zero()); // No payment due to minimum threshold
}

#[test]
fn test_zero_balance_handling() {
    let mut app = App::default();

    let cw721_code_id = app.store_code(cw721_contract());
    let distributor_code_id = app.store_code(rent_distributor_contract());

    let hub_addr = "hub_contract";

    // Instantiate CW721 contract
    let cw721_addr = app
        .instantiate_contract(
            cw721_code_id,
            Addr::unchecked("admin"),
            &Cw721InstantiateMsg {
                name: "Property Shares".to_string(),
                symbol: "PROP".to_string(),
                minter: hub_addr.to_string(),
            },
            &[],
            "property-shares",
            None,
        )
        .unwrap();

    // Instantiate rent distributor
    let distributor_addr = app
        .instantiate_contract(
            distributor_code_id,
            Addr::unchecked("admin"),
            &InstantiateMsg {
                hub_addr: hub_addr.to_string(),
                cw721_addr: cw721_addr.to_string(),
                splitter_addr: None,
                min_payout_amount: Uint128::new(1000),
            },
            &[],
            "rent-distributor",
            None,
        )
        .unwrap();

    // Try to distribute without any tokens
    let err = app
        .execute_contract(
            Addr::unchecked(hub_addr),
            distributor_addr.clone(),
            &ExecuteMsg::Distribute {
                property_id: 999,
                total: coin(100_000, "ucoin"),
            },
            &[],
        )
        .unwrap_err();

    // Should fail due to no token holders
    assert!(err.root_cause().to_string().contains("No token holders found"));
}

#[test]
fn test_unauthorized_distribution() {
    let mut app = App::default();

    let cw721_code_id = app.store_code(cw721_contract());
    let distributor_code_id = app.store_code(rent_distributor_contract());

    let hub_addr = "hub_contract";
    let attacker = "attacker";

    // Instantiate CW721 contract
    let cw721_addr = app
        .instantiate_contract(
            cw721_code_id,
            Addr::unchecked("admin"),
            &Cw721InstantiateMsg {
                name: "Property Shares".to_string(),
                symbol: "PROP".to_string(),
                minter: hub_addr.to_string(),
            },
            &[],
            "property-shares",
            None,
        )
        .unwrap();

    // Instantiate rent distributor
    let distributor_addr = app
        .instantiate_contract(
            distributor_code_id,
            Addr::unchecked("admin"),
            &InstantiateMsg {
                hub_addr: hub_addr.to_string(),
                cw721_addr: cw721_addr.to_string(),
                splitter_addr: None,
                min_payout_amount: Uint128::new(1000),
            },
            &[],
            "rent-distributor",
            None,
        )
        .unwrap();

    // Try to distribute from unauthorized address
    let err = app
        .execute_contract(
            Addr::unchecked(attacker),
            distributor_addr,
            &ExecuteMsg::Distribute {
                property_id: 1,
                total: coin(100_000, "ucoin"),
            },
            &[],
        )
        .unwrap_err();

    // Should fail due to unauthorized sender
    assert!(err.root_cause().to_string().contains("Only hub contract can distribute rent"));
}

#[test]
fn test_config_queries() {
    let mut app = App::default();

    let cw721_code_id = app.store_code(cw721_contract());
    let distributor_code_id = app.store_code(rent_distributor_contract());

    let hub_addr = "hub_contract";

    // Instantiate CW721 contract
    let cw721_addr = app
        .instantiate_contract(
            cw721_code_id,
            Addr::unchecked("admin"),
            &Cw721InstantiateMsg {
                name: "Property Shares".to_string(),
                symbol: "PROP".to_string(),
                minter: hub_addr.to_string(),
            },
            &[],
            "property-shares",
            None,
        )
        .unwrap();

    // Instantiate rent distributor
    let distributor_addr = app
        .instantiate_contract(
            distributor_code_id,
            Addr::unchecked("admin"),
            &InstantiateMsg {
                hub_addr: hub_addr.to_string(),
                cw721_addr: cw721_addr.to_string(),
                splitter_addr: None,
                min_payout_amount: Uint128::new(5000),
            },
            &[],
            "rent-distributor",
            None,
        )
        .unwrap();

    // Query config
    let config: ConfigResponse = app
        .wrap()
        .query_wasm_smart(&distributor_addr, &QueryMsg::Config {})
        .unwrap();

    assert_eq!(config.hub_addr, hub_addr);
    assert_eq!(config.cw721_addr, cw721_addr);
    assert_eq!(config.splitter_addr, None);
    assert_eq!(config.min_payout_amount, Uint128::new(5000));
}
