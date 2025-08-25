use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
};
use cw2::set_contract_version;

use crate::execute;
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg};
use crate::query;
use crate::state::{Config, CONFIG};

// Contract metadata
const CONTRACT_NAME: &str = "contracts-rent-distributor";
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Instantiate the rent distributor contract
#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, contracts_utils::ContractError> {
    // Validate instantiate message
    msg.validate()?;

    // Set contract version
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    // Create and validate config
    let config = Config {
        hub_addr: deps.api.addr_validate(&msg.hub_addr)?,
        cw721_addr: deps.api.addr_validate(&msg.cw721_addr)?,
        splitter_addr: msg.splitter_addr
            .as_ref()
            .map(|addr| deps.api.addr_validate(addr))
            .transpose()?,
        min_payout_amount: msg.min_payout_amount,
    };
    config.validate()?;

    // Store config
    CONFIG.save(deps.storage, &config)?;

    // Initialize total distributed to zero
    crate::state::TOTAL_DISTRIBUTED.save(deps.storage, &cosmwasm_std::Uint128::zero())?;

    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("creator", info.sender)
        .add_attribute("hub_addr", config.hub_addr)
        .add_attribute("cw721_addr", config.cw721_addr)
        .add_attribute("min_payout_amount", config.min_payout_amount))
}

/// Execute contract operations
#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, contracts_utils::ContractError> {
    // Validate execute message
    msg.validate()?;

    match msg {
        ExecuteMsg::Distribute { property_id, total } => {
            execute::distribute_rent(deps, env, info, property_id, total)
        }
        ExecuteMsg::UpdateConfig {
            hub_addr,
            cw721_addr,
            splitter_addr,
            min_payout_amount,
        } => execute::update_config(
            deps,
            info,
            hub_addr,
            cw721_addr,
            splitter_addr,
            min_payout_amount,
        ),
    }
}

/// Query contract information
#[entry_point]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::Config {} => to_json_binary(&query::config(deps)?),
        QueryMsg::DistributionSnapshot { property_id } => {
            to_json_binary(&query::distribution_snapshot(deps, property_id)?)
        }
        QueryMsg::DistributionHistory {
            property_id,
            start_after,
            limit,
        } => to_json_binary(&query::distribution_history(
            deps,
            property_id,
            start_after,
            limit,
        )?),
        QueryMsg::TotalDistributed {} => to_json_binary(&query::total_distributed(deps)?),
        QueryMsg::DistributionPreview { property_id, total } => {
            to_json_binary(&query::distribution_preview(deps, env, property_id, total)?)
        }
    }
}

/// Contract migration (placeholder)
#[entry_point]
pub fn migrate(
    _deps: DepsMut,
    _env: Env,
    _msg: cosmwasm_std::Empty,
) -> Result<Response, contracts_utils::ContractError> {
    Ok(Response::default())
}
