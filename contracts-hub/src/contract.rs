use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
};
use cw2::set_contract_version;

use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg, MigrateMsg};
use crate::state::{Config, CONFIG, NEXT_ID, PAUSED, CONTRACT_VERSION};
use contracts_utils::ContractError;

// Contract name and version for migration tracking
const CONTRACT_NAME: &str = "contracts-hub";
const CONTRACT_VERSION_STR: &str = env!("CARGO_PKG_VERSION");

/// Contract instantiation entry point
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    // Validate instantiate message
    msg.validate()?;
    
    // Set contract version for migration tracking
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION_STR)?;
    
    // Store contract configuration
    let config = Config {
        admin: msg.admin.clone(),
        andromeda_modules: msg.modules,
    };
    CONFIG.save(deps.storage, &config)?;
    
    // Initialize the next property ID counter
    NEXT_ID.save(deps.storage, &1u64)?;
    
    // Initialize contract as unpaused
    PAUSED.save(deps.storage, &false)?;
    
    // Store contract version info
    let version = cw2::ContractVersion {
        contract: CONTRACT_NAME.to_string(),
        version: CONTRACT_VERSION_STR.to_string(),
    };
    CONTRACT_VERSION.save(deps.storage, &version)?;
    
    // Emit instantiation event
    let event = contracts_utils::custom_event(
        "contract_instantiated",
        vec![
            ("admin", msg.admin.as_str()),
            ("contract_name", CONTRACT_NAME),
            ("version", CONTRACT_VERSION_STR),
        ],
    );
    
    Ok(Response::new()
        .add_event(event)
        .add_attribute("action", "instantiate")
        .add_attribute("admin", msg.admin)
        .add_attribute("block_height", env.block.height.to_string()))
}

/// Contract execution entry point
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    // Check if contract is paused (except for admin operations)
    if let ExecuteMsg::SetPaused { .. } | ExecuteMsg::UpdateAdmin { .. } = msg {
        // Admin operations are allowed even when paused
    } else if PAUSED.load(deps.storage)? {
        return Err(ContractError::ContractPaused);
    }
    
    // Validate the execute message
    msg.validate()?;
    
    match msg {
        ExecuteMsg::CreateProperty {
            name,
            location,
            ipfs_cid,
            total_shares,
            price_per_share,
            manager,
            royalty_bps,
            collection_name,
            collection_symbol,
            enable_vesting,
        } => crate::execute::create_property(
            deps,
            env,
            info,
            name,
            location,
            ipfs_cid,
            total_shares,
            price_per_share,
            manager,
            royalty_bps,
            collection_name,
            collection_symbol,
            enable_vesting.unwrap_or(false),
        ),
        ExecuteMsg::MintPrimary { property_id, quantity } => {
            crate::execute::mint_primary(deps, env, info, property_id, quantity)
        }
        ExecuteMsg::DepositRent { property_id } => {
            crate::execute::deposit_rent(deps, env, info, property_id)
        }
        ExecuteMsg::DistributeRent { property_id } => {
            crate::execute::distribute_rent(deps, env, info, property_id)
        }
        ExecuteMsg::SetKycGate { property_id, allowlist_addr } => {
            crate::execute::set_kyc_gate(deps, env, info, property_id, allowlist_addr)
        }
        ExecuteMsg::SetRoyaltyBps { property_id, bps } => {
            crate::execute::set_royalty_bps(deps, env, info, property_id, bps)
        }
        ExecuteMsg::UpdateMetadataCid { property_id, ipfs_cid } => {
            crate::execute::update_metadata_cid(deps, env, info, property_id, ipfs_cid)
        }
        ExecuteMsg::SetPaused { paused } => {
            crate::execute::set_paused(deps, env, info, paused)
        }
        ExecuteMsg::UpdateAdmin { new_admin } => {
            crate::execute::update_admin(deps, env, info, new_admin)
        }
        ExecuteMsg::UpdatePropertyManager { property_id, new_manager } => {
            crate::execute::update_property_manager(deps, env, info, property_id, new_manager)
        }
        ExecuteMsg::SetPropertyActive { property_id, active } => {
            crate::execute::set_property_active(deps, env, info, property_id, active)
        }
        ExecuteMsg::ListOnMarketplace { property_id, token_id, price, expires_at } => {
            crate::execute::list_on_marketplace(deps, env, info, property_id, token_id, price, expires_at)
        }
        ExecuteMsg::DelistFromMarketplace { property_id, token_id } => {
            crate::execute::delist_from_marketplace(deps, env, info, property_id, token_id)
        }
        ExecuteMsg::LockTransfer { property_id, token_id, unlock_height, unlock_time, reason } => {
            crate::execute::lock_transfer(deps, env, info, property_id, token_id, unlock_height, unlock_time, reason)
        }
        ExecuteMsg::UnlockTransfer { property_id, token_id } => {
            crate::execute::unlock_transfer(deps, env, info, property_id, token_id)
        }
    }
}

/// Contract query entry point
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetProperty { property_id } => {
            to_json_binary(&crate::query::get_property(deps, property_id)?)
        }
        QueryMsg::ListProperties { start_after, limit } => {
            to_json_binary(&crate::query::list_properties(deps, start_after, limit)?)
        }
        QueryMsg::MyShares { property_id, owner } => {
            to_json_binary(&crate::query::my_shares(deps, env, property_id, owner)?)
        }
        QueryMsg::ProjectedPayout { property_id, amount } => {
            to_json_binary(&crate::query::projected_payout(deps, property_id, amount)?)
        }
        QueryMsg::GetConfig {} => {
            to_json_binary(&crate::query::get_config(deps)?)
        }
        QueryMsg::GetKycConfig { property_id } => {
            to_json_binary(&crate::query::get_kyc_config(deps, property_id)?)
        }
        QueryMsg::IsPaused {} => {
            to_json_binary(&crate::query::is_paused(deps)?)
        }
        QueryMsg::GetPropertyStats { property_id } => {
            to_json_binary(&crate::query::get_property_stats(deps, env, property_id)?)
        }
        QueryMsg::GetPlatformStats {} => {
            to_json_binary(&crate::query::get_platform_stats(deps, env)?)
        }
        QueryMsg::IsTransferLocked { property_id, token_id } => {
            to_json_binary(&crate::query::is_transfer_locked(deps, env, property_id, token_id)?)
        }
        QueryMsg::GetTransferLocks { property_id, start_after, limit } => {
            to_json_binary(&crate::query::get_transfer_locks(deps, property_id, start_after, limit)?)
        }
        QueryMsg::GetMarketplaceListing { property_id, token_id } => {
            to_json_binary(&crate::query::get_marketplace_listing(deps, property_id, token_id)?)
        }
        QueryMsg::GetMarketplaceListings { property_id, start_after, limit } => {
            to_json_binary(&crate::query::get_marketplace_listings(deps, property_id, start_after, limit)?)
        }
        QueryMsg::GetListingsBySeller { seller, start_after, limit } => {
            to_json_binary(&crate::query::get_listings_by_seller(deps, seller, start_after, limit)?)
        }
    }
}

/// Contract migration entry point
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn migrate(deps: DepsMut, _env: Env, msg: MigrateMsg) -> Result<Response, ContractError> {
    // Validate migration version
    let stored_version = CONTRACT_VERSION.load(deps.storage)?;
    let new_version = msg.version.clone();
    
    // Ensure we're upgrading to a newer version
    if stored_version.version >= new_version {
        return Err(ContractError::InvalidMigrationVersion {
            expected: format!(">{}", stored_version.version),
            actual: new_version,
        });
    }
    
    // Update contract version
    set_contract_version(deps.storage, CONTRACT_NAME, &new_version)?;
    CONTRACT_VERSION.save(
        deps.storage,
        &cw2::ContractVersion {
            contract: CONTRACT_NAME.to_string(),
            version: new_version.clone(),
        },
    )?;
    
    Ok(Response::new()
        .add_attribute("action", "migrate")
        .add_attribute("from_version", stored_version.version)
        .add_attribute("to_version", new_version))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};
    use cosmwasm_std::{Addr, Coin, Uint128};
    use crate::state::Modules;
    
    #[test]
    fn test_instantiate() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("creator", &[]);
        
        let msg = InstantiateMsg {
            admin: Addr::unchecked("andr1admin"),
            modules: Some(Modules {
                cw721_code_id: 1,
                splitter_code_id: 2,
                marketplace_code_id: 3,
                vesting_code_id: Some(4),
                kernel_address: Addr::unchecked("andr1kernel"),
            }),
        };
        
        let res = instantiate(deps.as_mut(), env, info, msg).unwrap();
        assert_eq!(res.attributes.len(), 3);
        assert_eq!(res.attributes[0].key, "action");
        assert_eq!(res.attributes[0].value, "instantiate");
        
        // Verify config was saved
        let config = CONFIG.load(&deps.storage).unwrap();
        assert_eq!(config.admin, Addr::unchecked("andr1admin"));
        assert!(config.andromeda_modules.is_some());
        
        // Verify next ID was initialized
        let next_id = NEXT_ID.load(&deps.storage).unwrap();
        assert_eq!(next_id, 1);
        
        // Verify contract is not paused
        let paused = PAUSED.load(&deps.storage).unwrap();
        assert!(!paused);
    }
    
    #[test]
    fn test_instantiate_validation() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("creator", &[]);
        
        let invalid_msg = InstantiateMsg {
            admin: Addr::unchecked(""),
            modules: None,
        };
        
        let err = instantiate(deps.as_mut(), env, info, invalid_msg).unwrap_err();
        assert!(matches!(err, ContractError::InvalidInput { .. }));
    }
    
    #[test]
    fn test_execute_when_paused() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = mock_info("user", &[]);
        
        // Set contract as paused
        PAUSED.save(&mut deps.storage, &true).unwrap();
        
        let msg = ExecuteMsg::MintPrimary {
            property_id: 1,
            quantity: 10,
        };
        
        let err = execute(deps.as_mut(), env, info, msg).unwrap_err();
        assert!(matches!(err, ContractError::ContractPaused));
    }
    
    #[test]
    fn test_migrate() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Set initial version
        CONTRACT_VERSION.save(
            &mut deps.storage,
            &cw2::ContractVersion {
                contract: CONTRACT_NAME.to_string(),
                version: "0.1.0".to_string(),
            },
        ).unwrap();
        
        let msg = MigrateMsg {
            version: "0.2.0".to_string(),
        };
        
        let res = migrate(deps.as_mut(), env, msg).unwrap();
        assert_eq!(res.attributes.len(), 3);
        assert_eq!(res.attributes[0].value, "migrate");
        
        // Verify version was updated
        let version = CONTRACT_VERSION.load(&deps.storage).unwrap();
        assert_eq!(version.version, "0.2.0");
    }
    
    #[test]
    fn test_migrate_invalid_version() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Set initial version
        CONTRACT_VERSION.save(
            &mut deps.storage,
            &cw2::ContractVersion {
                contract: CONTRACT_NAME.to_string(),
                version: "0.2.0".to_string(),
            },
        ).unwrap();
        
        // Try to "downgrade" to older version
        let msg = MigrateMsg {
            version: "0.1.0".to_string(),
        };
        
        let err = migrate(deps.as_mut(), env, msg).unwrap_err();
        assert!(matches!(err, ContractError::InvalidMigrationVersion { .. }));
    }
    
    #[test]
    fn test_set_kyc_gate_success() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup: instantiate contract
        let instantiate_info = mock_info("creator", &[]);
        let admin_addr = Addr::unchecked("andr1admin");
        let instantiate_msg = InstantiateMsg {
            admin: admin_addr.clone(),
            modules: None,
        };
        instantiate(deps.as_mut(), env.clone(), instantiate_info, instantiate_msg).unwrap();
        
        // Create a property first
        let manager_addr = Addr::unchecked("andr1manager");
        let create_info = mock_info("andr1admin", &[]);
        let create_msg = ExecuteMsg::CreateProperty {
            name: "Test Property".to_string(),
            location: "Test Location".to_string(),
            ipfs_cid: "QmTest".to_string(),
            total_shares: 1000,
            price_per_share: Coin::new(100u128, "uusd"),
            manager: manager_addr.clone(),
            royalty_bps: 500,
            collection_name: "Test Collection".to_string(),
            collection_symbol: "TEST".to_string(),
            enable_vesting: Some(false),
        };
        execute(deps.as_mut(), env.clone(), create_info, create_msg).unwrap();
        
        // Test: Set KYC gate by admin
        let allowlist_addr = Addr::unchecked("andr1allowlist");
        let admin_info = mock_info("andr1admin", &[]);
        let set_kyc_msg = ExecuteMsg::SetKycGate {
            property_id: 1,
            allowlist_addr: Some(allowlist_addr.clone()),
        };
        
        let res = execute(deps.as_mut(), env.clone(), admin_info, set_kyc_msg).unwrap();
        assert_eq!(res.attributes[0].value, "set_kyc_gate");
        assert_eq!(res.attributes[1].value, "1");
        assert_eq!(res.attributes[2].value, allowlist_addr.as_str());
        assert_eq!(res.attributes[3].value, "true");
        
        // Verify KYC config was saved
        let kyc_config = KYC_CONFIGS.load(&deps.storage, 1u64).unwrap();
        assert_eq!(kyc_config.allowlist_addr, Some(allowlist_addr));
        assert!(kyc_config.required);
    }
    
    #[test]
    fn test_set_kyc_gate_by_manager() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup: instantiate contract and create property
        let instantiate_info = mock_info("creator", &[]);
        let admin_addr = Addr::unchecked("andr1admin");
        let instantiate_msg = InstantiateMsg {
            admin: admin_addr.clone(),
            modules: None,
        };
        instantiate(deps.as_mut(), env.clone(), instantiate_info, instantiate_msg).unwrap();
        
        let manager_addr = Addr::unchecked("andr1manager");
        let create_info = mock_info("andr1admin", &[]);
        let create_msg = ExecuteMsg::CreateProperty {
            name: "Test Property".to_string(),
            location: "Test Location".to_string(),
            ipfs_cid: "QmTest".to_string(),
            total_shares: 1000,
            price_per_share: Coin::new(100u128, "uusd"),
            manager: manager_addr.clone(),
            royalty_bps: 500,
            collection_name: "Test Collection".to_string(),
            collection_symbol: "TEST".to_string(),
            enable_vesting: Some(false),
        };
        execute(deps.as_mut(), env.clone(), create_info, create_msg).unwrap();
        
        // Test: Set KYC gate by manager
        let allowlist_addr = Addr::unchecked("andr1allowlist");
        let manager_info = mock_info("andr1manager", &[]);
        let set_kyc_msg = ExecuteMsg::SetKycGate {
            property_id: 1,
            allowlist_addr: Some(allowlist_addr.clone()),
        };
        
        let res = execute(deps.as_mut(), env, manager_info, set_kyc_msg).unwrap();
        assert_eq!(res.attributes[0].value, "set_kyc_gate");
        
        // Verify KYC config was saved
        let kyc_config = KYC_CONFIGS.load(&deps.storage, 1u64).unwrap();
        assert_eq!(kyc_config.allowlist_addr, Some(allowlist_addr));
        assert!(kyc_config.required);
    }
    
    #[test]
    fn test_set_kyc_gate_unauthorized() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup: instantiate contract and create property
        let instantiate_info = mock_info("creator", &[]);
        let admin_addr = Addr::unchecked("andr1admin");
        let instantiate_msg = InstantiateMsg {
            admin: admin_addr.clone(),
            modules: None,
        };
        instantiate(deps.as_mut(), env.clone(), instantiate_info, instantiate_msg).unwrap();
        
        let manager_addr = Addr::unchecked("andr1manager");
        let create_info = mock_info("andr1admin", &[]);
        let create_msg = ExecuteMsg::CreateProperty {
            name: "Test Property".to_string(),
            location: "Test Location".to_string(),
            ipfs_cid: "QmTest".to_string(),
            total_shares: 1000,
            price_per_share: Coin::new(100u128, "uusd"),
            manager: manager_addr.clone(),
            royalty_bps: 500,
            collection_name: "Test Collection".to_string(),
            collection_symbol: "TEST".to_string(),
            enable_vesting: Some(false),
        };
        execute(deps.as_mut(), env.clone(), create_info, create_msg).unwrap();
        
        // Test: Try to set KYC gate by unauthorized user
        let unauthorized_info = mock_info("andr1hacker", &[]);
        let set_kyc_msg = ExecuteMsg::SetKycGate {
            property_id: 1,
            allowlist_addr: Some(Addr::unchecked("andr1allowlist")),
        };
        
        let err = execute(deps.as_mut(), env, unauthorized_info, set_kyc_msg).unwrap_err();
        assert!(matches!(err, ContractError::Unauthorized { .. }));
    }
    
    #[test]
    fn test_disable_kyc_gate() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        // Setup: instantiate contract and create property
        let instantiate_info = mock_info("creator", &[]);
        let admin_addr = Addr::unchecked("andr1admin");
        let instantiate_msg = InstantiateMsg {
            admin: admin_addr.clone(),
            modules: None,
        };
        instantiate(deps.as_mut(), env.clone(), instantiate_info, instantiate_msg).unwrap();
        
        let manager_addr = Addr::unchecked("andr1manager");
        let create_info = mock_info("andr1admin", &[]);
        let create_msg = ExecuteMsg::CreateProperty {
            name: "Test Property".to_string(),
            location: "Test Location".to_string(),
            ipfs_cid: "QmTest".to_string(),
            total_shares: 1000,
            price_per_share: Coin::new(100u128, "uusd"),
            manager: manager_addr.clone(),
            royalty_bps: 500,
            collection_name: "Test Collection".to_string(),
            collection_symbol: "TEST".to_string(),
            enable_vesting: Some(false),
        };
        execute(deps.as_mut(), env.clone(), create_info, create_msg).unwrap();
        
        // First enable KYC
        let admin_info = mock_info("andr1admin", &[]);
        let enable_kyc_msg = ExecuteMsg::SetKycGate {
            property_id: 1,
            allowlist_addr: Some(Addr::unchecked("andr1allowlist")),
        };
        execute(deps.as_mut(), env.clone(), admin_info.clone(), enable_kyc_msg).unwrap();
        
        // Test: Disable KYC gate
        let disable_kyc_msg = ExecuteMsg::SetKycGate {
            property_id: 1,
            allowlist_addr: None,
        };
        
        let res = execute(deps.as_mut(), env, admin_info, disable_kyc_msg).unwrap();
        assert_eq!(res.attributes[0].value, "set_kyc_gate");
        assert_eq!(res.attributes[1].value, "1");
        assert_eq!(res.attributes[2].value, "false");
        
        // Verify KYC config was updated
        let kyc_config = KYC_CONFIGS.load(&deps.storage, 1u64).unwrap();
        assert_eq!(kyc_config.allowlist_addr, None);
        assert!(!kyc_config.required);
    }
}
