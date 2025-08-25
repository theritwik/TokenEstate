use cosmwasm_std::{Deps, Env, StdResult, Addr, Coin, Uint128};

use crate::msg::{
    PropertyResponse, PropertiesResponse, SharesResponse, PayoutResponse,
    ConfigResponse, KycConfigResponse, PropertyStatsResponse, PlatformStatsResponse,
    TransferLockResponse, TransferLocksResponse, MarketplaceListingResponse, 
    MarketplaceListingsResponse, NftTransferGuardResponse,
};
use crate::state::{
    CONFIG, PROPERTIES, KYC_CONFIGS, PAUSED, TRANSFER_LOCKS, MARKETPLACE_LISTINGS, 
    LOCKS_BY_PROPERTY, LISTINGS_BY_SELLER, load_property,
};
use contracts_utils::ContractError;

/// Get detailed information about a specific property
pub fn get_property(deps: Deps, property_id: u64) -> StdResult<PropertyResponse> {
    let property = load_property(deps.storage, property_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("Property"))?;
    
    Ok(PropertyResponse { property })
}

/// List properties with optional pagination
pub fn list_properties(
    deps: Deps,
    start_after: Option<u64>,
    limit: Option<u32>,
) -> StdResult<PropertiesResponse> {
    let limit = limit.unwrap_or(30).min(100) as usize;
    let start = start_after.map(|id| cosmwasm_std::Bound::exclusive(id));
    
    let properties: StdResult<Vec<_>> = PROPERTIES
        .range(deps.storage, start, None, cosmwasm_std::Order::Ascending)
        .take(limit)
        .map(|item| item.map(|(_, property)| property))
        .collect();
    
    Ok(PropertiesResponse {
        properties: properties?,
    })
}

/// Get share ownership information for a specific owner and property
pub fn my_shares(
    deps: Deps,
    _env: Env,
    property_id: u64,
    owner: Addr,
) -> StdResult<SharesResponse> {
    let property = load_property(deps.storage, property_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("Property"))?;
    
    // In a real implementation, we would query the CW721 contract for actual ownership
    // For now, we'll return placeholder data
    let shares_owned = 0u64; // This would be queried from the NFT contract
    let tokens_owned: Vec<String> = vec![]; // List of token IDs owned
    
    let ownership_percentage = if property.minted_shares > 0 {
        let percentage = (shares_owned as f64 / property.minted_shares as f64) * 100.0;
        format!("{:.2}%", percentage)
    } else {
        "0.00%".to_string()
    };
    
    Ok(SharesResponse {
        property_id,
        owner,
        shares_owned,
        tokens_owned,
        ownership_percentage,
    })
}

/// Calculate projected payout for a given rent amount
pub fn projected_payout(
    deps: Deps,
    property_id: u64,
    amount: Coin,
) -> StdResult<PayoutResponse> {
    let property = load_property(deps.storage, property_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("Property"))?;
    
    if property.minted_shares == 0 {
        return Ok(PayoutResponse {
            property_id,
            total_rent: amount.clone(),
            amount_per_share: Coin {
                denom: amount.denom.clone(),
                amount: Uint128::zero(),
            },
            estimated_payout: Coin {
                denom: amount.denom,
                amount: Uint128::zero(),
            },
        });
    }
    
    // Calculate amount per share
    let amount_per_share = Coin {
        denom: amount.denom.clone(),
        amount: amount.amount / Uint128::from(property.minted_shares),
    };
    
    // For demonstration, assume the querying user owns 1 share
    // In reality, this would be calculated based on actual ownership
    let estimated_payout = amount_per_share.clone();
    
    Ok(PayoutResponse {
        property_id,
        total_rent: amount,
        amount_per_share,
        estimated_payout,
    })
}

/// Get contract configuration
pub fn get_config(deps: Deps) -> StdResult<ConfigResponse> {
    let config = CONFIG.load(deps.storage)?;
    Ok(ConfigResponse { config })
}

/// Get KYC configuration for a property
pub fn get_kyc_config(deps: Deps, property_id: u64) -> StdResult<KycConfigResponse> {
    // Verify property exists
    let _property = load_property(deps.storage, property_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("Property"))?;
    
    let kyc_config = KYC_CONFIGS.may_load(deps.storage, property_id)?;
    
    Ok(KycConfigResponse {
        property_id,
        kyc_config,
    })
}

/// Check if the contract is paused
pub fn is_paused(deps: Deps) -> StdResult<bool> {
    PAUSED.load(deps.storage)
}

/// Get property statistics
pub fn get_property_stats(
    deps: Deps,
    _env: Env,
    property_id: u64,
) -> StdResult<PropertyStatsResponse> {
    let property = load_property(deps.storage, property_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("Property"))?;
    
    // Calculate total value
    let total_value = Coin {
        denom: property.price_per_share.denom.clone(),
        amount: property.price_per_share.amount * Uint128::from(property.total_shares),
    };
    
    // In a real implementation, these would be queried from the NFT contract
    let unique_shareholders = if property.minted_shares > 0 { 1u64 } else { 0u64 }; // Placeholder
    let average_holding = if unique_shareholders > 0 {
        property.minted_shares / unique_shareholders
    } else {
        0
    };
    
    Ok(PropertyStatsResponse {
        property_id,
        total_shares: property.total_shares,
        minted_shares: property.minted_shares,
        remaining_shares: property.remaining_shares(),
        total_value,
        total_rent_collected: property.total_rent_collected,
        unique_shareholders,
        average_holding,
        is_sold_out: property.is_sold_out(),
    })
}

/// Get global platform statistics
pub fn get_platform_stats(deps: Deps, _env: Env) -> StdResult<PlatformStatsResponse> {
    // Count total properties
    let properties: Vec<_> = PROPERTIES
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .collect::<StdResult<Vec<_>>>()?;
    
    let total_properties = properties.len() as u64;
    let mut total_value_by_denom: std::collections::HashMap<String, Uint128> = std::collections::HashMap::new();
    let mut total_rent_by_denom: std::collections::HashMap<String, Uint128> = std::collections::HashMap::new();
    let mut active_properties = 0u64;
    
    for (_, property) in properties {
        if property.is_active {
            active_properties += 1;
        }
        
        // Aggregate total value
        let property_value = property.price_per_share.amount * Uint128::from(property.total_shares);
        *total_value_by_denom.entry(property.price_per_share.denom.clone()).or_insert(Uint128::zero()) += property_value;
        
        // Aggregate total rent
        *total_rent_by_denom.entry(property.total_rent_collected.denom.clone()).or_insert(Uint128::zero()) += property.total_rent_collected.amount;
    }
    
    // Convert HashMaps to Vec<Coin>
    let total_value_locked: Vec<Coin> = total_value_by_denom
        .into_iter()
        .map(|(denom, amount)| Coin { denom, amount })
        .collect();
    
    let total_rent_distributed: Vec<Coin> = total_rent_by_denom
        .into_iter()
        .map(|(denom, amount)| Coin { denom, amount })
        .collect();
    
    // In a real implementation, this would be calculated from NFT ownership data
    let total_shareholders = if total_properties > 0 { total_properties } else { 0 };
    
    Ok(PlatformStatsResponse {
        total_properties,
        total_value_locked,
        total_rent_distributed,
        total_shareholders,
        active_properties,
    })
}

/// Check if an NFT transfer is locked
pub fn is_transfer_locked(
    deps: Deps,
    env: Env,
    property_id: u64,
    token_id: String,
) -> StdResult<TransferLockResponse> {
    // Load property to get NFT contract address
    let property = load_property(deps.storage, property_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("Property"))?;
    
    // Check for transfer lock
    let lock_key = (property.nft_addr.to_string(), token_id);
    let lock = TRANSFER_LOCKS.may_load(deps.storage, lock_key)?;
    
    let (is_locked, lock_info) = match lock {
        Some(lock) => {
            let is_active = lock.is_active(env.block.height, env.block.time);
            (is_active, if is_active { Some(lock) } else { None })
        }
        None => (false, None),
    };
    
    Ok(TransferLockResponse { is_locked, lock_info })
}

/// Get all transfer locks for a property
pub fn get_transfer_locks(
    deps: Deps,
    property_id: u64,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<TransferLocksResponse> {
    // Verify property exists
    let property = load_property(deps.storage, property_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("Property"))?;
    
    let limit = limit.unwrap_or(30).min(100) as usize;
    
    // Get token IDs from property index
    let token_ids = LOCKS_BY_PROPERTY
        .may_load(deps.storage, property_id)?
        .unwrap_or_default();
    
    let mut locks = Vec::new();
    let mut start_index = 0;
    
    // Find starting position if start_after is provided
    if let Some(start_token) = start_after {
        start_index = token_ids.iter().position(|id| id > &start_token).unwrap_or(token_ids.len());
    }
    
    // Collect locks up to the limit
    for token_id in token_ids.iter().skip(start_index).take(limit) {
        let lock_key = (property.nft_addr.to_string(), token_id.clone());
        if let Some(lock) = TRANSFER_LOCKS.may_load(deps.storage, lock_key)? {
            locks.push(lock);
        }
    }
    
    Ok(TransferLocksResponse { locks })
}

/// Get marketplace listing information
pub fn get_marketplace_listing(
    deps: Deps,
    property_id: u64,
    token_id: String,
) -> StdResult<MarketplaceListingResponse> {
    // Verify property exists
    let _property = load_property(deps.storage, property_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("Property"))?;
    
    let listing_key = (property_id, token_id);
    let listing = MARKETPLACE_LISTINGS.may_load(deps.storage, listing_key)?;
    
    Ok(MarketplaceListingResponse { listing })
}

/// Get all marketplace listings for a property
pub fn get_marketplace_listings(
    deps: Deps,
    property_id: u64,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<MarketplaceListingsResponse> {
    // Verify property exists
    let _property = load_property(deps.storage, property_id)
        .map_err(|_| cosmwasm_std::StdError::not_found("Property"))?;
    
    let limit = limit.unwrap_or(30).min(100) as usize;
    let start = start_after.map(|token| cosmwasm_std::Bound::exclusive((property_id, token)));
    
    let listings: StdResult<Vec<_>> = MARKETPLACE_LISTINGS
        .prefix(property_id)
        .range(deps.storage, start, None, cosmwasm_std::Order::Ascending)
        .take(limit)
        .map(|item| item.map(|(_, listing)| listing))
        .collect();
    
    Ok(MarketplaceListingsResponse {
        listings: listings?,
    })
}

/// Get all marketplace listings by a seller
pub fn get_listings_by_seller(
    deps: Deps,
    seller: Addr,
    start_after: Option<(u64, String)>,
    limit: Option<u32>,
) -> StdResult<MarketplaceListingsResponse> {
    let limit = limit.unwrap_or(30).min(100) as usize;
    
    // Get seller's listing keys
    let seller_key = seller.to_string();
    let listing_keys = LISTINGS_BY_SELLER
        .may_load(deps.storage, seller_key)?
        .unwrap_or_default();
    
    let mut listings = Vec::new();
    let mut start_index = 0;
    
    // Find starting position if start_after is provided
    if let Some(start_key) = start_after {
        start_index = listing_keys.iter().position(|key| key > &start_key).unwrap_or(listing_keys.len());
    }
    
    // Collect listings up to the limit
    for (property_id, token_id) in listing_keys.iter().skip(start_index).take(limit) {
        let listing_key = (*property_id, token_id.clone());
        if let Some(listing) = MARKETPLACE_LISTINGS.may_load(deps.storage, listing_key)? {
            listings.push(listing);
        }
    }
    
    Ok(MarketplaceListingsResponse { listings })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::{mock_dependencies, mock_env};
    use cosmwasm_std::{Addr, Coin, Uint128};
    use crate::state::{Property, Config, Modules, KycConfig};
    
    fn setup_test_property() -> Property {
        Property {
            id: 1,
            name: "Test Property".to_string(),
            location: "123 Test St".to_string(),
            ipfs_cid: "QmTest123".to_string(),
            total_shares: 1000,
            minted_shares: 300,
            price_per_share: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(100u128),
            },
            nft_addr: Addr::unchecked("nft_addr"),
            marketplace_addr: Addr::unchecked("marketplace_addr"),
            splitter_addr: Addr::unchecked("splitter_addr"),
            vesting_addr: None,
            manager: Addr::unchecked("andr1manager"),
            royalty_bps: 250,
            is_active: true,
            total_rent_collected: Coin {
                denom: "uandr".to_string(),
                amount: Uint128::from(5000u128),
            },
            created_at: 12345,
        }
    }
    
    #[test]
    fn test_get_property() {
        let mut deps = mock_dependencies();
        let property = setup_test_property();
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        let result = get_property(deps.as_ref(), 1).unwrap();
        assert_eq!(result.property.id, 1);
        assert_eq!(result.property.name, "Test Property");
    }
    
    #[test]
    fn test_get_property_not_found() {
        let deps = mock_dependencies();
        let result = get_property(deps.as_ref(), 999);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_list_properties() {
        let mut deps = mock_dependencies();
        let property1 = setup_test_property();
        let mut property2 = property1.clone();
        property2.id = 2;
        property2.name = "Property 2".to_string();
        
        PROPERTIES.save(&mut deps.storage, 1, &property1).unwrap();
        PROPERTIES.save(&mut deps.storage, 2, &property2).unwrap();
        
        let result = list_properties(deps.as_ref(), None, None).unwrap();
        assert_eq!(result.properties.len(), 2);
        assert_eq!(result.properties[0].id, 1);
        assert_eq!(result.properties[1].id, 2);
    }
    
    #[test]
    fn test_list_properties_with_pagination() {
        let mut deps = mock_dependencies();
        let property1 = setup_test_property();
        let mut property2 = property1.clone();
        property2.id = 2;
        
        PROPERTIES.save(&mut deps.storage, 1, &property1).unwrap();
        PROPERTIES.save(&mut deps.storage, 2, &property2).unwrap();
        
        // Test limit
        let result = list_properties(deps.as_ref(), None, Some(1)).unwrap();
        assert_eq!(result.properties.len(), 1);
        assert_eq!(result.properties[0].id, 1);
        
        // Test start_after
        let result = list_properties(deps.as_ref(), Some(1), None).unwrap();
        assert_eq!(result.properties.len(), 1);
        assert_eq!(result.properties[0].id, 2);
    }
    
    #[test]
    fn test_my_shares() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let property = setup_test_property();
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        let owner = Addr::unchecked("andr1owner");
        let result = my_shares(deps.as_ref(), env, 1, owner.clone()).unwrap();
        
        assert_eq!(result.property_id, 1);
        assert_eq!(result.owner, owner);
        // Note: shares_owned would be 0 in this test since we're not actually querying NFTs
    }
    
    #[test]
    fn test_projected_payout() {
        let mut deps = mock_dependencies();
        let property = setup_test_property();
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        let rent_amount = Coin {
            denom: "uandr".to_string(),
            amount: Uint128::from(3000u128),
        };
        
        let result = projected_payout(deps.as_ref(), 1, rent_amount.clone()).unwrap();
        
        assert_eq!(result.property_id, 1);
        assert_eq!(result.total_rent, rent_amount);
        // Amount per share should be 3000 / 300 = 10
        assert_eq!(result.amount_per_share.amount, Uint128::from(10u128));
    }
    
    #[test]
    fn test_projected_payout_no_minted_shares() {
        let mut deps = mock_dependencies();
        let mut property = setup_test_property();
        property.minted_shares = 0;
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        let rent_amount = Coin {
            denom: "uandr".to_string(),
            amount: Uint128::from(1000u128),
        };
        
        let result = projected_payout(deps.as_ref(), 1, rent_amount.clone()).unwrap();
        
        assert_eq!(result.amount_per_share.amount, Uint128::zero());
        assert_eq!(result.estimated_payout.amount, Uint128::zero());
    }
    
    #[test]
    fn test_get_config() {
        let mut deps = mock_dependencies();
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
        CONFIG.save(&mut deps.storage, &config).unwrap();
        
        let result = get_config(deps.as_ref()).unwrap();
        assert_eq!(result.config.admin, Addr::unchecked("andr1admin"));
        assert!(result.config.andromeda_modules.is_some());
    }
    
    #[test]
    fn test_get_kyc_config() {
        let mut deps = mock_dependencies();
        let property = setup_test_property();
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        let kyc_config = KycConfig {
            allowlist_addr: Some(Addr::unchecked("andr1allowlist")),
            required: true,
        };
        KYC_CONFIGS.save(&mut deps.storage, 1, &kyc_config).unwrap();
        
        let result = get_kyc_config(deps.as_ref(), 1).unwrap();
        assert_eq!(result.property_id, 1);
        assert!(result.kyc_config.is_some());
        let config = result.kyc_config.unwrap();
        assert_eq!(config.allowlist_addr, Some(Addr::unchecked("andr1allowlist")));
        assert!(config.required);
    }
    
    #[test]
    fn test_is_paused() {
        let mut deps = mock_dependencies();
        PAUSED.save(&mut deps.storage, &true).unwrap();
        
        let result = is_paused(deps.as_ref()).unwrap();
        assert!(result);
    }
    
    #[test]
    fn test_get_property_stats() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let property = setup_test_property();
        PROPERTIES.save(&mut deps.storage, 1, &property).unwrap();
        
        let result = get_property_stats(deps.as_ref(), env, 1).unwrap();
        
        assert_eq!(result.property_id, 1);
        assert_eq!(result.total_shares, 1000);
        assert_eq!(result.minted_shares, 300);
        assert_eq!(result.remaining_shares, 700);
        assert!(!result.is_sold_out);
        assert_eq!(result.total_value.amount, Uint128::from(100000u128)); // 1000 * 100
    }
    
    #[test]
    fn test_get_platform_stats() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        
        let property1 = setup_test_property();
        let mut property2 = property1.clone();
        property2.id = 2;
        property2.is_active = false;
        
        PROPERTIES.save(&mut deps.storage, 1, &property1).unwrap();
        PROPERTIES.save(&mut deps.storage, 2, &property2).unwrap();
        
        let result = get_platform_stats(deps.as_ref(), env).unwrap();
        
        assert_eq!(result.total_properties, 2);
        assert_eq!(result.active_properties, 1);
        assert_eq!(result.total_shareholders, 2);
        
        // Check total value locked
        assert_eq!(result.total_value_locked.len(), 1);
        assert_eq!(result.total_value_locked[0].denom, "uandr");
        assert_eq!(result.total_value_locked[0].amount, Uint128::from(200000u128)); // 2 * 100000
    }
}
