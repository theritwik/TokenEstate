use cosmwasm_std::{
    Addr, BankMsg, Coin, CosmosMsg, DepsMut, Env, MessageInfo, Response, SubMsg, Uint128, WasmMsg,
    Timestamp,
};

use crate::msg::ExecuteMsg;
use crate::state::{
    Config, Property, KycConfig, TransferLock, MarketplaceListing, CONFIG, PROPERTIES, KYC_CONFIGS, 
    PAUSED, TRANSFER_LOCKS, MARKETPLACE_LISTINGS, LOCKS_BY_PROPERTY, LISTINGS_BY_SELLER,
    get_next_property_id, load_property, increment_minted_shares, add_rent_to_property,
};
use crate::allowlist::{is_address_allowed};
use contracts_utils::{ContractError, event_property_created, event_share_minted, custom_event};

/// Create a new property and instantiate associated ADOs
pub fn create_property(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    name: String,
    location: String,
    ipfs_cid: String,
    total_shares: u64,
    price_per_share: Coin,
    manager: Addr,
    royalty_bps: u16,
    collection_name: String,
    collection_symbol: String,
    enable_vesting: bool,
) -> Result<Response, ContractError> {
    // Load configuration
    let config = CONFIG.load(deps.storage)?;
    
    // Check authorization - only admin can create properties
    if info.sender != config.admin {
        return Err(ContractError::unauthorized("Only admin can create properties"));
    }
    
    // Validate manager address
    deps.api.addr_validate(manager.as_str())?;
    
    // Get next property ID
    let property_id = get_next_property_id(deps.storage)?;
    
    // For now, we'll create placeholder addresses for the ADOs
    // In a real implementation, these would be instantiated via Andromeda's ADO factory
    let nft_addr = Addr::unchecked(format!("nft_contract_{}", property_id));
    let marketplace_addr = Addr::unchecked(format!("marketplace_contract_{}", property_id));
    let splitter_addr = Addr::unchecked(format!("splitter_contract_{}", property_id));
    let vesting_addr = if enable_vesting {
        Some(Addr::unchecked(format!("vesting_contract_{}", property_id)))
    } else {
        None
    };
    
    // Create property struct
    let property = Property {
        id: property_id,
        name: name.clone(),
        location: location.clone(),
        ipfs_cid: ipfs_cid.clone(),
        total_shares,
        minted_shares: 0,
        price_per_share: price_per_share.clone(),
        nft_addr: nft_addr.clone(),
        marketplace_addr: marketplace_addr.clone(),
        splitter_addr: splitter_addr.clone(),
        vesting_addr: vesting_addr.clone(),
        manager: manager.clone(),
        royalty_bps,
        is_active: true,
        total_rent_collected: Coin {
            denom: price_per_share.denom.clone(),
            amount: Uint128::zero(),
        },
        created_at: env.block.height,
    };
    
    // Save property to storage
    PROPERTIES.save(deps.storage, property_id, &property)?;
    
    // Create property creation event
    let property_value = Coin {
        denom: price_per_share.denom.clone(),
        amount: price_per_share.amount * Uint128::from(total_shares),
    };
    
    let event = event_property_created(
        contracts_utils::PropertyId::from(property_id.to_string()),
        info.sender.clone(),
        contracts_utils::CoinLike::from(property_value),
        total_shares,
        contracts_utils::CoinLike::from(price_per_share),
    );
    
    // In a real implementation, we would add SubMsgs to instantiate the ADOs
    // For now, we'll add placeholder attributes
    Ok(Response::new()
        .add_event(event)
        .add_attribute("action", "create_property")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("name", name)
        .add_attribute("manager", manager)
        .add_attribute("total_shares", total_shares.to_string())
        .add_attribute("nft_addr", nft_addr)
        .add_attribute("marketplace_addr", marketplace_addr)
        .add_attribute("splitter_addr", splitter_addr))
}

/// Mint primary shares to the sender (requires payment)
pub fn mint_primary(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    property_id: u64,
    quantity: u64,
) -> Result<Response, ContractError> {
    // Load property
    let property = load_property(deps.storage, property_id)?;
    
    // Check if property is active
    if !property.is_active {
        return Err(ContractError::PropertyNotActive {
            property_id: property_id.to_string(),
        });
    }
    
    // Check KYC allowlist if enabled for this property
    if let Ok(kyc_config) = KYC_CONFIGS.load(deps.storage, property_id) {
        if let Some(allowlist_addr) = kyc_config.allowlist_addr {
            // Query the allowlist contract to check if sender is allowed
            let is_allowed = is_address_allowed(
                &deps.querier,
                &allowlist_addr,
                &info.sender,
            )?;
            
            if !is_allowed {
                return Err(ContractError::Unauthorized {
                    reason: format!(
                        "Address {} is not in the KYC allowlist for property {}",
                        info.sender, property_id
                    ),
                });
            }
        }
    }
    
    // Calculate required payment
    let required_cost = property.calculate_purchase_cost(quantity)?;
    
    // Verify payment
    if info.funds.len() != 1 {
        return Err(ContractError::InvalidPaymentAmount {
            reason: "Exactly one coin type must be sent".to_string(),
        });
    }
    
    let sent_funds = &info.funds[0];
    if sent_funds.denom != required_cost.denom || sent_funds.amount != required_cost.amount {
        return Err(ContractError::insufficient_funds(
            format!("{}{}", required_cost.amount, required_cost.denom),
            format!("{}{}", sent_funds.amount, sent_funds.denom),
        ));
    }
    
    // Update minted shares count
    let updated_property = increment_minted_shares(deps.storage, property_id, quantity)?;
    
    // Generate token IDs for the minted shares
    let mut token_ids = Vec::new();
    let base_token_id = updated_property.minted_shares - quantity;
    for i in 0..quantity {
        token_ids.push(format!("{}_{}", property_id, base_token_id + i));
    }
    
    // Create share minted event
    let event = event_share_minted(
        contracts_utils::PropertyId::from(property_id.to_string()),
        info.sender.clone(),
        token_ids.join(","),
        quantity,
        contracts_utils::CoinLike::from(required_cost.clone()),
    );
    
    // In a real implementation, we would add a SubMsg to mint the actual NFTs
    // For now, we'll just return the response with the event
    Ok(Response::new()
        .add_event(event)
        .add_attribute("action", "mint_primary")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("buyer", info.sender)
        .add_attribute("quantity", quantity.to_string())
        .add_attribute("cost", format!("{}{}", required_cost.amount, required_cost.denom))
        .add_attribute("remaining_shares", updated_property.remaining_shares().to_string()))
}

/// Deposit rent for a property
pub fn deposit_rent(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    property_id: u64,
) -> Result<Response, ContractError> {
    // Load property
    let property = load_property(deps.storage, property_id)?;
    
    // Check authorization - only admin or property manager can deposit rent
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin && info.sender != property.manager {
        return Err(ContractError::unauthorized(
            "Only admin or property manager can deposit rent",
        ));
    }
    
    // Verify rent payment
    if info.funds.len() != 1 {
        return Err(ContractError::InvalidPaymentAmount {
            reason: "Exactly one coin type must be sent as rent".to_string(),
        });
    }
    
    let rent_payment = &info.funds[0];
    if rent_payment.amount.is_zero() {
        return Err(ContractError::InvalidPaymentAmount {
            reason: "Rent amount must be greater than zero".to_string(),
        });
    }
    
    // Update property's total rent collected
    let _updated_property = add_rent_to_property(deps.storage, property_id, rent_payment.clone())?;
    
    // Create rent deposit event
    let event = contracts_utils::custom_event(
        "rent_deposited",
        vec![
            ("property_id", &property_id.to_string()),
            ("amount", &rent_payment.amount.to_string()),
            ("denom", &rent_payment.denom),
            ("depositor", info.sender.as_str()),
            ("block_height", &env.block.height.to_string()),
        ],
    );
    
    // In a real implementation, we might forward funds to the rent distributor here
    // For now, we'll hold the funds and emit an event for later distribution
    Ok(Response::new()
        .add_event(event)
        .add_attribute("action", "deposit_rent")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("amount", rent_payment.amount)
        .add_attribute("denom", &rent_payment.denom))
}

/// Trigger rent distribution for a property
pub fn distribute_rent(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    property_id: u64,
) -> Result<Response, ContractError> {
    // Load property
    let property = load_property(deps.storage, property_id)?;
    
    // Check authorization - only admin or property manager can trigger distribution
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin && info.sender != property.manager {
        return Err(ContractError::unauthorized(
            "Only admin or property manager can trigger rent distribution",
        ));
    }
    
    // Check if there are any minted shares to distribute to
    if property.minted_shares == 0 {
        return Err(ContractError::NoRentAvailable);
    }
    
    // Create distribution event
    let event = custom_event(
        "rent_distribution_triggered",
        vec![
            ("property_id", &property_id.to_string()),
            ("nft_contract", property.nft_addr.as_str()),
            ("splitter_contract", property.splitter_addr.as_str()),
            ("total_shares", &property.minted_shares.to_string()),
            ("triggered_by", info.sender.as_str()),
        ],
    );
    
    // In a real implementation, we would call the rent-distributor contract here
    // with a SubMsg containing the snapshot specification
    Ok(Response::new()
        .add_event(event)
        .add_attribute("action", "distribute_rent")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("distributor", property.splitter_addr))
}

/// Set KYC allowlist for a property
pub fn set_kyc_gate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    property_id: u64,
    allowlist_addr: Option<Addr>,
) -> Result<Response, ContractError> {
    // Load property
    let property = load_property(deps.storage, property_id)?;
    
    // Check authorization - only admin or property manager
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin && info.sender != property.manager {
        return Err(ContractError::unauthorized(
            "Only admin or property manager can set KYC gate",
        ));
    }
    
    // Validate allowlist address if provided
    if let Some(ref addr) = allowlist_addr {
        deps.api.addr_validate(addr.as_str())?;
    }
    
    // Update KYC configuration
    let kyc_config = KycConfig {
        allowlist_addr: allowlist_addr.clone(),
        required: allowlist_addr.is_some(),
    };
    KYC_CONFIGS.save(deps.storage, property_id, &kyc_config)?;
    
    match allowlist_addr {
        Some(addr) => {
            Ok(Response::new()
                .add_attribute("action", "set_kyc_gate")
                .add_attribute("property_id", property_id.to_string())
                .add_attribute("allowlist_addr", addr)
                .add_attribute("kyc_required", "true"))
        }
        None => {
            Ok(Response::new()
                .add_attribute("action", "set_kyc_gate")
                .add_attribute("property_id", property_id.to_string())
                .add_attribute("kyc_required", "false"))
        }
    }
}

/// Update royalty basis points for a property
pub fn set_royalty_bps(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    property_id: u64,
    bps: u16,
) -> Result<Response, ContractError> {
    // Load property
    let property = load_property(deps.storage, property_id)?;
    
    // Check authorization - only admin or property manager
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin && info.sender != property.manager {
        return Err(ContractError::unauthorized(
            "Only admin or property manager can update royalty",
        ));
    }
    
    // Update property with new royalty
    PROPERTIES.update(deps.storage, property_id, |prop| match prop {
        Some(mut p) => {
            p.royalty_bps = bps;
            Ok(p)
        }
        None => Err(ContractError::property_not_found(property_id.to_string())),
    })?;
    
    Ok(Response::new()
        .add_attribute("action", "set_royalty_bps")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("royalty_bps", bps.to_string()))
}

/// Update property metadata IPFS CID
pub fn update_metadata_cid(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    property_id: u64,
    ipfs_cid: String,
) -> Result<Response, ContractError> {
    // Load property
    let property = load_property(deps.storage, property_id)?;
    
    // Check authorization - only property manager (more restrictive than admin for metadata)
    if info.sender != property.manager {
        return Err(ContractError::unauthorized(
            "Only property manager can update metadata",
        ));
    }
    
    // Update property with new IPFS CID
    PROPERTIES.update(deps.storage, property_id, |prop| match prop {
        Some(mut p) => {
            p.ipfs_cid = ipfs_cid.clone();
            Ok(p)
        }
        None => Err(ContractError::property_not_found(property_id.to_string())),
    })?;
    
    Ok(Response::new()
        .add_attribute("action", "update_metadata_cid")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("ipfs_cid", ipfs_cid))
}

/// Pause or unpause the contract
pub fn set_paused(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    paused: bool,
) -> Result<Response, ContractError> {
    // Check authorization - only admin
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin {
        return Err(ContractError::unauthorized("Only admin can pause/unpause contract"));
    }
    
    // Update pause state
    PAUSED.save(deps.storage, &paused)?;
    
    Ok(Response::new()
        .add_attribute("action", "set_paused")
        .add_attribute("paused", paused.to_string()))
}

/// Update contract admin
pub fn update_admin(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    new_admin: Addr,
) -> Result<Response, ContractError> {
    // Check authorization - only current admin
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin {
        return Err(ContractError::unauthorized("Only admin can update admin"));
    }
    
    // Validate new admin address
    deps.api.addr_validate(new_admin.as_str())?;
    
    // Update configuration
    CONFIG.update(deps.storage, |mut cfg| {
        cfg.admin = new_admin.clone();
        Ok::<Config, ContractError>(cfg)
    })?;
    
    Ok(Response::new()
        .add_attribute("action", "update_admin")
        .add_attribute("old_admin", info.sender)
        .add_attribute("new_admin", new_admin))
}

/// Update property manager
pub fn update_property_manager(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    property_id: u64,
    new_manager: Addr,
) -> Result<Response, ContractError> {
    // Load property
    let property = load_property(deps.storage, property_id)?;
    
    // Check authorization - only admin or current manager
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin && info.sender != property.manager {
        return Err(ContractError::unauthorized(
            "Only admin or current manager can update property manager",
        ));
    }
    
    // Validate new manager address
    deps.api.addr_validate(new_manager.as_str())?;
    
    // Update property manager
    PROPERTIES.update(deps.storage, property_id, |prop| match prop {
        Some(mut p) => {
            p.manager = new_manager.clone();
            Ok(p)
        }
        None => Err(ContractError::property_not_found(property_id.to_string())),
    })?;
    
    Ok(Response::new()
        .add_attribute("action", "update_property_manager")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("old_manager", property.manager)
        .add_attribute("new_manager", new_manager))
}

/// Activate or deactivate a property
pub fn set_property_active(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    property_id: u64,
    active: bool,
) -> Result<Response, ContractError> {
    // Load property
    let property = load_property(deps.storage, property_id)?;
    
    // Check authorization - only admin or property manager
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.admin && info.sender != property.manager {
        return Err(ContractError::unauthorized(
            "Only admin or property manager can change property status",
        ));
    }
    
    // Update property active status
    PROPERTIES.update(deps.storage, property_id, |prop| match prop {
        Some(mut p) => {
            p.is_active = active;
            Ok(p)
        }
        None => Err(ContractError::property_not_found(property_id.to_string())),
    })?;
    
    Ok(Response::new()
        .add_attribute("action", "set_property_active")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("active", active.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};
    use cosmwasm_std::{coins, Addr, Coin, Uint128};
    use crate::state::{Config, Modules};
    
    fn setup_test() -> (cosmwasm_std::testing::MockStorage, Config) {
        let mut storage = mock_dependencies().storage;
        let config = Config {
            admin: Addr::unchecked("andr1admin"),
            andromeda_modules: Some(Modules {
                cw721_code_id: 1,
                splitter_code_id: 2,
                marketplace_code_id: 3,
                vesting_code_id: Some(4),
                kernel_address: Addr::unchecked("andr1kernel"),
            }),
        };
        CONFIG.save(&mut storage, &config).unwrap();
        PAUSED.save(&mut storage, &false).unwrap();
        crate::state::NEXT_ID.save(&mut storage, &1u64).unwrap();
        (storage, config)
    }
    
    #[test]
    fn test_create_property() {
        let (mut storage, _config) = setup_test();
        let mut deps = mock_dependencies();
        deps.storage = storage;
        let env = mock_env();
        let info = mock_info("andr1admin", &[]);
        
        let res = create_property(
            deps.as_mut(),
            env,
            info,
            "Test Property".to_string(),
            "123 Test St".to_string(),
            "QmTest123".to_string(),
            1000,
            Coin { denom: "uandr".to_string(), amount: Uint128::from(100u128) },
            Addr::unchecked("andr1manager"),
            250,
            "Test Collection".to_string(),
            "TEST".to_string(),
            false,
        ).unwrap();
        
        assert!(res.attributes.iter().any(|attr| attr.key == "action" && attr.value == "create_property"));
        assert!(res.attributes.iter().any(|attr| attr.key == "property_id" && attr.value == "1"));
        
        // Verify property was saved
        let property = PROPERTIES.load(&deps.storage, 1).unwrap();
        assert_eq!(property.name, "Test Property");
        assert_eq!(property.total_shares, 1000);
        assert_eq!(property.minted_shares, 0);
    }
    
    #[test]
    fn test_create_property_unauthorized() {
        let (mut storage, _config) = setup_test();
        let mut deps = mock_dependencies();
        deps.storage = storage;
        let env = mock_env();
        let info = mock_info("andr1user", &[]); // Not admin
        
        let err = create_property(
            deps.as_mut(),
            env,
            info,
            "Test Property".to_string(),
            "123 Test St".to_string(),
            "QmTest123".to_string(),
            1000,
            Coin { denom: "uandr".to_string(), amount: Uint128::from(100u128) },
            Addr::unchecked("andr1manager"),
            250,
            "Test Collection".to_string(),
            "TEST".to_string(),
            false,
        ).unwrap_err();
        
        assert!(matches!(err, ContractError::Unauthorized { .. }));
    }
    
    #[test]
    fn test_mint_primary() {
        let (mut storage, _config) = setup_test();
        let mut deps = mock_dependencies();
        deps.storage = storage;
        let env = mock_env();
        
        // First create a property
        let property = Property {
            id: 1,
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            minted_shares: 0,
            price_per_share: Coin { denom: "uandr".to_string(), amount: Uint128::from(100u128) },
            nft_addr: Addr::unchecked("nft_addr"),
            marketplace_addr: Addr::unchecked("marketplace_addr"),
            splitter_addr: Addr::unchecked("splitter_addr"),
            vesting_addr: None,
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            is_active: true,
            total_rent_collected: Coin { denom: "uandr".to_string(), amount: Uint128::zero() },
            created_at: 12345,
        };
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        // Test minting
        let info = mock_info("andr1buyer", &coins(1000, "uandr")); // 10 shares * 100 each
        
        let res = mint_primary(
            deps.as_mut(),
            env,
            info,
            1,
            10,
        ).unwrap();
        
        assert!(res.attributes.iter().any(|attr| attr.key == "action" && attr.value == "mint_primary"));
        assert!(res.attributes.iter().any(|attr| attr.key == "quantity" && attr.value == "10"));
        
        // Verify shares were updated
        let updated_property = PROPERTIES.load(&deps.storage, 1).unwrap();
        assert_eq!(updated_property.minted_shares, 10);
    }
    
    #[test]
    fn test_mint_primary_insufficient_funds() {
        let (mut storage, _config) = setup_test();
        let mut deps = mock_dependencies();
        deps.storage = storage;
        let env = mock_env();
        
        // Create property
        let property = Property {
            id: 1,
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            minted_shares: 0,
            price_per_share: Coin { denom: "uandr".to_string(), amount: Uint128::from(100u128) },
            nft_addr: Addr::unchecked("nft_addr"),
            marketplace_addr: Addr::unchecked("marketplace_addr"),
            splitter_addr: Addr::unchecked("splitter_addr"),
            vesting_addr: None,
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            is_active: true,
            total_rent_collected: Coin { denom: "uandr".to_string(), amount: Uint128::zero() },
            created_at: 12345,
        };
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        // Try to mint with insufficient funds
        let info = mock_info("andr1buyer", &coins(500, "uandr")); // Need 1000
        
        let err = mint_primary(
            deps.as_mut(),
            env,
            info,
            1,
            10,
        ).unwrap_err();
        
        assert!(matches!(err, ContractError::InsufficientFunds { .. }));
    }
    
    #[test]
    fn test_list_on_marketplace() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup property
        let property = Property {
            id: 1,
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            minted_shares: 100,
            price_per_share: Coin { denom: "uandr".to_string(), amount: Uint128::from(100u128) },
            nft_addr: Addr::unchecked("nft_addr"),
            marketplace_addr: Addr::unchecked("marketplace_addr"),
            splitter_addr: Addr::unchecked("splitter_addr"),
            vesting_addr: None,
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            is_active: true,
            total_rent_collected: Coin { denom: "uandr".to_string(), amount: Uint128::zero() },
            created_at: 12345,
        };
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        // Mock NFT ownership query response
        deps.querier.update_wasm(|query| {
            match query {
                cosmwasm_std::WasmQuery::Smart { contract_addr, msg } => {
                    if contract_addr == "nft_addr" {
                        // Mock OwnerOf response
                        Ok(cosmwasm_std::to_json_binary(&cw721::OwnerOfResponse {
                            owner: "andr1seller".to_string(),
                            approvals: vec![],
                        }).unwrap()).into()
                    } else {
                        Err(cosmwasm_std::SystemError::InvalidRequest {
                            error: "Unknown contract".to_string(),
                            request: Default::default(),
                        }).into()
                    }
                }
                _ => Err(cosmwasm_std::SystemError::UnsupportedRequest {
                    kind: "unsupported".to_string(),
                }).into(),
            }
        });
        
        let info = mock_info("andr1seller", &[]);
        let price = Coin { denom: "uandr".to_string(), amount: Uint128::from(5000u128) };
        
        let result = list_on_marketplace(
            deps.as_mut(),
            env,
            info,
            1,
            "property_1_001".to_string(),
            price.clone(),
            None,
        ).unwrap();
        
        // Check response attributes
        let attrs = result.attributes;
        assert!(attrs.iter().any(|attr| attr.key == "method" && attr.value == "list_on_marketplace"));
        assert!(attrs.iter().any(|attr| attr.key == "property_id" && attr.value == "1"));
        assert!(attrs.iter().any(|attr| attr.key == "token_id" && attr.value == "property_1_001"));
        assert!(attrs.iter().any(|attr| attr.key == "seller" && attr.value == "andr1seller"));
        
        // Verify listing was stored
        let listing_key = (1u64, "property_1_001".to_string());
        let stored_listing = MARKETPLACE_LISTINGS.load(&deps.storage, listing_key).unwrap();
        assert_eq!(stored_listing.property_id, 1);
        assert_eq!(stored_listing.token_id, "property_1_001");
        assert_eq!(stored_listing.price, price);
        assert_eq!(stored_listing.seller, Addr::unchecked("andr1seller"));
        assert!(stored_listing.is_active);
    }
    
    #[test]
    fn test_list_on_marketplace_unauthorized() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup property
        let property = Property {
            id: 1,
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            minted_shares: 100,
            price_per_share: Coin { denom: "uandr".to_string(), amount: Uint128::from(100u128) },
            nft_addr: Addr::unchecked("nft_addr"),
            marketplace_addr: Addr::unchecked("marketplace_addr"),
            splitter_addr: Addr::unchecked("splitter_addr"),
            vesting_addr: None,
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            is_active: true,
            total_rent_collected: Coin { denom: "uandr".to_string(), amount: Uint128::zero() },
            created_at: 12345,
        };
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        // Mock NFT ownership query - different owner
        deps.querier.update_wasm(|query| {
            match query {
                cosmwasm_std::WasmQuery::Smart { contract_addr, msg } => {
                    if contract_addr == "nft_addr" {
                        Ok(cosmwasm_std::to_json_binary(&cw721::OwnerOfResponse {
                            owner: "andr1different_owner".to_string(),
                            approvals: vec![],
                        }).unwrap()).into()
                    } else {
                        Err(cosmwasm_std::SystemError::InvalidRequest {
                            error: "Unknown contract".to_string(),
                            request: Default::default(),
                        }).into()
                    }
                }
                _ => Err(cosmwasm_std::SystemError::UnsupportedRequest {
                    kind: "unsupported".to_string(),
                }).into(),
            }
        });
        
        let info = mock_info("andr1attacker", &[]);
        let price = Coin { denom: "uandr".to_string(), amount: Uint128::from(5000u128) };
        
        let err = list_on_marketplace(
            deps.as_mut(),
            env,
            info,
            1,
            "property_1_001".to_string(),
            price,
            None,
        ).unwrap_err();
        
        assert!(matches!(err, ContractError::Unauthorized { .. }));
    }
    
    #[test]
    fn test_lock_transfer() {
        let mut deps = mock_dependencies();
        let mut env = mock_env();
        env.block.height = 100;
        
        // Setup config and property
        let config = Config {
            admin: Addr::unchecked("andr1admin"),
            andromeda_modules: None,
        };
        CONFIG.save(&mut deps.storage, &config).unwrap();
        
        let property = Property {
            id: 1,
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            minted_shares: 100,
            price_per_share: Coin { denom: "uandr".to_string(), amount: Uint128::from(100u128) },
            nft_addr: Addr::unchecked("nft_addr"),
            marketplace_addr: Addr::unchecked("marketplace_addr"),
            splitter_addr: Addr::unchecked("splitter_addr"),
            vesting_addr: None,
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            is_active: true,
            total_rent_collected: Coin { denom: "uandr".to_string(), amount: Uint128::zero() },
            created_at: 12345,
        };
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        // Mock NFT ownership query
        deps.querier.update_wasm(|_| {
            Ok(cosmwasm_std::to_json_binary(&cw721::OwnerOfResponse {
                owner: "andr1owner".to_string(),
                approvals: vec![],
            }).unwrap()).into()
        });
        
        let info = mock_info("andr1owner", &[]);
        let unlock_height = Some(200u64);
        let reason = Some("Testing lock".to_string());
        
        let result = lock_transfer(
            deps.as_mut(),
            env.clone(),
            info,
            1,
            "property_1_001".to_string(),
            unlock_height,
            None,
            reason.clone(),
        ).unwrap();
        
        // Check response attributes
        let attrs = result.attributes;
        assert!(attrs.iter().any(|attr| attr.key == "method" && attr.value == "lock_transfer"));
        assert!(attrs.iter().any(|attr| attr.key == "property_id" && attr.value == "1"));
        assert!(attrs.iter().any(|attr| attr.key == "token_id" && attr.value == "property_1_001"));
        assert!(attrs.iter().any(|attr| attr.key == "unlock_height" && attr.value == "200"));
        
        // Verify lock was stored
        let lock_key = ("nft_addr".to_string(), "property_1_001".to_string());
        let stored_lock = TRANSFER_LOCKS.load(&deps.storage, lock_key).unwrap();
        assert_eq!(stored_lock.property_id, 1);
        assert_eq!(stored_lock.token_id, "property_1_001");
        assert_eq!(stored_lock.unlock_height, unlock_height);
        assert_eq!(stored_lock.locker, Addr::unchecked("andr1owner"));
        assert_eq!(stored_lock.reason, reason);
        
        // Verify lock is active
        assert!(stored_lock.is_active(env.block.height, env.block.time));
        
        // Verify lock expires after unlock height
        env.block.height = 201;
        assert!(!stored_lock.is_active(env.block.height, env.block.time));
    }
    
    #[test]
    fn test_unlock_transfer() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup property
        let property = Property {
            id: 1,
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            minted_shares: 100,
            price_per_share: Coin { denom: "uandr".to_string(), amount: Uint128::from(100u128) },
            nft_addr: Addr::unchecked("nft_addr"),
            marketplace_addr: Addr::unchecked("marketplace_addr"),
            splitter_addr: Addr::unchecked("splitter_addr"),
            vesting_addr: None,
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            is_active: true,
            total_rent_collected: Coin { denom: "uandr".to_string(), amount: Uint128::zero() },
            created_at: 12345,
        };
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        // Create a lock first
        let lock = crate::state::TransferLock {
            property_id: 1,
            token_id: "property_1_001".to_string(),
            unlock_height: Some(200),
            unlock_time: None,
            locker: Addr::unchecked("andr1owner"),
            reason: Some("Test lock".to_string()),
        };
        let lock_key = ("nft_addr".to_string(), "property_1_001".to_string());
        TRANSFER_LOCKS.save(&mut deps.storage, lock_key.clone(), &lock).unwrap();
        
        // Add to property index
        LOCKS_BY_PROPERTY.save(&mut deps.storage, 1, &vec!["property_1_001".to_string()]).unwrap();
        
        // Mock NFT ownership query
        deps.querier.update_wasm(|_| {
            Ok(cosmwasm_std::to_json_binary(&cw721::OwnerOfResponse {
                owner: "andr1owner".to_string(),
                approvals: vec![],
            }).unwrap()).into()
        });
        
        let info = mock_info("andr1owner", &[]);
        
        let result = unlock_transfer(
            deps.as_mut(),
            env,
            info,
            1,
            "property_1_001".to_string(),
        ).unwrap();
        
        // Check response attributes
        let attrs = result.attributes;
        assert!(attrs.iter().any(|attr| attr.key == "method" && attr.value == "unlock_transfer"));
        assert!(attrs.iter().any(|attr| attr.key == "property_id" && attr.value == "1"));
        assert!(attrs.iter().any(|attr| attr.key == "token_id" && attr.value == "property_1_001"));
        
        // Verify lock was removed
        let lock_exists = TRANSFER_LOCKS.may_load(&deps.storage, lock_key).unwrap();
        assert!(lock_exists.is_none());
        
        // Verify property index was updated
        let property_locks = LOCKS_BY_PROPERTY.may_load(&deps.storage, 1).unwrap();
        assert!(property_locks.is_none() || property_locks.unwrap().is_empty());
    }
}

/// List an NFT on the marketplace
pub fn list_on_marketplace(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    property_id: u64,
    token_id: String,
    price: Coin,
    expires_at: Option<u64>,
) -> Result<Response, ContractError> {
    // Load property to verify it exists
    let property = load_property(deps.storage, property_id)?;
    
    // Verify the caller owns the NFT (query the CW721 contract)
    let owner_response: cw721::OwnerOfResponse = deps.querier.query_wasm_smart(
        &property.nft_addr,
        &cw721::Cw721QueryMsg::OwnerOf {
            token_id: token_id.clone(),
            include_expired: None,
        },
    )?;
    
    if owner_response.owner != info.sender {
        return Err(ContractError::Unauthorized {
            msg: "Only the NFT owner can list it for sale".to_string(),
        });
    }
    
    // Check if NFT is currently locked
    let lock_key = (property.nft_addr.to_string(), token_id.clone());
    if let Some(lock) = TRANSFER_LOCKS.may_load(deps.storage, lock_key)? {
        if lock.is_active(env.block.height, env.block.time) {
            return Err(ContractError::InvalidInput {
                msg: format!("NFT is locked and cannot be listed. Reason: {}", 
                    lock.reason.unwrap_or_else(|| "No reason provided".to_string())),
            });
        }
    }
    
    // Validate expiration
    if let Some(exp_height) = expires_at {
        if exp_height <= env.block.height {
            return Err(ContractError::InvalidInput {
                msg: "Expiration height must be in the future".to_string(),
            });
        }
    }
    
    // Create marketplace listing
    let listing = MarketplaceListing {
        property_id,
        token_id: token_id.clone(),
        price: price.clone(),
        seller: info.sender.clone(),
        listed_at: env.block.height,
        expires_at,
        is_active: true,
    };
    listing.validate()?;
    
    // Store the listing
    let listing_key = (property_id, token_id.clone());
    MARKETPLACE_LISTINGS.save(deps.storage, listing_key, &listing)?;
    
    // Update seller index
    let seller_key = info.sender.to_string();
    let mut seller_listings = LISTINGS_BY_SELLER
        .may_load(deps.storage, seller_key.clone())?
        .unwrap_or_default();
    seller_listings.push((property_id, token_id.clone()));
    LISTINGS_BY_SELLER.save(deps.storage, seller_key, &seller_listings)?;
    
    // If marketplace ADO exists, call it
    let mut response = Response::new()
        .add_attribute("method", "list_on_marketplace")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("token_id", token_id)
        .add_attribute("seller", info.sender)
        .add_attribute("price", format!("{} {}", price.amount, price.denom));
    
    // Add marketplace ADO call if configured
    if !property.marketplace_addr.to_string().is_empty() {
        // TODO: Add actual marketplace ADO integration when available
        // For now, just emit event
        response = response.add_attribute("marketplace_integration", "placeholder");
    }
    
    Ok(response)
}

/// Remove an NFT listing from the marketplace
pub fn delist_from_marketplace(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    property_id: u64,
    token_id: String,
) -> Result<Response, ContractError> {
    // Load the listing
    let listing_key = (property_id, token_id.clone());
    let listing = MARKETPLACE_LISTINGS.load(deps.storage, listing_key.clone())?;
    
    // Verify the caller is the seller
    if listing.seller != info.sender {
        return Err(ContractError::Unauthorized {
            msg: "Only the seller can delist their NFT".to_string(),
        });
    }
    
    // Remove the listing
    MARKETPLACE_LISTINGS.remove(deps.storage, listing_key);
    
    // Update seller index
    let seller_key = info.sender.to_string();
    let mut seller_listings = LISTINGS_BY_SELLER
        .load(deps.storage, seller_key.clone())?;
    seller_listings.retain(|&(pid, ref tid)| !(pid == property_id && tid == &token_id));
    
    if seller_listings.is_empty() {
        LISTINGS_BY_SELLER.remove(deps.storage, seller_key);
    } else {
        LISTINGS_BY_SELLER.save(deps.storage, seller_key, &seller_listings)?;
    }
    
    Ok(Response::new()
        .add_attribute("method", "delist_from_marketplace")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("token_id", token_id)
        .add_attribute("seller", info.sender))
}

/// Lock an NFT to prevent transfers
pub fn lock_transfer(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    property_id: u64,
    token_id: String,
    unlock_height: Option<u64>,
    unlock_time: Option<cosmwasm_std::Timestamp>,
    reason: Option<String>,
) -> Result<Response, ContractError> {
    // Load property to verify it exists
    let property = load_property(deps.storage, property_id)?;
    
    // Check authorization: admin, property manager, or NFT owner
    let config = CONFIG.load(deps.storage)?;
    let is_admin = info.sender == config.admin;
    let is_manager = info.sender == property.manager;
    
    // Check if sender is NFT owner
    let owner_response: cw721::OwnerOfResponse = deps.querier.query_wasm_smart(
        &property.nft_addr,
        &cw721::Cw721QueryMsg::OwnerOf {
            token_id: token_id.clone(),
            include_expired: None,
        },
    )?;
    let is_owner = owner_response.owner == info.sender;
    
    if !is_admin && !is_manager && !is_owner {
        return Err(ContractError::Unauthorized {
            msg: "Only admin, property manager, or NFT owner can lock transfers".to_string(),
        });
    }
    
    // Validate unlock conditions
    if let Some(height) = unlock_height {
        if height <= env.block.height {
            return Err(ContractError::InvalidInput {
                msg: "Unlock height must be in the future".to_string(),
            });
        }
    }
    if let Some(time) = unlock_time {
        if time <= env.block.time {
            return Err(ContractError::InvalidInput {
                msg: "Unlock time must be in the future".to_string(),
            });
        }
    }
    
    // Create transfer lock
    let lock = TransferLock {
        property_id,
        token_id: token_id.clone(),
        unlock_height,
        unlock_time,
        locker: info.sender.clone(),
        reason: reason.clone(),
    };
    lock.validate()?;
    
    // Store the lock
    let lock_key = (property.nft_addr.to_string(), token_id.clone());
    TRANSFER_LOCKS.save(deps.storage, lock_key, &lock)?;
    
    // Update property index
    let mut property_locks = LOCKS_BY_PROPERTY
        .may_load(deps.storage, property_id)?
        .unwrap_or_default();
    if !property_locks.contains(&token_id) {
        property_locks.push(token_id.clone());
        LOCKS_BY_PROPERTY.save(deps.storage, property_id, &property_locks)?;
    }
    
    let mut response = Response::new()
        .add_attribute("method", "lock_transfer")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("token_id", token_id)
        .add_attribute("locker", info.sender);
    
    if let Some(reason) = reason {
        response = response.add_attribute("reason", reason);
    }
    if let Some(height) = unlock_height {
        response = response.add_attribute("unlock_height", height.to_string());
    }
    if let Some(time) = unlock_time {
        response = response.add_attribute("unlock_time", time.to_string());
    }
    
    // Check if Vesting ADO supports NFTs and use it
    if let Some(vesting_addr) = &property.vesting_addr {
        // TODO: Integrate with Vesting ADO when NFT support is available
        // For now, implement simple transfer-lock registry
        response = response.add_attribute("vesting_integration", "placeholder");
    }
    
    Ok(response)
}

/// Unlock an NFT to allow transfers
pub fn unlock_transfer(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    property_id: u64,
    token_id: String,
) -> Result<Response, ContractError> {
    // Load property to verify it exists
    let property = load_property(deps.storage, property_id)?;
    
    // Load the lock
    let lock_key = (property.nft_addr.to_string(), token_id.clone());
    let lock = TRANSFER_LOCKS.load(deps.storage, lock_key.clone())?;
    
    // Check authorization: admin, property manager, original locker, or NFT owner
    let config = CONFIG.load(deps.storage)?;
    let is_admin = info.sender == config.admin;
    let is_manager = info.sender == property.manager;
    let is_locker = info.sender == lock.locker;
    
    // Check if sender is current NFT owner
    let owner_response: cw721::OwnerOfResponse = deps.querier.query_wasm_smart(
        &property.nft_addr,
        &cw721::Cw721QueryMsg::OwnerOf {
            token_id: token_id.clone(),
            include_expired: None,
        },
    )?;
    let is_owner = owner_response.owner == info.sender;
    
    if !is_admin && !is_manager && !is_locker && !is_owner {
        return Err(ContractError::Unauthorized {
            msg: "Only admin, property manager, original locker, or NFT owner can unlock transfers".to_string(),
        });
    }
    
    // Remove the lock
    TRANSFER_LOCKS.remove(deps.storage, lock_key);
    
    // Update property index
    let mut property_locks = LOCKS_BY_PROPERTY
        .load(deps.storage, property_id)?;
    property_locks.retain(|tid| tid != &token_id);
    
    if property_locks.is_empty() {
        LOCKS_BY_PROPERTY.remove(deps.storage, property_id);
    } else {
        LOCKS_BY_PROPERTY.save(deps.storage, property_id, &property_locks)?;
    }
    
    Ok(Response::new()
        .add_attribute("method", "unlock_transfer")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("token_id", token_id)
        .add_attribute("unlocker", info.sender))
}

#[cfg(test)]
mod kyc_tests {
    use super::*;
    use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info, MockQuerier};
    use cosmwasm_std::{coins, from_binary, to_binary, ContractResult, QuerierResult, SystemResult, WasmQuery};
    use crate::allowlist::{AllowlistQueryMsg, IsAllowedResponse};
    
    fn setup_test_with_kyc() -> (cosmwasm_std::DepsMut<'static>, cosmwasm_std::Env) {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup contract config
        let config = crate::state::Config {
            admin: Addr::unchecked("andr1admin"),
            andromeda_modules: None,
        };
        CONFIG.save(&mut deps.storage, &config).unwrap();
        PAUSED.save(&mut deps.storage, &false).unwrap();
        crate::state::NEXT_ID.save(&mut deps.storage, &2u64).unwrap();
        
        // Create a test property
        let property = crate::state::Property {
            id: 1,
            name: "Test Property".to_string(),
            location: "Test Location".to_string(),
            ipfs_cid: "QmTest".to_string(),
            total_shares: 1000,
            minted_shares: 0,
            price_per_share: cosmwasm_std::Coin::new(100u128, "uusd"),
            nft_addr: Addr::unchecked("andr1nft"),
            marketplace_addr: Addr::unchecked("andr1marketplace"),
            splitter_addr: Addr::unchecked("andr1splitter"),
            vesting_addr: None,
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 500,
            is_active: true,
            total_rent_collected: cosmwasm_std::Coin::new(0u128, "uusd"),
            created_at: env.block.height,
        };
        PROPERTIES.save(&mut deps.storage, 1u64, &property).unwrap();
        
        (deps, env)
    }
    
    // Mock the allowlist contract to return specific responses
    fn mock_allowlist_response(allowed: bool) -> QuerierResult {
        let response = IsAllowedResponse { allowed };
        SystemResult::Ok(ContractResult::Ok(to_binary(&response).unwrap()))
    }
    
    #[test]
    fn test_mint_primary_with_kyc_allowed() {
        let (mut deps, env) = setup_test_with_kyc();
        
        // Set up KYC gate
        let kyc_config = KycConfig {
            allowlist_addr: Some(Addr::unchecked("andr1allowlist")),
            required: true,
        };
        KYC_CONFIGS.save(&mut deps.storage, 1u64, &kyc_config).unwrap();
        
        // Mock the allowlist to return true (allowed)
        deps.querier.update_wasm(|query| match query {
            WasmQuery::Smart { contract_addr, msg } => {
                if contract_addr == "andr1allowlist" {
                    let allowlist_msg: AllowlistQueryMsg = from_binary(msg).unwrap();
                    match allowlist_msg {
                        AllowlistQueryMsg::IsAllowed { address: _ } => {
                            mock_allowlist_response(true)
                        }
                    }
                } else {
                    SystemResult::Err(cosmwasm_std::SystemError::InvalidRequest {
                        error: "Unexpected contract".to_string(),
                        request: format!("{:?}", query).into(),
                    })
                }
            }
            _ => SystemResult::Err(cosmwasm_std::SystemError::InvalidRequest {
                error: "Unexpected query type".to_string(),
                request: format!("{:?}", query).into(),
            }),
        });
        
        // Test minting - should succeed
        let buyer_info = mock_info("andr1buyer", &coins(1000, "uusd"));
        let res = mint_primary(deps.as_mut(), env, buyer_info, 1, 10).unwrap();
        
        assert_eq!(res.attributes[0].value, "mint_primary");
        assert_eq!(res.attributes[1].value, "1");
        assert_eq!(res.attributes[2].value, "andr1buyer");
        assert_eq!(res.attributes[3].value, "10");
    }
    
    #[test]
    fn test_mint_primary_with_kyc_denied() {
        let (mut deps, env) = setup_test_with_kyc();
        
        // Set up KYC gate
        let kyc_config = KycConfig {
            allowlist_addr: Some(Addr::unchecked("andr1allowlist")),
            required: true,
        };
        KYC_CONFIGS.save(&mut deps.storage, 1u64, &kyc_config).unwrap();
        
        // Mock the allowlist to return false (not allowed)
        deps.querier.update_wasm(|query| match query {
            WasmQuery::Smart { contract_addr, msg } => {
                if contract_addr == "andr1allowlist" {
                    let allowlist_msg: AllowlistQueryMsg = from_binary(msg).unwrap();
                    match allowlist_msg {
                        AllowlistQueryMsg::IsAllowed { address: _ } => {
                            mock_allowlist_response(false)
                        }
                    }
                } else {
                    SystemResult::Err(cosmwasm_std::SystemError::InvalidRequest {
                        error: "Unexpected contract".to_string(),
                        request: format!("{:?}", query).into(),
                    })
                }
            }
            _ => SystemResult::Err(cosmwasm_std::SystemError::InvalidRequest {
                error: "Unexpected query type".to_string(),
                request: format!("{:?}", query).into(),
            }),
        });
        
        // Test minting - should fail
        let buyer_info = mock_info("andr1buyer", &coins(1000, "uusd"));
        let err = mint_primary(deps.as_mut(), env, buyer_info, 1, 10).unwrap_err();
        
        assert!(matches!(err, ContractError::Unauthorized { .. }));
        assert!(err.to_string().contains("not in the KYC allowlist"));
    }
    
    #[test]
    fn test_mint_primary_without_kyc_gate() {
        let (mut deps, env) = setup_test_with_kyc();
        
        // No KYC gate configured - should work without allowlist check
        let buyer_info = mock_info("andr1buyer", &coins(1000, "uusd"));
        let res = mint_primary(deps.as_mut(), env, buyer_info, 1, 10).unwrap();
        
        assert_eq!(res.attributes[0].value, "mint_primary");
        assert_eq!(res.attributes[1].value, "1");
        assert_eq!(res.attributes[2].value, "andr1buyer");
        assert_eq!(res.attributes[3].value, "10");
    }
    
    #[test]
    fn test_mint_primary_with_kyc_disabled() {
        let (mut deps, env) = setup_test_with_kyc();
        
        // Set up KYC config but with allowlist disabled
        let kyc_config = KycConfig {
            allowlist_addr: None,
            required: false,
        };
        KYC_CONFIGS.save(&mut deps.storage, 1u64, &kyc_config).unwrap();
        
        // Should work without allowlist check
        let buyer_info = mock_info("andr1buyer", &coins(1000, "uusd"));
        let res = mint_primary(deps.as_mut(), env, buyer_info, 1, 10).unwrap();
        
        assert_eq!(res.attributes[0].value, "mint_primary");
        assert_eq!(res.attributes[1].value, "1");
        assert_eq!(res.attributes[2].value, "andr1buyer");
        assert_eq!(res.attributes[3].value, "10");
    }
}
