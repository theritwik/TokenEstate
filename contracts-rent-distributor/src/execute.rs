use cosmwasm_std::{
    BankMsg, Coin, CosmosMsg, Deps, DepsMut, Env, MessageInfo, Order, Response, StdResult, Uint128,
};
use cw721::{Cw721QueryMsg, TokensResponse};
use std::collections::HashMap;

use crate::msg::RecipientInfo;
use crate::state::{Config, DistributionSnapshot, CONFIG, DISTRIBUTION_SNAPSHOTS, TOTAL_DISTRIBUTED};

/// Maximum number of tokens to query per pagination request
const TOKENS_QUERY_LIMIT: u32 = 100;

/// Distribute rent to NFT holders for a specific property
pub fn distribute_rent(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    property_id: u64,
    total: Coin,
) -> Result<Response, contracts_utils::ContractError> {
    let config = CONFIG.load(deps.storage)?;

    // Only the hub contract can initiate distributions
    if info.sender != config.hub_addr {
        return Err(contracts_utils::ContractError::Unauthorized {
            msg: "Only hub contract can distribute rent".to_string(),
        });
    }

    // Verify the contract has sufficient funds
    let contract_balance = deps
        .querier
        .query_balance(&env.contract.address, &total.denom)?;
    
    if contract_balance.amount < total.amount {
        return Err(contracts_utils::ContractError::InvalidInput {
            msg: format!(
                "Insufficient contract balance: {} < {}",
                contract_balance.amount, total.amount
            ),
        });
    }

    // Get all token holders and their share counts
    let recipients = get_token_holders_with_shares(deps.as_ref(), &config, property_id)?;

    if recipients.is_empty() {
        return Err(contracts_utils::ContractError::InvalidInput {
            msg: "No token holders found for property".to_string(),
        });
    }

    // Calculate total shares
    let total_shares: u64 = recipients.iter().map(|r| r.share_count).sum();

    if total_shares == 0 {
        return Err(contracts_utils::ContractError::InvalidInput {
            msg: "No shares found for property".to_string(),
        });
    }

    // Build distribution messages
    let mut messages: Vec<CosmosMsg> = Vec::new();
    let mut actual_distributed = Uint128::zero();
    let mut filtered_recipients = 0u32;

    for recipient in &recipients {
        // Calculate proportional payout
        let payout_amount = total.amount
            .multiply_ratio(recipient.share_count, total_shares);

        // Skip if below minimum payout threshold
        if payout_amount < config.min_payout_amount {
            filtered_recipients += 1;
            continue;
        }

        // Create bank send message
        let payout_coin = Coin {
            denom: total.denom.clone(),
            amount: payout_amount,
        };

        messages.push(CosmosMsg::Bank(BankMsg::Send {
            to_address: recipient.address.to_string(),
            amount: vec![payout_coin],
        }));

        actual_distributed += payout_amount;
    }

    // Create distribution snapshot
    let snapshot = DistributionSnapshot {
        property_id,
        total_amount: Coin {
            denom: total.denom.clone(),
            amount: actual_distributed,
        },
        snapshot_height: env.block.height,
        recipient_count: (recipients.len() as u32) - filtered_recipients,
        total_shares,
    };

    // Store snapshot
    DISTRIBUTION_SNAPSHOTS.save(deps.storage, property_id, &snapshot)?;

    // Update total distributed
    let current_total = TOTAL_DISTRIBUTED.load(deps.storage)?;
    TOTAL_DISTRIBUTED.save(deps.storage, &(current_total + actual_distributed))?;

    // Create response with distribution event
    let response = Response::new()
        .add_messages(messages)
        .add_attribute("method", "distribute_rent")
        .add_attribute("property_id", property_id.to_string())
        .add_attribute("total_amount", total.amount)
        .add_attribute("actual_distributed", actual_distributed)
        .add_attribute("recipient_count", snapshot.recipient_count.to_string())
        .add_attribute("total_shares", total_shares.to_string())
        .add_attribute("filtered_recipients", filtered_recipients.to_string())
        .add_attribute("snapshot_height", env.block.height.to_string());

    // Emit rent distribution event using contracts-utils
    let event_response = contracts_utils::events::event_rent_distributed(
        property_id,
        snapshot.recipient_count,
        &snapshot.total_amount,
        env.block.height,
    );

    Ok(response.add_attributes(event_response.attributes))
}

/// Update contract configuration (admin only)
pub fn update_config(
    deps: DepsMut,
    info: MessageInfo,
    hub_addr: Option<String>,
    cw721_addr: Option<String>,
    splitter_addr: Option<String>,
    min_payout_amount: Option<Uint128>,
) -> Result<Response, contracts_utils::ContractError> {
    let mut config = CONFIG.load(deps.storage)?;

    // Only the current hub can update config (acts as admin)
    if info.sender != config.hub_addr {
        return Err(contracts_utils::ContractError::Unauthorized {
            msg: "Only hub contract can update config".to_string(),
        });
    }

    // Update fields if provided
    if let Some(addr) = hub_addr {
        config.hub_addr = deps.api.addr_validate(&addr)?;
    }
    if let Some(addr) = cw721_addr {
        config.cw721_addr = deps.api.addr_validate(&addr)?;
    }
    if let Some(addr) = splitter_addr {
        config.splitter_addr = Some(deps.api.addr_validate(&addr)?);
    }
    if let Some(amount) = min_payout_amount {
        config.min_payout_amount = amount;
    }

    // Validate updated config
    config.validate()?;

    // Save config
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("method", "update_config")
        .add_attribute("hub_addr", config.hub_addr.to_string())
        .add_attribute("cw721_addr", config.cw721_addr.to_string())
        .add_attribute("min_payout_amount", config.min_payout_amount.to_string()))
}

/// Get all token holders and their share counts for a property
fn get_token_holders_with_shares(
    deps: Deps,
    config: &Config,
    property_id: u64,
) -> StdResult<Vec<RecipientInfo>> {
    let mut all_tokens = Vec::new();
    let mut start_after: Option<String> = None;

    // Paginate through all tokens for the property
    loop {
        let tokens_response: TokensResponse = deps.querier.query_wasm_smart(
            &config.cw721_addr,
            &Cw721QueryMsg::Tokens {
                owner: None,
                start_after: start_after.clone(),
                limit: Some(TOKENS_QUERY_LIMIT),
            },
        )?;

        if tokens_response.tokens.is_empty() {
            break;
        }

        // Filter tokens that belong to this property
        for token_id in &tokens_response.tokens {
            // Token ID format: "property_{property_id}_{share_id}"
            if token_id.starts_with(&format!("property_{}_", property_id)) {
                all_tokens.push(token_id.clone());
            }
        }

        // Check if we've reached the end
        if tokens_response.tokens.len() < TOKENS_QUERY_LIMIT as usize {
            break;
        }

        // Set start_after for next iteration
        start_after = tokens_response.tokens.last().cloned();
    }

    // Aggregate by owner
    let mut owner_shares: HashMap<String, u64> = HashMap::new();

    for token_id in all_tokens {
        // Query owner for each token
        let owner_response: cw721::OwnerOfResponse = deps.querier.query_wasm_smart(
            &config.cw721_addr,
            &Cw721QueryMsg::OwnerOf {
                token_id,
                include_expired: None,
            },
        )?;

        // Increment share count for owner
        *owner_shares.entry(owner_response.owner).or_insert(0) += 1;
    }

    // Convert to RecipientInfo vector
    let mut recipients = Vec::new();
    for (owner, share_count) in owner_shares {
        recipients.push(RecipientInfo {
            address: deps.api.addr_validate(&owner)?,
            share_count,
            payout_amount: Uint128::zero(), // Will be calculated later
        });
    }

    // Sort by address for deterministic ordering
    recipients.sort_by(|a, b| a.address.cmp(&b.address));

    Ok(recipients)
}

/// Calculate distribution preview without executing
pub fn calculate_distribution_preview(
    deps: Deps,
    property_id: u64,
    total: Coin,
) -> StdResult<crate::msg::DistributionPreviewResponse> {
    let config = CONFIG.load(deps.storage)?;

    // Get all token holders and their share counts
    let mut recipients = get_token_holders_with_shares(deps, &config, property_id)?;

    // Calculate total shares
    let total_shares: u64 = recipients.iter().map(|r| r.share_count).sum();

    let mut filtered_recipients = 0u32;

    // Calculate payout amounts
    for recipient in &mut recipients {
        recipient.payout_amount = total.amount
            .multiply_ratio(recipient.share_count, total_shares);

        if recipient.payout_amount < config.min_payout_amount {
            filtered_recipients += 1;
        }
    }

    // Filter out recipients below minimum
    recipients.retain(|r| r.payout_amount >= config.min_payout_amount);

    Ok(crate::msg::DistributionPreviewResponse {
        property_id,
        total_amount: total,
        total_shares,
        recipients,
        filtered_recipients,
    })
}
