use cosmwasm_std::{Addr, CosmosMsg, WasmMsg, to_json_binary, StdResult};
use cw721::{Cw721ExecuteMsg, Cw721QueryMsg};
use cw721_base::msg::InstantiateMsg as Cw721InstantiateMsg;
use serde::{Deserialize, Serialize};

/// ADO CW721 wrapper module for TokenEstate platform
/// 
/// This module provides clean helpers for CW721 operations that can be easily
/// swapped between standard CW721 and Andromeda ADO implementations.
/// 
/// For ADO integration, replace the message types and endpoints as needed:
/// - Standard: cw721_base::msg::InstantiateMsg
/// - ADO: andromeda_non_fungible_tokens::InstantiateMsg
/// 
/// Current implementation uses standard CW721 for maximum compatibility.

/// Token ID type for better type safety
pub type TokenId = String;

/// Extension type for NFT metadata (Empty for now, can be customized)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct NftExtension {
    pub property_id: u64,
    pub share_number: u64,
    pub metadata_cid: Option<String>,
}

impl Default for NftExtension {
    fn default() -> Self {
        Self {
            property_id: 0,
            share_number: 0,
            metadata_cid: None,
        }
    }
}

/// Helper to instantiate a CW721 contract
/// 
/// # Arguments
/// * `code_id` - Code ID of the CW721 contract to instantiate
/// * `collection_name` - Human-readable name for the NFT collection
/// * `symbol` - Short symbol for the collection (e.g., "PROP")
/// * `admin` - Address that will have admin privileges on the contract
/// * `minter` - Address that can mint new tokens (usually the hub contract)
/// 
/// # Returns
/// * `CosmosMsg` - Ready to dispatch instantiate message
/// 
/// # ADO Integration Notes
/// For Andromeda ADO integration, replace with:
/// ```rust
/// use andromeda_non_fungible_tokens::InstantiateMsg as AdoInstantiateMsg;
/// 
/// WasmMsg::Instantiate {
///     code_id,
///     msg: to_json_binary(&AdoInstantiateMsg {
///         name: collection_name,
///         symbol,
///         minter: Some(minter.to_string()),
///         // ADO-specific fields
///         kernel_address: kernel_addr.to_string(),
///         owner: Some(admin.to_string()),
///     })?,
///     funds: vec![],
///     admin: Some(admin.to_string()),
///     label: format!("TokenEstate Property Shares: {}", collection_name),
/// }
/// ```
pub fn instantiate_cw721(
    code_id: u64,
    collection_name: String,
    symbol: String,
    admin: Addr,
    minter: Addr,
) -> StdResult<CosmosMsg> {
    let msg = Cw721InstantiateMsg {
        name: collection_name.clone(),
        symbol,
        minter: minter.to_string(),
    };

    Ok(CosmosMsg::Wasm(WasmMsg::Instantiate {
        code_id,
        msg: to_json_binary(&msg)?,
        funds: vec![],
        admin: Some(admin.to_string()),
        label: format!("TokenEstate Property Shares: {}", collection_name),
    }))
}

/// Helper to mint an NFT to a recipient
/// 
/// # Arguments
/// * `cw721_addr` - Address of the CW721 contract
/// * `recipient` - Address to receive the newly minted NFT
/// * `token_id` - Unique identifier for the token
/// * `token_uri` - Optional URI pointing to token metadata
/// * `extension` - Optional custom extension data
/// 
/// # Returns
/// * `CosmosMsg` - Ready to dispatch mint message
/// 
/// # Token ID Format
/// For TokenEstate, we use the format: `property_{property_id}_{share_number}`
/// Example: `property_1_001`, `property_1_002`
/// 
/// # ADO Integration Notes
/// For Andromeda ADO, the message structure remains the same but may include
/// additional ADO-specific fields in the extension.
pub fn mint_to(
    cw721_addr: Addr,
    recipient: Addr,
    token_id: TokenId,
    token_uri: Option<String>,
    extension: Option<NftExtension>,
) -> StdResult<CosmosMsg> {
    let msg = Cw721ExecuteMsg::Mint {
        token_id,
        owner: recipient.to_string(),
        token_uri,
        extension: extension.unwrap_or_default(),
    };

    Ok(CosmosMsg::Wasm(WasmMsg::Execute {
        contract_addr: cw721_addr.to_string(),
        msg: to_json_binary(&msg)?,
        funds: vec![],
    }))
}

/// Helper to create a batch mint message for multiple tokens
/// 
/// This is more gas-efficient when minting multiple tokens to the same recipient.
pub fn batch_mint_to(
    cw721_addr: Addr,
    recipient: Addr,
    tokens: Vec<(TokenId, Option<String>, Option<NftExtension>)>,
) -> StdResult<Vec<CosmosMsg>> {
    tokens
        .into_iter()
        .map(|(token_id, token_uri, extension)| {
            mint_to(
                cw721_addr.clone(),
                recipient.clone(),
                token_id,
                token_uri,
                extension,
            )
        })
        .collect()
}

/// Helper to transfer an NFT between addresses
/// 
/// # Arguments
/// * `cw721_addr` - Address of the CW721 contract
/// * `from` - Current owner of the token
/// * `to` - Address to receive the token
/// * `token_id` - Token to transfer
/// 
/// # Returns
/// * `CosmosMsg` - Ready to dispatch transfer message
pub fn transfer_nft(
    cw721_addr: Addr,
    to: Addr,
    token_id: TokenId,
) -> StdResult<CosmosMsg> {
    let msg = Cw721ExecuteMsg::TransferNft {
        recipient: to.to_string(),
        token_id,
    };

    Ok(CosmosMsg::Wasm(WasmMsg::Execute {
        contract_addr: cw721_addr.to_string(),
        msg: to_json_binary(&msg)?,
        funds: vec![],
    }))
}

/// Helper to approve another address to transfer a specific token
/// 
/// # Arguments
/// * `cw721_addr` - Address of the CW721 contract
/// * `spender` - Address to approve for transfers
/// * `token_id` - Token to approve
/// * `expires` - Optional expiration for the approval
/// 
/// # Returns
/// * `CosmosMsg` - Ready to dispatch approve message
pub fn approve_nft(
    cw721_addr: Addr,
    spender: Addr,
    token_id: TokenId,
    expires: Option<cw721::Expiration>,
) -> StdResult<CosmosMsg> {
    let msg = Cw721ExecuteMsg::Approve {
        spender: spender.to_string(),
        token_id,
        expires,
    };

    Ok(CosmosMsg::Wasm(WasmMsg::Execute {
        contract_addr: cw721_addr.to_string(),
        msg: to_json_binary(&msg)?,
        funds: vec![],
    }))
}

/// Helper to burn/destroy an NFT
/// 
/// # Arguments
/// * `cw721_addr` - Address of the CW721 contract
/// * `token_id` - Token to burn
/// 
/// # Returns
/// * `CosmosMsg` - Ready to dispatch burn message
pub fn burn_nft(
    cw721_addr: Addr,
    token_id: TokenId,
) -> StdResult<CosmosMsg> {
    let msg = Cw721ExecuteMsg::Burn { token_id };

    Ok(CosmosMsg::Wasm(WasmMsg::Execute {
        contract_addr: cw721_addr.to_string(),
        msg: to_json_binary(&msg)?,
        funds: vec![],
    }))
}

/// Query message builders for CW721 operations
/// These return the query messages that can be used with QueryRequest::Wasm
pub mod queries {
    use super::*;
    use cosmwasm_std::QueryRequest;

    /// Query all tokens owned by a specific address
    /// 
    /// # Arguments
    /// * `cw721_addr` - Address of the CW721 contract
    /// * `owner` - Address to query tokens for
    /// * `start_after` - Optional token ID to start pagination after
    /// * `limit` - Optional limit for number of tokens to return
    /// 
    /// # Returns
    /// * `QueryRequest` - Ready to dispatch query
    /// 
    /// # Response Type
    /// Returns `cw721::TokensResponse { tokens: Vec<String> }`
    /// 
    /// # ADO Integration Notes
    /// For Andromeda ADO, the query structure remains the same.
    pub fn tokens_of(
        cw721_addr: Addr,
        owner: Addr,
        start_after: Option<TokenId>,
        limit: Option<u32>,
    ) -> StdResult<QueryRequest<cosmwasm_std::Empty>> {
        let msg = Cw721QueryMsg::Tokens {
            owner: Some(owner.to_string()),
            start_after,
            limit,
        };

        Ok(QueryRequest::Wasm(cosmwasm_std::WasmQuery::Smart {
            contract_addr: cw721_addr.to_string(),
            msg: to_json_binary(&msg)?,
        }))
    }

    /// Query owner of a specific token
    /// 
    /// # Returns
    /// * `QueryRequest` - Ready to dispatch query
    /// 
    /// # Response Type
    /// Returns `cw721::OwnerOfResponse { owner: String, approvals: Vec<...> }`
    pub fn owner_of(
        cw721_addr: Addr,
        token_id: TokenId,
        include_expired: Option<bool>,
    ) -> StdResult<QueryRequest<cosmwasm_std::Empty>> {
        let msg = Cw721QueryMsg::OwnerOf {
            token_id,
            include_expired,
        };

        Ok(QueryRequest::Wasm(cosmwasm_std::WasmQuery::Smart {
            contract_addr: cw721_addr.to_string(),
            msg: to_json_binary(&msg)?,
        }))
    }

    /// Query contract information
    /// 
    /// # Returns
    /// * `QueryRequest` - Ready to dispatch query
    /// 
    /// # Response Type
    /// Returns `cw721::ContractInfoResponse { name: String, symbol: String }`
    pub fn contract_info(
        cw721_addr: Addr,
    ) -> StdResult<QueryRequest<cosmwasm_std::Empty>> {
        let msg = Cw721QueryMsg::ContractInfo {};

        Ok(QueryRequest::Wasm(cosmwasm_std::WasmQuery::Smart {
            contract_addr: cw721_addr.to_string(),
            msg: to_json_binary(&msg)?,
        }))
    }

    /// Query NFT information including metadata
    /// 
    /// # Returns
    /// * `QueryRequest` - Ready to dispatch query
    /// 
    /// # Response Type
    /// Returns `cw721::NftInfoResponse<Extension> { token_uri: Option<String>, extension: Extension }`
    pub fn nft_info(
        cw721_addr: Addr,
        token_id: TokenId,
    ) -> StdResult<QueryRequest<cosmwasm_std::Empty>> {
        let msg = Cw721QueryMsg::NftInfo { token_id };

        Ok(QueryRequest::Wasm(cosmwasm_std::WasmQuery::Smart {
            contract_addr: cw721_addr.to_string(),
            msg: to_json_binary(&msg)?,
        }))
    }

    /// Query all tokens in the contract (paginated)
    /// 
    /// # Arguments
    /// * `cw721_addr` - Address of the CW721 contract
    /// * `start_after` - Optional token ID to start pagination after
    /// * `limit` - Optional limit for number of tokens to return
    /// 
    /// # Returns
    /// * `QueryRequest` - Ready to dispatch query
    /// 
    /// # Response Type
    /// Returns `cw721::TokensResponse { tokens: Vec<String> }`
    pub fn all_tokens(
        cw721_addr: Addr,
        start_after: Option<TokenId>,
        limit: Option<u32>,
    ) -> StdResult<QueryRequest<cosmwasm_std::Empty>> {
        let msg = Cw721QueryMsg::AllTokens {
            start_after,
            limit,
        };

        Ok(QueryRequest::Wasm(cosmwasm_std::WasmQuery::Smart {
            contract_addr: cw721_addr.to_string(),
            msg: to_json_binary(&msg)?,
        }))
    }
}

/// Utility functions for TokenEstate-specific operations
pub mod tokenestate {
    use super::*;

    /// Generate a token ID for a property share
    /// 
    /// Format: `property_{property_id}_{share_number:06}`
    /// Example: `property_1_000001`, `property_42_000100`
    pub fn generate_token_id(property_id: u64, share_number: u64) -> TokenId {
        format!("property_{}_{:06}", property_id, share_number)
    }

    /// Parse a token ID to extract property ID and share number
    /// 
    /// Returns None if the token ID doesn't match the expected format
    pub fn parse_token_id(token_id: &str) -> Option<(u64, u64)> {
        let parts: Vec<&str> = token_id.split('_').collect();
        if parts.len() != 3 || parts[0] != "property" {
            return None;
        }

        let property_id = parts[1].parse().ok()?;
        let share_number = parts[2].parse().ok()?;
        Some((property_id, share_number))
    }

    /// Create extension data for a property share NFT
    pub fn create_share_extension(
        property_id: u64,
        share_number: u64,
        metadata_cid: Option<String>,
    ) -> NftExtension {
        NftExtension {
            property_id,
            share_number,
            metadata_cid,
        }
    }

    /// Generate metadata URI for a property share
    /// 
    /// Uses IPFS CID if available, otherwise generates a placeholder
    pub fn generate_metadata_uri(metadata_cid: Option<&str>) -> Option<String> {
        metadata_cid.map(|cid| format!("ipfs://{}", cid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmwasm_std::{testing::mock_dependencies, Addr};

    #[test]
    fn test_instantiate_cw721_message() {
        let msg = instantiate_cw721(
            123,
            "Test Property Shares".to_string(),
            "TPS".to_string(),
            Addr::unchecked("admin"),
            Addr::unchecked("minter"),
        ).unwrap();

        match msg {
            CosmosMsg::Wasm(WasmMsg::Instantiate { code_id, label, .. }) => {
                assert_eq!(code_id, 123);
                assert!(label.contains("Test Property Shares"));
            }
            _ => panic!("Expected WasmMsg::Instantiate"),
        }
    }

    #[test]
    fn test_mint_to_message() {
        let extension = NftExtension {
            property_id: 1,
            share_number: 42,
            metadata_cid: Some("QmTest123".to_string()),
        };

        let msg = mint_to(
            Addr::unchecked("cw721_contract"),
            Addr::unchecked("recipient"),
            "property_1_000042".to_string(),
            Some("ipfs://QmTest123".to_string()),
            Some(extension),
        ).unwrap();

        match msg {
            CosmosMsg::Wasm(WasmMsg::Execute { contract_addr, .. }) => {
                assert_eq!(contract_addr, "cw721_contract");
            }
            _ => panic!("Expected WasmMsg::Execute"),
        }
    }

    #[test]
    fn test_batch_mint_messages() {
        let tokens = vec![
            ("property_1_001".to_string(), None, None),
            ("property_1_002".to_string(), Some("ipfs://test".to_string()), None),
        ];

        let messages = batch_mint_to(
            Addr::unchecked("cw721_contract"),
            Addr::unchecked("recipient"),
            tokens,
        ).unwrap();

        assert_eq!(messages.len(), 2);
        for msg in messages {
            match msg {
                CosmosMsg::Wasm(WasmMsg::Execute { contract_addr, .. }) => {
                    assert_eq!(contract_addr, "cw721_contract");
                }
                _ => panic!("Expected WasmMsg::Execute"),
            }
        }
    }

    #[test]
    fn test_transfer_nft_message() {
        let msg = transfer_nft(
            Addr::unchecked("cw721_contract"),
            Addr::unchecked("new_owner"),
            "property_1_001".to_string(),
        ).unwrap();

        match msg {
            CosmosMsg::Wasm(WasmMsg::Execute { contract_addr, .. }) => {
                assert_eq!(contract_addr, "cw721_contract");
            }
            _ => panic!("Expected WasmMsg::Execute"),
        }
    }

    #[test]
    fn test_token_id_generation() {
        let token_id = tokenestate::generate_token_id(1, 42);
        assert_eq!(token_id, "property_1_000042");

        let token_id = tokenestate::generate_token_id(999, 1);
        assert_eq!(token_id, "property_999_000001");
    }

    #[test]
    fn test_token_id_parsing() {
        let (property_id, share_number) = tokenestate::parse_token_id("property_1_000042").unwrap();
        assert_eq!(property_id, 1);
        assert_eq!(share_number, 42);

        assert!(tokenestate::parse_token_id("invalid_format").is_none());
        assert!(tokenestate::parse_token_id("property_invalid_number").is_none());
    }

    #[test]
    fn test_create_share_extension() {
        let extension = tokenestate::create_share_extension(
            1,
            42,
            Some("QmTest123".to_string()),
        );

        assert_eq!(extension.property_id, 1);
        assert_eq!(extension.share_number, 42);
        assert_eq!(extension.metadata_cid, Some("QmTest123".to_string()));
    }

    #[test]
    fn test_generate_metadata_uri() {
        let uri = tokenestate::generate_metadata_uri(Some("QmTest123"));
        assert_eq!(uri, Some("ipfs://QmTest123".to_string()));

        let uri = tokenestate::generate_metadata_uri(None);
        assert_eq!(uri, None);
    }
}
