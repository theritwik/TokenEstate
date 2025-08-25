use cosmwasm_std::{
    Addr, Decimal, DepsMut, Env, MessageInfo, Response, Uint128, 
    BankMsg, Coin, coins, to_json_binary
};
use crate::error::{ContractError, ContractResult};
use crate::state::{
    PropertyInfo, PropertyStatus, TokenHolder, YieldDistribution, YieldType, Config,
    PROPERTY_INFO, CONFIG, TOKEN_HOLDERS, YIELD_DISTRIBUTIONS, PAUSED, DISTRIBUTION_COUNTER
};

/// Purchase tokens for the property
/// 
/// This function handles the core token purchase logic:
/// 1. Validates the purchase request
/// 2. Checks ownership limits and availability
/// 3. Processes payment and fees
/// 4. Updates token holder records
/// 5. Updates property state
pub fn purchase_tokens(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    token_count: Uint128,
    max_amount: Uint128,
) -> ContractResult<Response> {
    // Load current state
    let mut property_info = PROPERTY_INFO.load(deps.storage)?;
    let config = CONFIG.load(deps.storage)?;

    // Validate property is available for investment
    if !property_info.is_investable() {
        return Err(ContractError::PropertyNotAvailable {
            status: format!("{:?}", property_info.status),
        });
    }

    // Check token availability
    if token_count > property_info.available_tokens {
        return Err(ContractError::InsufficientTokens {
            requested: token_count.u128(),
            available: property_info.available_tokens.u128(),
        });
    }

    // Check minimum investment
    let purchase_amount = property_info.calculate_purchase_amount(token_count, config.platform_fee)?;
    if purchase_amount < config.min_investment {
        return Err(ContractError::BelowMinInvestment {
            amount: purchase_amount.u128(),
            min_amount: config.min_investment.u128(),
        });
    }

    // Check maximum purchase amount (slippage protection)
    if purchase_amount > max_amount {
        return Err(ContractError::ExceedsMaxAmount {
            amount: purchase_amount.u128(),
            max_amount: max_amount.u128(),
        });
    }

    // Check ownership limit
    let current_holder = TOKEN_HOLDERS.may_load(deps.storage, &info.sender)?;
    let current_tokens = current_holder.as_ref().map_or(Uint128::zero(), |h| h.token_count);
    let new_total_tokens = current_tokens + token_count;
    let new_ownership_percentage = property_info.ownership_percentage(new_total_tokens);
    
    if new_ownership_percentage > config.max_ownership_percentage {
        return Err(ContractError::ExceedsOwnershipLimit {
            resulting_percentage: (new_ownership_percentage * Decimal::from_ratio(100u128, 1u128)).to_string(),
            max_percentage: (config.max_ownership_percentage * Decimal::from_ratio(100u128, 1u128)).to_string(),
        });
    }

    // Verify payment
    let sent_amount = info.funds.iter()
        .find(|coin| coin.denom == "uusd") // Assuming USD stable coin
        .map(|coin| coin.amount)
        .unwrap_or_default();
    
    if sent_amount < purchase_amount {
        return Err(ContractError::operation_failed(
            format!("Insufficient payment. Required: {}, Sent: {}", purchase_amount, sent_amount)
        ));
    }

    // Update or create token holder record
    let updated_holder = match current_holder {
        Some(mut holder) => {
            holder.token_count += token_count;
            holder.invested_amount += purchase_amount;
            holder.last_acquired = env.block.time.seconds();
            holder
        }
        None => TokenHolder {
            holder: info.sender.clone(),
            token_count,
            invested_amount: purchase_amount,
            first_acquired: env.block.time.seconds(),
            last_acquired: env.block.time.seconds(),
            total_yield_received: Uint128::zero(),
        }
    };

    // Update property state
    property_info.available_tokens -= token_count;
    property_info.updated_at = env.block.time.seconds();
    
    // Check if property is now fully tokenized
    if property_info.available_tokens.is_zero() {
        property_info.status = PropertyStatus::FullyTokenized;
    }

    // Save updated state
    TOKEN_HOLDERS.save(deps.storage, &info.sender, &updated_holder)?;
    PROPERTY_INFO.save(deps.storage, &property_info)?;

    // Calculate fees
    let fee_amount = purchase_amount * config.platform_fee;
    let net_amount = purchase_amount - fee_amount;

    // Prepare response with fee transfer
    let mut response = Response::new()
        .add_attribute("method", "purchase_tokens")
        .add_attribute("buyer", info.sender.to_string())
        .add_attribute("tokens_purchased", token_count.to_string())
        .add_attribute("total_cost", purchase_amount.to_string())
        .add_attribute("platform_fee", fee_amount.to_string());

    // Transfer platform fee if applicable
    if !fee_amount.is_zero() {
        response = response.add_message(BankMsg::Send {
            to_address: config.fee_recipient.to_string(),
            amount: coins(fee_amount.u128(), "uusd"),
        });
    }

    Ok(response)
}

/// Transfer tokens between addresses
/// 
/// Enables secondary market trading of property tokens.
/// Updates both sender and recipient token holder records.
pub fn transfer_tokens(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    to: Addr,
    token_count: Uint128,
) -> ContractResult<Response> {
    // Prevent self-transfer
    if info.sender == to {
        return Err(ContractError::SelfTransfer);
    }

    // Load sender's holding
    let mut sender_holder = TOKEN_HOLDERS.load(deps.storage, &info.sender)
        .map_err(|_| ContractError::TokenHolderNotFound {
            holder: info.sender.to_string(),
        })?;

    // Check sufficient balance
    if sender_holder.token_count < token_count {
        return Err(ContractError::InsufficientBalance {
            requested: token_count.u128(),
            available: sender_holder.token_count.u128(),
        });
    }

    // Update sender's holding
    sender_holder.token_count -= token_count;
    let transfer_value = sender_holder.invested_amount * Decimal::from_ratio(token_count, sender_holder.token_count + token_count);
    sender_holder.invested_amount -= transfer_value;

    // Load or create recipient's holding
    let mut recipient_holder = TOKEN_HOLDERS.may_load(deps.storage, &to)?
        .unwrap_or_else(|| TokenHolder {
            holder: to.clone(),
            token_count: Uint128::zero(),
            invested_amount: Uint128::zero(),
            first_acquired: env.block.time.seconds(),
            last_acquired: env.block.time.seconds(),
            total_yield_received: Uint128::zero(),
        });

    // Update recipient's holding
    recipient_holder.token_count += token_count;
    recipient_holder.invested_amount += transfer_value;
    recipient_holder.last_acquired = env.block.time.seconds();

    // Save updated holdings
    if sender_holder.token_count.is_zero() {
        TOKEN_HOLDERS.remove(deps.storage, &info.sender);
    } else {
        TOKEN_HOLDERS.save(deps.storage, &info.sender, &sender_holder)?;
    }
    TOKEN_HOLDERS.save(deps.storage, &to, &recipient_holder)?;

    Ok(Response::new()
        .add_attribute("method", "transfer_tokens")
        .add_attribute("from", info.sender.to_string())
        .add_attribute("to", to.to_string())
        .add_attribute("tokens_transferred", token_count.to_string())
        .add_attribute("transfer_value", transfer_value.to_string()))
}

/// Distribute yield to all token holders
/// 
/// Only callable by property manager. Distributes rental income
/// proportionally to all current token holders.
pub fn distribute_yield(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    total_amount: Uint128,
    period: String,
    yield_type: YieldType,
    notes: Option<String>,
) -> ContractResult<Response> {
    // Load property and config
    let property_info = PROPERTY_INFO.load(deps.storage)?;
    let config = CONFIG.load(deps.storage)?;

    // Verify caller is property manager
    if info.sender != property_info.manager {
        return Err(ContractError::unauthorized(
            "distribute yield",
            "property manager"
        ));
    }

    // Validate amount
    if total_amount.is_zero() {
        return Err(ContractError::InvalidYieldAmount {
            amount: total_amount.u128(),
        });
    }

    // Generate unique distribution ID
    let distribution_counter = DISTRIBUTION_COUNTER.may_load(deps.storage)?.unwrap_or(0);
    let distribution_id = format!("{}-{}", property_info.property_id, distribution_counter + 1);
    DISTRIBUTION_COUNTER.save(deps.storage, &(distribution_counter + 1))?;

    // Calculate amount per token
    let tokens_in_circulation = property_info.total_tokens - property_info.available_tokens;
    if tokens_in_circulation.is_zero() {
        return Err(ContractError::NoTokenHolders);
    }

    let amount_per_token = Decimal::from_ratio(total_amount, tokens_in_circulation);

    // Create distribution record
    let distribution = YieldDistribution {
        distribution_id: distribution_id.clone(),
        property_id: property_info.property_id.clone(),
        total_amount,
        amount_per_token,
        period,
        yield_type,
        distributed_at: env.block.time.seconds(),
        notes,
    };

    // Store distribution record
    YIELD_DISTRIBUTIONS.save(deps.storage, &distribution_id, &distribution)?;

    // Update all token holders with their yield
    let holders: Vec<_> = TOKEN_HOLDERS.range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .collect::<Result<Vec<_>, _>>()?;

    let mut total_distributed = Uint128::zero();
    let mut bank_messages = Vec::new();

    for (addr, mut holder) in holders {
        let holder_yield = amount_per_token * holder.token_count;
        holder.total_yield_received += holder_yield;
        total_distributed += holder_yield;

        // Save updated holder
        TOKEN_HOLDERS.save(deps.storage, &addr, &holder)?;

        // Add bank message for yield payment
        if !holder_yield.is_zero() {
            bank_messages.push(BankMsg::Send {
                to_address: addr.to_string(),
                amount: coins(holder_yield.u128(), "uusd"),
            });
        }
    }

    let mut response = Response::new()
        .add_attribute("method", "distribute_yield")
        .add_attribute("distribution_id", distribution_id)
        .add_attribute("total_amount", total_amount.to_string())
        .add_attribute("amount_per_token", amount_per_token.to_string())
        .add_attribute("holders_count", holders.len().to_string())
        .add_attribute("period", distribution.period);

    // Add bank messages for yield distribution
    for msg in bank_messages {
        response = response.add_message(msg);
    }

    Ok(response)
}

/// Update property information
/// 
/// Allows property manager to update certain property details.
/// Some fields like property_id and total_tokens cannot be changed.
pub fn update_property(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    name: Option<String>,
    expected_yield: Option<Decimal>,
    status: Option<PropertyStatus>,
    metadata_uri: Option<String>,
) -> ContractResult<Response> {
    let mut property_info = PROPERTY_INFO.load(deps.storage)?;

    // Verify caller is property manager
    if info.sender != property_info.manager {
        return Err(ContractError::unauthorized(
            "update property",
            "property manager"
        ));
    }

    let mut updated_fields = Vec::new();

    // Update fields if provided
    if let Some(new_name) = name {
        if !new_name.is_empty() {
            property_info.name = new_name;
            updated_fields.push("name");
        }
    }

    if let Some(new_yield) = expected_yield {
        if new_yield <= Decimal::one() {
            property_info.expected_yield = new_yield;
            updated_fields.push("expected_yield");
        } else {
            return Err(ContractError::InvalidYieldPercentage);
        }
    }

    if let Some(new_status) = status {
        property_info.status = new_status;
        updated_fields.push("status");
    }

    if let Some(new_uri) = metadata_uri {
        property_info.metadata_uri = Some(new_uri);
        updated_fields.push("metadata_uri");
    }

    // Update timestamp
    property_info.updated_at = env.block.time.seconds();

    // Save updated property
    PROPERTY_INFO.save(deps.storage, &property_info)?;

    Ok(Response::new()
        .add_attribute("method", "update_property")
        .add_attribute("property_id", property_info.property_id)
        .add_attribute("updated_fields", updated_fields.join(",")))
}

/// Update contract configuration
/// 
/// Only callable by admin. Allows updating platform parameters.
pub fn update_config(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    admin: Option<Addr>,
    min_investment: Option<Uint128>,
    max_ownership_percentage: Option<Decimal>,
    platform_fee: Option<Decimal>,
    registration_open: Option<bool>,
    fee_recipient: Option<Addr>,
) -> ContractResult<Response> {
    let mut config = CONFIG.load(deps.storage)?;

    // Verify caller is admin
    if info.sender != config.admin {
        return Err(ContractError::unauthorized(
            "update config",
            "admin"
        ));
    }

    let mut updated_fields = Vec::new();

    // Update fields if provided
    if let Some(new_admin) = admin {
        config.admin = new_admin;
        updated_fields.push("admin");
    }

    if let Some(new_min) = min_investment {
        if !new_min.is_zero() {
            config.min_investment = new_min;
            updated_fields.push("min_investment");
        }
    }

    if let Some(new_max) = max_ownership_percentage {
        if new_max <= Decimal::percent(50) {
            config.max_ownership_percentage = new_max;
            updated_fields.push("max_ownership_percentage");
        } else {
            return Err(ContractError::invalid_config(
                "Maximum ownership percentage cannot exceed 50%".to_string()
            ));
        }
    }

    if let Some(new_fee) = platform_fee {
        if new_fee <= Decimal::percent(10) {
            config.platform_fee = new_fee;
            updated_fields.push("platform_fee");
        } else {
            return Err(ContractError::invalid_config(
                "Platform fee cannot exceed 10%".to_string()
            ));
        }
    }

    if let Some(new_registration) = registration_open {
        config.registration_open = new_registration;
        updated_fields.push("registration_open");
    }

    if let Some(new_recipient) = fee_recipient {
        config.fee_recipient = new_recipient;
        updated_fields.push("fee_recipient");
    }

    // Save updated config
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("method", "update_config")
        .add_attribute("updated_fields", updated_fields.join(",")))
}

/// Pause contract operations
/// 
/// Emergency function to halt all operations except unpause.
pub fn pause_contract(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
) -> ContractResult<Response> {
    let config = CONFIG.load(deps.storage)?;

    // Verify caller is admin
    if info.sender != config.admin {
        return Err(ContractError::unauthorized(
            "pause contract",
            "admin"
        ));
    }

    PAUSED.save(deps.storage, &true)?;

    Ok(Response::new()
        .add_attribute("method", "pause_contract")
        .add_attribute("paused", "true"))
}

/// Unpause contract operations
/// 
/// Resume normal operations after addressing any issues.
pub fn unpause_contract(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
) -> ContractResult<Response> {
    let config = CONFIG.load(deps.storage)?;

    // Verify caller is admin
    if info.sender != config.admin {
        return Err(ContractError::unauthorized(
            "unpause contract",
            "admin"
        ));
    }

    PAUSED.save(deps.storage, &false)?;

    Ok(Response::new()
        .add_attribute("method", "unpause_contract")
        .add_attribute("paused", "false"))
}
