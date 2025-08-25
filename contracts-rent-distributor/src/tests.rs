use cosmwasm_std::testing::{mock_dependencies, mock_env, mock_info};
use cosmwasm_std::{
    coins, from_json, Addr, Coin, CosmosMsg, Decimal, DepsMut, MessageInfo, Response, StdError,
    Uint128, Uint64, BankMsg, to_json_binary,
};

use crate::contract::{execute, instantiate, query};
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg};
use crate::state::{Config, Distribution, TokenHolder};

// Test constants
const ADMIN: &str = "andr1admin";
const PROPERTY_MANAGER: &str = "andr1manager";
const HUB_CONTRACT: &str = "andr1hub";
const TOKEN_HOLDER_1: &str = "andr1holder1";
const TOKEN_HOLDER_2: &str = "andr1holder2";
const TOKEN_HOLDER_3: &str = "andr1holder3";

// Helper function to create default instantiate message
fn default_instantiate_msg() -> InstantiateMsg {
    InstantiateMsg {
        admin: Some(Addr::unchecked(ADMIN)),
        hub_contract: Addr::unchecked(HUB_CONTRACT),
        property_id: "property_1".to_string(),
        total_shares: 1000,
    }
}

// Helper function to setup instantiated contract
fn setup_contract(deps: DepsMut) -> Result<Response, StdError> {
    let msg = default_instantiate_msg();
    let info = mock_info(ADMIN, &[]);
    instantiate(deps, mock_env(), info, msg)
}

// Helper function to setup token holders
fn setup_token_holders(deps: DepsMut) {
    // Add token holders with different share amounts
    let holders = vec![
        (TOKEN_HOLDER_1, 400), // 40%
        (TOKEN_HOLDER_2, 300), // 30%
        (TOKEN_HOLDER_3, 200), // 20%
        // Remaining 100 shares (10%) not distributed yet
    ];

    for (holder, shares) in holders {
        let msg = ExecuteMsg::UpdateTokenHolder {
            holder: Addr::unchecked(holder),
            shares: shares,
        };
        let info = mock_info(HUB_CONTRACT, &[]);
        execute(deps, mock_env(), info, msg).unwrap();
    }
}

#[cfg(test)]
mod distributor_tests {
    use super::*;

    #[test]
    fn test_instantiate_success() {
        let mut deps = mock_dependencies();
        let res = setup_contract(deps.as_mut()).unwrap();
        
        assert_eq!(res.messages.len(), 0);
        assert_eq!(res.attributes.len(), 3);
        
        // Verify config is stored correctly
        let config: Config = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Config {}).unwrap()
        ).unwrap();
        
        assert_eq!(config.admin, Addr::unchecked(ADMIN));
        assert_eq!(config.hub_contract, Addr::unchecked(HUB_CONTRACT));
        assert_eq!(config.property_id, "property_1");
        assert_eq!(config.total_shares, 1000);
    }

    #[test]
    fn test_distribute_funds_success() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();
        setup_token_holders(deps.as_mut());

        // Distribute 1000 ANDR
        let distribution_amount = coins(1_000_000_000, "uandr"); // 1000 ANDR
        let msg = ExecuteMsg::DistributeFunds {
            distribution_type: "rental".to_string(),
        };
        
        let info = mock_info(HUB_CONTRACT, &distribution_amount);
        let res = execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // Should have 3 bank send messages for the 3 token holders
        assert_eq!(res.messages.len(), 3);

        // Verify distribution amounts (proportional to shares)
        let expected_distributions = vec![
            (TOKEN_HOLDER_1, 400_000_000), // 40% of 1000 ANDR = 400 ANDR
            (TOKEN_HOLDER_2, 300_000_000), // 30% of 1000 ANDR = 300 ANDR
            (TOKEN_HOLDER_3, 200_000_000), // 20% of 1000 ANDR = 200 ANDR
        ];

        for (i, (expected_addr, expected_amount)) in expected_distributions.iter().enumerate() {
            if let CosmosMsg::Bank(BankMsg::Send { to_address, amount }) = &res.messages[i].msg {
                assert_eq!(to_address, expected_addr);
                assert_eq!(amount[0].amount.u128(), *expected_amount);
            } else {
                panic!("Expected BankMsg::Send");
            }
        }

        // Verify distribution is recorded
        let distributions: Vec<Distribution> = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Distributions {
                start_after: None,
                limit: None,
            }).unwrap()
        ).unwrap();

        assert_eq!(distributions.len(), 1);
        assert_eq!(distributions[0].total_amount.u128(), 1_000_000_000);
        assert_eq!(distributions[0].distribution_type, "rental");
        assert_eq!(distributions[0].recipients.len(), 3);
    }

    #[test]
    fn test_distribute_with_dust() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();
        setup_token_holders(deps.as_mut());

        // Distribute amount that doesn't divide evenly
        let distribution_amount = coins(1_000_001, "uandr"); // 1.000001 ANDR (1 micro ANDR dust)
        let msg = ExecuteMsg::DistributeFunds {
            distribution_type: "rental".to_string(),
        };
        
        let info = mock_info(HUB_CONTRACT, &distribution_amount);
        let res = execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // Calculate expected distributions with truncation
        let total_distributed_shares = 400 + 300 + 200; // 900 shares distributed
        let amount_per_share = 1_000_001 / total_distributed_shares; // 1111 (truncated)
        
        let expected_distributions = vec![
            (TOKEN_HOLDER_1, 400 * amount_per_share), // 444400
            (TOKEN_HOLDER_2, 300 * amount_per_share), // 333300
            (TOKEN_HOLDER_3, 200 * amount_per_share), // 222200
        ];

        let total_sent: u128 = expected_distributions.iter().map(|(_, amount)| *amount).sum();
        let dust = 1_000_001 - total_sent;

        assert!(dust > 0, "There should be dust remaining");

        // Verify the dust stays in the contract (sum of payouts ≤ total)
        for (i, (expected_addr, expected_amount)) in expected_distributions.iter().enumerate() {
            if let CosmosMsg::Bank(BankMsg::Send { to_address, amount }) = &res.messages[i].msg {
                assert_eq!(to_address, expected_addr);
                assert_eq!(amount[0].amount.u128(), *expected_amount);
            }
        }

        // Verify total distributed amount is less than or equal to total
        let distribution: Distribution = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Distribution {
                distribution_id: "1".to_string(),
            }).unwrap()
        ).unwrap();

        let total_sent_recorded: u128 = distribution.recipients.iter()
            .map(|r| r.amount.u128())
            .sum();
        
        assert!(total_sent_recorded <= 1_000_001, "Total sent should not exceed total amount");
    }

    #[test]
    fn test_deterministic_owners_order() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Add token holders in different orders across multiple calls
        let holders_batch_1 = vec![
            (TOKEN_HOLDER_3, 100),
            (TOKEN_HOLDER_1, 200),
        ];

        let holders_batch_2 = vec![
            (TOKEN_HOLDER_2, 150),
            ("andr1holder4", 50),
        ];

        // Add first batch
        for (holder, shares) in holders_batch_1 {
            let msg = ExecuteMsg::UpdateTokenHolder {
                holder: Addr::unchecked(holder),
                shares: shares,
            };
            let info = mock_info(HUB_CONTRACT, &[]);
            execute(deps.as_mut(), mock_env(), info, msg).unwrap();
        }

        // Add second batch
        for (holder, shares) in holders_batch_2 {
            let msg = ExecuteMsg::UpdateTokenHolder {
                holder: Addr::unchecked(holder),
                shares: shares,
            };
            let info = mock_info(HUB_CONTRACT, &[]);
            execute(deps.as_mut(), mock_env(), info, msg).unwrap();
        }

        // Distribute funds
        let distribution_amount = coins(1_000_000, "uandr");
        let msg = ExecuteMsg::DistributeFunds {
            distribution_type: "rental".to_string(),
        };
        
        let info = mock_info(HUB_CONTRACT, &distribution_amount);
        let res = execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // Get the distribution to check order
        let distribution: Distribution = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Distribution {
                distribution_id: "1".to_string(),
            }).unwrap()
        ).unwrap();

        // Verify recipients are in deterministic order (alphabetical by address)
        let mut prev_addr = "".to_string();
        for recipient in &distribution.recipients {
            assert!(recipient.recipient.as_str() > prev_addr.as_str(), 
                "Recipients should be in deterministic order");
            prev_addr = recipient.recipient.to_string();
        }

        // Perform the same distribution again and verify order consistency
        let msg2 = ExecuteMsg::DistributeFunds {
            distribution_type: "bonus".to_string(),
        };
        let info2 = mock_info(HUB_CONTRACT, &distribution_amount);
        execute(deps.as_mut(), mock_env(), info2, msg2).unwrap();

        let distribution2: Distribution = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Distribution {
                distribution_id: "2".to_string(),
            }).unwrap()
        ).unwrap();

        // Verify same order in second distribution
        assert_eq!(distribution.recipients.len(), distribution2.recipients.len());
        for (i, recipient) in distribution.recipients.iter().enumerate() {
            assert_eq!(recipient.recipient, distribution2.recipients[i].recipient);
        }
    }

    #[test]
    fn test_pagination_with_1k_tokens() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Create 1000 token holders with 1 share each
        for i in 1..=1000 {
            let holder_addr = format!("andr1holder{:04}", i); // andr1holder0001, etc.
            let msg = ExecuteMsg::UpdateTokenHolder {
                holder: Addr::unchecked(&holder_addr),
                shares: 1,
            };
            let info = mock_info(HUB_CONTRACT, &[]);
            execute(deps.as_mut(), mock_env(), info, msg).unwrap();
        }

        // Test pagination with different limits
        let page_sizes = vec![10, 50, 100, 250];

        for page_size in page_sizes {
            let mut all_holders = Vec::new();
            let mut start_after = None;

            loop {
                let holders: Vec<TokenHolder> = from_json(
                    &query(deps.as_ref(), mock_env(), QueryMsg::TokenHolders {
                        start_after: start_after.clone(),
                        limit: Some(page_size),
                    }).unwrap()
                ).unwrap();

                if holders.is_empty() {
                    break;
                }

                let batch_size = holders.len();
                all_holders.extend(holders.clone());

                if batch_size < page_size {
                    break; // Last page
                }

                // Set start_after for next page
                start_after = Some(holders.last().unwrap().holder.to_string());
            }

            // Verify we got all 1000 holders
            assert_eq!(all_holders.len(), 1000, "Should retrieve all 1000 holders with page size {}", page_size);

            // Verify deterministic order
            for i in 1..all_holders.len() {
                assert!(all_holders[i-1].holder < all_holders[i].holder, 
                    "Holders should be in deterministic order");
            }
        }
    }

    #[test]
    fn test_unauthorized_distribution() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();
        setup_token_holders(deps.as_mut());

        let distribution_amount = coins(1_000_000, "uandr");
        let msg = ExecuteMsg::DistributeFunds {
            distribution_type: "rental".to_string(),
        };
        
        // Try to distribute from unauthorized address
        let info = mock_info("andr1unauthorized", &distribution_amount);
        let err = execute(deps.as_mut(), mock_env(), info, msg).unwrap_err();

        assert!(err.to_string().contains("Unauthorized"));
    }

    #[test]
    fn test_empty_distribution() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();
        // Note: No token holders setup

        let distribution_amount = coins(1_000_000, "uandr");
        let msg = ExecuteMsg::DistributeFunds {
            distribution_type: "rental".to_string(),
        };
        
        let info = mock_info(HUB_CONTRACT, &distribution_amount);
        let res = execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // Should have no bank messages (no token holders)
        assert_eq!(res.messages.len(), 0);

        // But distribution should still be recorded
        let distributions: Vec<Distribution> = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Distributions {
                start_after: None,
                limit: None,
            }).unwrap()
        ).unwrap();

        assert_eq!(distributions.len(), 1);
        assert_eq!(distributions[0].recipients.len(), 0);
    }

    #[test]
    fn test_update_token_holder_unauthorized() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        let msg = ExecuteMsg::UpdateTokenHolder {
            holder: Addr::unchecked(TOKEN_HOLDER_1),
            shares: 100,
        };
        
        // Try to update from unauthorized address (not hub contract)
        let info = mock_info("andr1unauthorized", &[]);
        let err = execute(deps.as_mut(), mock_env(), info, msg).unwrap_err();

        assert!(err.to_string().contains("Only hub contract can update token holders"));
    }

    #[test]
    fn test_distribution_math_precision() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Setup holders with specific shares for testing precision
        let holders = vec![
            ("andr1holder1", 333), // 33.3%
            ("andr1holder2", 333), // 33.3%
            ("andr1holder3", 334), // 33.4%
        ];

        for (holder, shares) in holders {
            let msg = ExecuteMsg::UpdateTokenHolder {
                holder: Addr::unchecked(holder),
                shares: shares,
            };
            let info = mock_info(HUB_CONTRACT, &[]);
            execute(deps.as_mut(), mock_env(), info, msg).unwrap();
        }

        // Distribute 1000000 microANDR (should test precision)
        let distribution_amount = coins(1_000_000, "uandr");
        let msg = ExecuteMsg::DistributeFunds {
            distribution_type: "rental".to_string(),
        };
        
        let info = mock_info(HUB_CONTRACT, &distribution_amount);
        let res = execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // Calculate total sent
        let mut total_sent = 0u128;
        for message in &res.messages {
            if let CosmosMsg::Bank(BankMsg::Send { amount, .. }) = &message.msg {
                total_sent += amount[0].amount.u128();
            }
        }

        // Verify total sent is <= total distributed (dust stays in contract)
        assert!(total_sent <= 1_000_000, "Total sent should not exceed total distributed");

        // Verify each recipient gets proportional amount (with truncation)
        let distribution: Distribution = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Distribution {
                distribution_id: "1".to_string(),
            }).unwrap()
        ).unwrap();

        // Check that amounts are proportional to shares
        for recipient in &distribution.recipients {
            let expected_min = (1_000_000 * recipient.shares as u128) / 1000 - 1; // Allow for rounding
            let expected_max = (1_000_000 * recipient.shares as u128) / 1000 + 1;
            
            assert!(recipient.amount.u128() >= expected_min && 
                   recipient.amount.u128() <= expected_max,
                   "Amount {} should be proportional to shares {}", 
                   recipient.amount.u128(), recipient.shares);
        }
    }

    #[test]
    fn test_query_distribution_by_id() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();
        setup_token_holders(deps.as_mut());

        // Create multiple distributions
        for i in 1..=3 {
            let distribution_amount = coins(i * 1_000_000, "uandr");
            let msg = ExecuteMsg::DistributeFunds {
                distribution_type: format!("type_{}", i),
            };
            
            let info = mock_info(HUB_CONTRACT, &distribution_amount);
            execute(deps.as_mut(), mock_env(), info, msg).unwrap();
        }

        // Query specific distribution
        let distribution: Distribution = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Distribution {
                distribution_id: "2".to_string(),
            }).unwrap()
        ).unwrap();

        assert_eq!(distribution.distribution_id, "2");
        assert_eq!(distribution.distribution_type, "type_2");
        assert_eq!(distribution.total_amount.u128(), 2_000_000);
    }

    #[test]
    fn test_zero_shares_holder() {
        let mut deps = mock_dependencies();
        setup_contract(deps.as_mut()).unwrap();

        // Add holder with zero shares
        let msg = ExecuteMsg::UpdateTokenHolder {
            holder: Addr::unchecked(TOKEN_HOLDER_1),
            shares: 0,
        };
        let info = mock_info(HUB_CONTRACT, &[]);
        execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // Add holder with non-zero shares
        let msg = ExecuteMsg::UpdateTokenHolder {
            holder: Addr::unchecked(TOKEN_HOLDER_2),
            shares: 100,
        };
        let info = mock_info(HUB_CONTRACT, &[]);
        execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // Distribute funds
        let distribution_amount = coins(1_000_000, "uandr");
        let msg = ExecuteMsg::DistributeFunds {
            distribution_type: "rental".to_string(),
        };
        
        let info = mock_info(HUB_CONTRACT, &distribution_amount);
        let res = execute(deps.as_mut(), mock_env(), info, msg).unwrap();

        // Should only send to holder with non-zero shares
        assert_eq!(res.messages.len(), 1);

        // Verify zero-shares holder is not in distribution
        let distribution: Distribution = from_json(
            &query(deps.as_ref(), mock_env(), QueryMsg::Distribution {
                distribution_id: "1".to_string(),
            }).unwrap()
        ).unwrap();

        assert_eq!(distribution.recipients.len(), 1);
        assert_eq!(distribution.recipients[0].recipient, Addr::unchecked(TOKEN_HOLDER_2));
    }
}
