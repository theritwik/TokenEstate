#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{
    to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
};
use cw2::set_contract_version;

use crate::error::{ContractError, ContractResult};
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg};
use crate::state::{PropertyInfo, Config, TokenHolder, PROPERTY_INFO, CONFIG, TOKEN_HOLDERS, PAUSED};
use crate::execute;
use crate::query;

// Contract metadata
const CONTRACT_NAME: &str = "property-token";
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Contract instantiation entry point
/// 
/// Initializes a new property tokenization contract with the provided
/// property information and configuration. Validates all inputs and
/// sets up the initial state for token operations.
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> ContractResult<Response> {
    // Set contract version for migration purposes
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    // Validate property information
    validate_property_info(&msg.property_info)?;
    
    // Validate configuration
    validate_config(&msg.config)?;

    // Ensure the instantiator is authorized to create this property
    if msg.property_info.manager != info.sender {
        return Err(ContractError::unauthorized(
            "instantiate contract",
            "property manager"
        ));
    }

    // Store property information with creation timestamp
    let mut property_info = msg.property_info;
    property_info.created_at = env.block.time.seconds();
    property_info.updated_at = env.block.time.seconds();
    
    PROPERTY_INFO.save(deps.storage, &property_info)?;
    CONFIG.save(deps.storage, &msg.config)?;
    
    // Initialize contract as not paused
    PAUSED.save(deps.storage, &false)?;

    // If initial token holders are provided, validate and store them
    if let Some(initial_holders) = msg.initial_holders {
        for holder in initial_holders {
            validate_token_holder(&holder, &property_info)?;
            TOKEN_HOLDERS.save(deps.storage, &holder.holder, &holder)?;
        }
    }

    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("property_id", &property_info.property_id)
        .add_attribute("total_tokens", property_info.total_tokens.to_string())
        .add_attribute("total_value", property_info.total_value.to_string())
        .add_attribute("manager", property_info.manager.to_string()))
}

/// Contract execution entry point
/// 
/// Routes execution messages to appropriate handler functions.
/// All state-changing operations go through this entry point.
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> ContractResult<Response> {
    // Check if contract is paused (except for unpause operation)
    if !matches!(msg, ExecuteMsg::Unpause {}) {
        let is_paused = PAUSED.load(deps.storage)?;
        if is_paused {
            return Err(ContractError::ContractPaused);
        }
    }

    match msg {
        ExecuteMsg::PurchaseTokens { token_count, max_amount } => {
            execute::purchase_tokens(deps, env, info, token_count, max_amount)
        }
        ExecuteMsg::TransferTokens { to, token_count } => {
            execute::transfer_tokens(deps, env, info, to, token_count)
        }
        ExecuteMsg::DistributeYield { 
            total_amount, 
            period, 
            yield_type, 
            notes 
        } => {
            execute::distribute_yield(deps, env, info, total_amount, period, yield_type, notes)
        }
        ExecuteMsg::UpdateProperty { 
            name, 
            expected_yield, 
            status, 
            metadata_uri 
        } => {
            execute::update_property(deps, env, info, name, expected_yield, status, metadata_uri)
        }
        ExecuteMsg::UpdateConfig { 
            admin,
            min_investment,
            max_ownership_percentage,
            platform_fee,
            registration_open,
            fee_recipient,
        } => {
            execute::update_config(
                deps, 
                env, 
                info, 
                admin,
                min_investment,
                max_ownership_percentage,
                platform_fee,
                registration_open,
                fee_recipient,
            )
        }
        ExecuteMsg::Pause {} => {
            execute::pause_contract(deps, env, info)
        }
        ExecuteMsg::Unpause {} => {
            execute::unpause_contract(deps, env, info)
        }
    }
}

/// Contract query entry point
/// 
/// Routes query messages to appropriate handler functions.
/// All read-only operations go through this entry point.
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetProperty {} => {
            to_json_binary(&query::get_property(deps)?)
        }
        QueryMsg::GetTokenHolder { holder } => {
            to_json_binary(&query::get_token_holder(deps, holder)?)
        }
        QueryMsg::GetAllTokenHolders { start_after, limit } => {
            to_json_binary(&query::get_all_token_holders(deps, start_after, limit)?)
        }
        QueryMsg::GetYieldHistory { start_date, end_date, start_after, limit } => {
            to_json_binary(&query::get_yield_history(deps, start_date, end_date, start_after, limit)?)
        }
        QueryMsg::GetYieldDistribution { distribution_id } => {
            to_json_binary(&query::get_yield_distribution(deps, distribution_id)?)
        }
        QueryMsg::GetConfig {} => {
            to_json_binary(&query::get_config(deps)?)
        }
        QueryMsg::CalculatePurchaseCost { token_count } => {
            to_json_binary(&query::calculate_purchase_cost(deps, token_count)?)
        }
        QueryMsg::GetHolderYieldSummary { holder } => {
            to_json_binary(&query::get_holder_yield_summary(deps, holder)?)
        }
        QueryMsg::GetPropertyStats {} => {
            to_json_binary(&query::get_property_stats(deps)?)
        }
        QueryMsg::IsPaused {} => {
            to_json_binary(&query::is_paused(deps)?)
        }
    }
}

/// Validates property information during instantiation
/// 
/// Ensures all required fields are present and values are reasonable.
/// This prevents invalid properties from being tokenized.
fn validate_property_info(property_info: &PropertyInfo) -> ContractResult<()> {
    // Check required fields
    if property_info.property_id.is_empty() {
        return Err(ContractError::MissingPropertyField { 
            field: "property_id".to_string() 
        });
    }
    
    if property_info.name.is_empty() {
        return Err(ContractError::MissingPropertyField { 
            field: "name".to_string() 
        });
    }
    
    if property_info.address.is_empty() {
        return Err(ContractError::MissingPropertyField { 
            field: "address".to_string() 
        });
    }

    // Validate numeric values
    if property_info.total_value.is_zero() {
        return Err(ContractError::InvalidPropertyValue);
    }

    if property_info.total_tokens.is_zero() {
        return Err(ContractError::InvalidTokenCount);
    }

    if property_info.available_tokens > property_info.total_tokens {
        return Err(ContractError::invalid_config(
            "Available tokens cannot exceed total tokens".to_string()
        ));
    }

    // Validate expected yield is reasonable (0-100%)
    if property_info.expected_yield > cosmwasm_std::Decimal::one() {
        return Err(ContractError::InvalidYieldPercentage);
    }

    Ok(())
}

/// Validates contract configuration during instantiation
/// 
/// Ensures configuration parameters are within reasonable bounds.
fn validate_config(config: &Config) -> ContractResult<()> {
    // Validate ownership percentage limit (should be reasonable, e.g., <= 50%)
    if config.max_ownership_percentage > cosmwasm_std::Decimal::percent(50) {
        return Err(ContractError::invalid_config(
            "Maximum ownership percentage cannot exceed 50%".to_string()
        ));
    }

    // Validate platform fee is reasonable (should be < 10%)
    if config.platform_fee > cosmwasm_std::Decimal::percent(10) {
        return Err(ContractError::invalid_config(
            "Platform fee cannot exceed 10%".to_string()
        ));
    }

    // Minimum investment should be positive
    if config.min_investment.is_zero() {
        return Err(ContractError::invalid_config(
            "Minimum investment must be greater than zero".to_string()
        ));
    }

    Ok(())
}

/// Validates token holder information
/// 
/// Ensures token holder data is consistent with property constraints.
fn validate_token_holder(
    holder: &TokenHolder, 
    property_info: &PropertyInfo
) -> ContractResult<()> {
    // Check that token count doesn't exceed available tokens
    if holder.token_count > property_info.available_tokens {
        return Err(ContractError::InsufficientTokens {
            requested: holder.token_count.u128(),
            available: property_info.available_tokens.u128(),
        });
    }

    // Validate that invested amount is reasonable
    if holder.invested_amount.is_zero() && !holder.token_count.is_zero() {
        return Err(ContractError::invalid_config(
            "Invested amount must be greater than zero for non-zero token count".to_string()
        ));
    }

    Ok(())
}
