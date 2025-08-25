use cosmwasm_std::{Deps, Order, StdResult, Uint128};

use crate::execute::calculate_distribution_preview;
use crate::msg::{
    ConfigResponse, DistributionHistoryResponse, DistributionPreviewResponse,
    DistributionSnapshotResponse, TotalDistributedResponse,
};
use crate::state::{CONFIG, DISTRIBUTION_SNAPSHOTS, TOTAL_DISTRIBUTED};

/// Query contract configuration
pub fn config(deps: Deps) -> StdResult<ConfigResponse> {
    let config = CONFIG.load(deps.storage)?;
    Ok(ConfigResponse {
        hub_addr: config.hub_addr,
        cw721_addr: config.cw721_addr,
        splitter_addr: config.splitter_addr,
        min_payout_amount: config.min_payout_amount,
    })
}

/// Query distribution snapshot for a specific property
pub fn distribution_snapshot(
    deps: Deps,
    property_id: u64,
) -> StdResult<DistributionSnapshotResponse> {
    let snapshot = DISTRIBUTION_SNAPSHOTS.may_load(deps.storage, property_id)?;
    Ok(DistributionSnapshotResponse { snapshot })
}

/// Query distribution history with optional pagination
pub fn distribution_history(
    deps: Deps,
    property_id: Option<u64>,
    start_after: Option<u64>,
    limit: Option<u32>,
) -> StdResult<DistributionHistoryResponse> {
    let limit = limit.unwrap_or(10).min(100) as usize;

    let snapshots: Vec<_> = match property_id {
        Some(id) => {
            // Query specific property
            let snapshot = DISTRIBUTION_SNAPSHOTS.may_load(deps.storage, id)?;
            if let Some(snap) = snapshot {
                vec![(id, snap)]
            } else {
                vec![]
            }
        }
        None => {
            // Query all properties with pagination
            let start = start_after.map(|id| cosmwasm_std::Bound::exclusive(id));
            DISTRIBUTION_SNAPSHOTS
                .range(deps.storage, start, None, Order::Ascending)
                .take(limit)
                .collect::<StdResult<Vec<_>>>()?
        }
    };

    Ok(DistributionHistoryResponse { snapshots })
}

/// Query total distributed amount across all properties
pub fn total_distributed(deps: Deps) -> StdResult<TotalDistributedResponse> {
    let total = TOTAL_DISTRIBUTED.load(deps.storage)?;
    Ok(TotalDistributedResponse {
        total_distributed: total,
    })
}

/// Preview distribution amounts without executing
pub fn distribution_preview(
    deps: Deps,
    env: cosmwasm_std::Env,
    property_id: u64,
    total: cosmwasm_std::Coin,
) -> StdResult<DistributionPreviewResponse> {
    calculate_distribution_preview(deps, property_id, total)
}
