use cosmwasm_std::{Addr, Deps, Decimal, StdResult, Uint128, Order};
use crate::msg::{
    PurchaseCostResponse, YieldSummaryResponse, PropertyStatsResponse
};
use crate::state::{
    PropertyInfo, TokenHolder, YieldDistribution, Config,
    PROPERTY_INFO, CONFIG, TOKEN_HOLDERS, YIELD_DISTRIBUTIONS, PAUSED
};

/// Maximum number of items to return in paginated queries
const DEFAULT_LIMIT: u32 = 30;
const MAX_LIMIT: u32 = 100;

/// Get complete property information
pub fn get_property(deps: Deps) -> StdResult<PropertyInfo> {
    PROPERTY_INFO.load(deps.storage)
}

/// Get information about a specific token holder
pub fn get_token_holder(deps: Deps, holder: Addr) -> StdResult<Option<TokenHolder>> {
    TOKEN_HOLDERS.may_load(deps.storage, &holder)
}

/// Get all token holders with pagination support
/// 
/// Returns a list of all current token holders. Useful for yield
/// distribution calculations and ownership analysis.
pub fn get_all_token_holders(
    deps: Deps,
    start_after: Option<Addr>,
    limit: Option<u32>,
) -> StdResult<Vec<TokenHolder>> {
    let limit = limit.unwrap_or(DEFAULT_LIMIT).min(MAX_LIMIT) as usize;
    let start = start_after.as_ref().map(|addr| addr.as_ref());

    TOKEN_HOLDERS
        .range(deps.storage, start, None, Order::Ascending)
        .take(limit)
        .map(|item| item.map(|(_, holder)| holder))
        .collect()
}

/// Get yield distribution history with optional date filtering
/// 
/// Returns historical yield distributions, optionally filtered by date range.
/// Useful for tracking property performance and investor returns.
pub fn get_yield_history(
    deps: Deps,
    start_date: Option<u64>,
    end_date: Option<u64>,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<Vec<YieldDistribution>> {
    let limit = limit.unwrap_or(DEFAULT_LIMIT).min(MAX_LIMIT) as usize;
    let start = start_after.as_ref().map(|s| s.as_str());

    let distributions: Vec<YieldDistribution> = YIELD_DISTRIBUTIONS
        .range(deps.storage, start, None, Order::Ascending)
        .take(limit)
        .map(|item| item.map(|(_, distribution)| distribution))
        .collect::<StdResult<Vec<_>>>()?;

    // Apply date filtering if specified
    let filtered_distributions = distributions
        .into_iter()
        .filter(|dist| {
            // Check start date filter
            if let Some(start) = start_date {
                if dist.distributed_at < start {
                    return false;
                }
            }
            
            // Check end date filter
            if let Some(end) = end_date {
                if dist.distributed_at > end {
                    return false;
                }
            }
            
            true
        })
        .collect();

    Ok(filtered_distributions)
}

/// Get a specific yield distribution by ID
pub fn get_yield_distribution(
    deps: Deps,
    distribution_id: String,
) -> StdResult<Option<YieldDistribution>> {
    YIELD_DISTRIBUTIONS.may_load(deps.storage, &distribution_id)
}

/// Get contract configuration
pub fn get_config(deps: Deps) -> StdResult<Config> {
    CONFIG.load(deps.storage)
}

/// Calculate the cost to purchase a specific number of tokens
/// 
/// Provides detailed cost breakdown including fees and ownership limit checks.
/// Essential for frontend price calculations and user experience.
pub fn calculate_purchase_cost(
    deps: Deps,
    token_count: Uint128,
) -> StdResult<PurchaseCostResponse> {
    let property_info = PROPERTY_INFO.load(deps.storage)?;
    let config = CONFIG.load(deps.storage)?;

    // Calculate base cost
    let price_per_token = property_info.price_per_token()?;
    let base_cost = price_per_token * token_count;
    
    // Calculate platform fee
    let platform_fee = base_cost * config.platform_fee;
    let total_cost = base_cost + platform_fee;

    // Check if purchase would exceed ownership limits
    // This is an estimate assuming the buyer has no existing tokens
    let ownership_percentage = property_info.ownership_percentage(token_count);
    let exceeds_ownership_limit = ownership_percentage > config.max_ownership_percentage;

    Ok(PurchaseCostResponse {
        base_cost,
        platform_fee,
        total_cost,
        price_per_token,
        exceeds_ownership_limit,
    })
}

/// Get comprehensive yield summary for a specific holder
/// 
/// Provides detailed analytics about a holder's investment performance,
/// including total returns, distribution history, and ownership metrics.
pub fn get_holder_yield_summary(
    deps: Deps,
    holder: Addr,
) -> StdResult<YieldSummaryResponse> {
    let property_info = PROPERTY_INFO.load(deps.storage)?;
    
    // Get holder information
    let holder_info = TOKEN_HOLDERS.may_load(deps.storage, &holder)?
        .unwrap_or_else(|| TokenHolder {
            holder: holder.clone(),
            token_count: Uint128::zero(),
            invested_amount: Uint128::zero(),
            first_acquired: 0,
            last_acquired: 0,
            total_yield_received: Uint128::zero(),
        });

    // Calculate ownership percentage
    let ownership_percentage = property_info.ownership_percentage(holder_info.token_count);

    // Calculate average yield per token
    let average_yield_per_token = if holder_info.token_count.is_zero() {
        Decimal::zero()
    } else {
        Decimal::from_ratio(holder_info.total_yield_received, holder_info.token_count)
    };

    // Count distributions received (approximate - in a real implementation,
    // you might want to track this more precisely)
    let all_distributions: Vec<YieldDistribution> = YIELD_DISTRIBUTIONS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| item.map(|(_, distribution)| distribution))
        .collect::<StdResult<Vec<_>>>()?;

    // Filter distributions that occurred after holder first acquired tokens
    let relevant_distributions: Vec<&YieldDistribution> = all_distributions
        .iter()
        .filter(|dist| dist.distributed_at >= holder_info.first_acquired)
        .collect();

    let distribution_count = relevant_distributions.len() as u64;
    let last_distribution_date = relevant_distributions
        .iter()
        .map(|dist| dist.distributed_at)
        .max();

    Ok(YieldSummaryResponse {
        holder: holder_info.holder,
        token_count: holder_info.token_count,
        ownership_percentage,
        total_yield_received: holder_info.total_yield_received,
        average_yield_per_token,
        distribution_count,
        last_distribution_date,
    })
}

/// Get comprehensive property statistics and analytics
/// 
/// Provides key metrics about the property's tokenization status,
/// holder distribution, and yield performance.
pub fn get_property_stats(deps: Deps) -> StdResult<PropertyStatsResponse> {
    let property_info = PROPERTY_INFO.load(deps.storage)?;

    // Count total unique holders
    let all_holders: Vec<TokenHolder> = TOKEN_HOLDERS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| item.map(|(_, holder)| holder))
        .collect::<StdResult<Vec<_>>>()?;

    let total_holders = all_holders.len() as u64;

    // Calculate tokenization percentage
    let tokens_sold = property_info.total_tokens - property_info.available_tokens;
    let tokenization_percentage = property_info.ownership_percentage(tokens_sold);

    // Calculate total amount raised from token sales
    let total_raised: Uint128 = all_holders
        .iter()
        .map(|holder| holder.invested_amount)
        .sum();

    // Get all yield distributions
    let all_distributions: Vec<YieldDistribution> = YIELD_DISTRIBUTIONS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| item.map(|(_, distribution)| distribution))
        .collect::<StdResult<Vec<_>>>()?;

    // Calculate total yield distributed
    let total_yield_distributed: Uint128 = all_distributions
        .iter()
        .map(|dist| dist.total_amount)
        .sum();

    let distribution_count = all_distributions.len() as u64;

    // Find last distribution date
    let last_distribution_date = all_distributions
        .iter()
        .map(|dist| dist.distributed_at)
        .max();

    // Calculate average holding size
    let average_holding_size = if total_holders > 0 {
        Decimal::from_ratio(tokens_sold, total_holders)
    } else {
        Decimal::zero()
    };

    Ok(PropertyStatsResponse {
        total_holders,
        tokenization_percentage,
        total_raised,
        total_yield_distributed,
        distribution_count,
        average_holding_size,
        last_distribution_date,
        current_valuation: property_info.total_value,
    })
}

/// Check if the contract is currently paused
pub fn is_paused(deps: Deps) -> StdResult<bool> {
    PAUSED.load(deps.storage)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};
    use cosmwasm_std::{from_json, Addr, Decimal, Uint128};
    use crate::state::{PropertyInfo, PropertyStatus, Config};

    /// Helper function to create a test property
    fn mock_property_info() -> PropertyInfo {
        PropertyInfo {
            property_id: "TEST-001".to_string(),
            name: "Test Property".to_string(),
            address: "123 Test St".to_string(),
            total_value: Uint128::new(1_000_000_000_000), // $1M in micro-USD
            total_tokens: Uint128::new(1000),
            available_tokens: Uint128::new(500),
            manager: Addr::unchecked("manager"),
            expected_yield: Decimal::percent(8),
            status: PropertyStatus::Active,
            metadata_uri: Some("ipfs://test".to_string()),
            created_at: 1640995200, // 2022-01-01
            updated_at: 1640995200,
        }
    }

    /// Helper function to create test config
    fn mock_config() -> Config {
        Config {
            admin: Addr::unchecked("admin"),
            min_investment: Uint128::new(1000_000_000), // $1000 in micro-USD
            max_ownership_percentage: Decimal::percent(25),
            platform_fee: Decimal::percent(2),
            registration_open: true,
            fee_recipient: Addr::unchecked("fee_recipient"),
        }
    }

    #[test]
    fn test_get_property() {
        let mut deps = mock_dependencies();
        let property = mock_property_info();
        
        // Store property
        PROPERTY_INFO.save(&mut deps.storage, &property).unwrap();
        
        // Query property
        let result = get_property(deps.as_ref()).unwrap();
        assert_eq!(result.property_id, "TEST-001");
        assert_eq!(result.total_value, Uint128::new(1_000_000_000_000));
    }

    #[test]
    fn test_calculate_purchase_cost() {
        let mut deps = mock_dependencies();
        let property = mock_property_info();
        let config = mock_config();
        
        // Store state
        PROPERTY_INFO.save(&mut deps.storage, &property).unwrap();
        CONFIG.save(&mut deps.storage, &config).unwrap();
        
        // Calculate cost for 100 tokens
        let result = calculate_purchase_cost(deps.as_ref(), Uint128::new(100)).unwrap();
        
        // Expected: 100 tokens * (1M / 1000) = 100M micro-USD base cost
        // Fee: 100M * 2% = 2M micro-USD
        // Total: 102M micro-USD
        assert_eq!(result.base_cost, Uint128::new(100_000_000_000));
        assert_eq!(result.platform_fee, Uint128::new(2_000_000_000));
        assert_eq!(result.total_cost, Uint128::new(102_000_000_000));
        assert!(!result.exceeds_ownership_limit); // 10% < 25% limit
    }

    #[test]
    fn test_calculate_purchase_cost_exceeds_limit() {
        let mut deps = mock_dependencies();
        let property = mock_property_info();
        let config = mock_config();
        
        PROPERTY_INFO.save(&mut deps.storage, &property).unwrap();
        CONFIG.save(&mut deps.storage, &config).unwrap();
        
        // Calculate cost for 300 tokens (30% ownership)
        let result = calculate_purchase_cost(deps.as_ref(), Uint128::new(300)).unwrap();
        
        assert!(result.exceeds_ownership_limit); // 30% > 25% limit
    }

    #[test]
    fn test_is_paused() {
        let mut deps = mock_dependencies();
        
        // Initially not paused
        PAUSED.save(&mut deps.storage, &false).unwrap();
        assert!(!is_paused(deps.as_ref()).unwrap());
        
        // Set to paused
        PAUSED.save(&mut deps.storage, &true).unwrap();
        assert!(is_paused(deps.as_ref()).unwrap());
    }
}
