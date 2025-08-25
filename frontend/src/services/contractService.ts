import { CosmWasmClient, SigningCosmWasmClient } from '@cosmjs/cosmwasm-stargate';
import { DirectSecp256k1HdWallet } from '@cosmjs/proto-signing';
import { GasPrice } from '@cosmjs/stargate';
import {
  PropertyInfo,
  TokenHolder,
  YieldDistribution,
  Config,
  PurchaseTokensMsg,
  TransferTokensMsg,
  DistributeYieldMsg,
  UpdatePropertyMsg,
  PurchaseCostResponse,
  YieldSummaryResponse,
  PropertyStatsResponse,
  TransactionResult,
  FormattedPropertyInfo,
} from '../types/contracts';

/**
 * Service class for interacting with TokenEstate smart contracts
 * 
 * This service provides a high-level interface for all contract interactions,
 * handling serialization, error handling, and response formatting.
 * It abstracts away the complexity of CosmWasm client interactions.
 */
export class ContractService {
  private client: CosmWasmClient | null = null;
  private signingClient: SigningCosmWasmClient | null = null;
  private contractAddress: string;
  private chainId: string;
  private rpcEndpoint: string;

  constructor(
    contractAddress: string,
    chainId: string = 'andromeda-1',
    rpcEndpoint: string = 'https://rpc.andromeda-1.andromeda.io'
  ) {
    this.contractAddress = contractAddress;
    this.chainId = chainId;
    this.rpcEndpoint = rpcEndpoint;
  }

  /**
   * Initialize the read-only client for queries
   * 
   * This client can be used for all query operations that don't
   * require a connected wallet or signing capability.
   */
  async initializeClient(): Promise<void> {
    if (!this.client) {
      this.client = await CosmWasmClient.connect(this.rpcEndpoint);
    }
  }

  /**
   * Initialize the signing client for transactions
   * 
   * Requires a wallet to be connected. This client can execute
   * transactions that modify contract state.
   */
  async initializeSigningClient(wallet: DirectSecp256k1HdWallet): Promise<void> {
    const gasPrice = GasPrice.fromString('0.025uandr');
    this.signingClient = await SigningCosmWasmClient.connectWithSigner(
      this.rpcEndpoint,
      wallet,
      { gasPrice }
    );
  }

  /**
   * Ensure the appropriate client is initialized
   */
  private async ensureClient(signing: boolean = false): Promise<void> {
    if (signing && !this.signingClient) {
      throw new Error('Signing client not initialized. Please connect your wallet.');
    }
    if (!signing && !this.client) {
      await this.initializeClient();
    }
  }

  // Query Methods

  /**
   * Get complete property information
   */
  async getProperty(): Promise<PropertyInfo> {
    await this.ensureClient();
    
    try {
      const result = await this.client!.queryContractSmart(
        this.contractAddress,
        { get_property: {} }
      );
      return result;
    } catch (error) {
      throw new Error(`Failed to fetch property info: ${error}`);
    }
  }

  /**
   * Get formatted property information with calculated fields
   */
  async getFormattedProperty(): Promise<FormattedPropertyInfo> {
    const property = await this.getProperty();
    
    const totalValue = parseInt(property.total_value) / 1_000_000; // Convert from micro-USD
    const totalTokens = parseInt(property.total_tokens);
    const availableTokens = parseInt(property.available_tokens);
    const expectedYield = parseFloat(property.expected_yield);
    
    const pricePerToken = totalValue / totalTokens;
    const tokensSold = totalTokens - availableTokens;
    const tokenizationPercentage = (tokensSold / totalTokens) * 100;

    return {
      ...property,
      total_value: totalValue,
      total_tokens: totalTokens,
      available_tokens: availableTokens,
      expected_yield: expectedYield,
      price_per_token: pricePerToken,
      tokenization_percentage: tokenizationPercentage,
    };
  }

  /**
   * Get token holder information
   */
  async getTokenHolder(holderAddress: string): Promise<TokenHolder | null> {
    await this.ensureClient();
    
    try {
      const result = await this.client!.queryContractSmart(
        this.contractAddress,
        { get_token_holder: { holder: holderAddress } }
      );
      return result;
    } catch (error) {
      throw new Error(`Failed to fetch token holder info: ${error}`);
    }
  }

  /**
   * Get all token holders with pagination
   */
  async getAllTokenHolders(
    startAfter?: string,
    limit: number = 30
  ): Promise<TokenHolder[]> {
    await this.ensureClient();
    
    try {
      const result = await this.client!.queryContractSmart(
        this.contractAddress,
        { 
          get_all_token_holders: { 
            start_after: startAfter,
            limit 
          } 
        }
      );
      return result;
    } catch (error) {
      throw new Error(`Failed to fetch token holders: ${error}`);
    }
  }

  /**
   * Get yield distribution history
   */
  async getYieldHistory(
    startDate?: number,
    endDate?: number,
    startAfter?: string,
    limit: number = 30
  ): Promise<YieldDistribution[]> {
    await this.ensureClient();
    
    try {
      const result = await this.client!.queryContractSmart(
        this.contractAddress,
        { 
          get_yield_history: { 
            start_date: startDate,
            end_date: endDate,
            start_after: startAfter,
            limit 
          } 
        }
      );
      return result;
    } catch (error) {
      throw new Error(`Failed to fetch yield history: ${error}`);
    }
  }

  /**
   * Get contract configuration
   */
  async getConfig(): Promise<Config> {
    await this.ensureClient();
    
    try {
      const result = await this.client!.queryContractSmart(
        this.contractAddress,
        { get_config: {} }
      );
      return result;
    } catch (error) {
      throw new Error(`Failed to fetch config: ${error}`);
    }
  }

  /**
   * Calculate purchase cost for tokens
   */
  async calculatePurchaseCost(tokenCount: string): Promise<PurchaseCostResponse> {
    await this.ensureClient();
    
    try {
      const result = await this.client!.queryContractSmart(
        this.contractAddress,
        { calculate_purchase_cost: { token_count: tokenCount } }
      );
      return result;
    } catch (error) {
      throw new Error(`Failed to calculate purchase cost: ${error}`);
    }
  }

  /**
   * Get yield summary for a holder
   */
  async getHolderYieldSummary(holderAddress: string): Promise<YieldSummaryResponse> {
    await this.ensureClient();
    
    try {
      const result = await this.client!.queryContractSmart(
        this.contractAddress,
        { get_holder_yield_summary: { holder: holderAddress } }
      );
      return result;
    } catch (error) {
      throw new Error(`Failed to fetch holder yield summary: ${error}`);
    }
  }

  /**
   * Get property statistics
   */
  async getPropertyStats(): Promise<PropertyStatsResponse> {
    await this.ensureClient();
    
    try {
      const result = await this.client!.queryContractSmart(
        this.contractAddress,
        { get_property_stats: {} }
      );
      return result;
    } catch (error) {
      throw new Error(`Failed to fetch property stats: ${error}`);
    }
  }

  /**
   * Check if contract is paused
   */
  async isPaused(): Promise<boolean> {
    await this.ensureClient();
    
    try {
      const result = await this.client!.queryContractSmart(
        this.contractAddress,
        { is_paused: {} }
      );
      return result;
    } catch (error) {
      throw new Error(`Failed to check pause status: ${error}`);
    }
  }

  // Transaction Methods

  /**
   * Purchase property tokens
   */
  async purchaseTokens(
    senderAddress: string,
    msg: PurchaseTokensMsg,
    funds: { amount: string; denom: string }[]
  ): Promise<TransactionResult> {
    await this.ensureClient(true);
    
    try {
      const executeMsg = {
        purchase_tokens: {
          token_count: msg.token_count,
          max_amount: msg.max_amount,
        },
      };

      const result = await this.signingClient!.execute(
        senderAddress,
        this.contractAddress,
        executeMsg,
        'auto',
        undefined,
        funds
      );

      return {
        success: true,
        transactionHash: result.transactionHash,
      };
    } catch (error) {
      return {
        success: false,
        error: `Transaction failed: ${error}`,
      };
    }
  }

  /**
   * Transfer tokens to another address
   */
  async transferTokens(
    senderAddress: string,
    msg: TransferTokensMsg
  ): Promise<TransactionResult> {
    await this.ensureClient(true);
    
    try {
      const executeMsg = {
        transfer_tokens: {
          to: msg.to,
          token_count: msg.token_count,
        },
      };

      const result = await this.signingClient!.execute(
        senderAddress,
        this.contractAddress,
        executeMsg,
        'auto'
      );

      return {
        success: true,
        transactionHash: result.transactionHash,
      };
    } catch (error) {
      return {
        success: false,
        error: `Transaction failed: ${error}`,
      };
    }
  }

  /**
   * Distribute yield (manager only)
   */
  async distributeYield(
    senderAddress: string,
    msg: DistributeYieldMsg,
    funds: { amount: string; denom: string }[]
  ): Promise<TransactionResult> {
    await this.ensureClient(true);
    
    try {
      const executeMsg = {
        distribute_yield: {
          total_amount: msg.total_amount,
          period: msg.period,
          yield_type: msg.yield_type,
          notes: msg.notes,
        },
      };

      const result = await this.signingClient!.execute(
        senderAddress,
        this.contractAddress,
        executeMsg,
        'auto',
        undefined,
        funds
      );

      return {
        success: true,
        transactionHash: result.transactionHash,
      };
    } catch (error) {
      return {
        success: false,
        error: `Transaction failed: ${error}`,
      };
    }
  }

  /**
   * Update property information (manager only)
   */
  async updateProperty(
    senderAddress: string,
    msg: UpdatePropertyMsg
  ): Promise<TransactionResult> {
    await this.ensureClient(true);
    
    try {
      const executeMsg = {
        update_property: {
          name: msg.name,
          expected_yield: msg.expected_yield,
          status: msg.status,
          metadata_uri: msg.metadata_uri,
        },
      };

      const result = await this.signingClient!.execute(
        senderAddress,
        this.contractAddress,
        executeMsg,
        'auto'
      );

      return {
        success: true,
        transactionHash: result.transactionHash,
      };
    } catch (error) {
      return {
        success: false,
        error: `Transaction failed: ${error}`,
      };
    }
  }

  // Utility Methods

  /**
   * Format currency amounts from micro-units to human-readable
   */
  static formatCurrency(amount: string | number, decimals: number = 2): string {
    const value = typeof amount === 'string' ? parseInt(amount) : amount;
    const formatted = (value / 1_000_000).toFixed(decimals);
    return new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: 'USD',
    }).format(parseFloat(formatted));
  }

  /**
   * Format percentage from decimal string
   */
  static formatPercentage(decimal: string | number, decimals: number = 2): string {
    const value = typeof decimal === 'string' ? parseFloat(decimal) : decimal;
    return `${(value * 100).toFixed(decimals)}%`;
  }

  /**
   * Format token count for display
   */
  static formatTokenCount(count: string | number): string {
    const value = typeof count === 'string' ? parseInt(count) : count;
    return new Intl.NumberFormat('en-US').format(value);
  }

  /**
   * Convert micro-units to human-readable format
   */
  static fromMicroUnits(amount: string): number {
    return parseInt(amount) / 1_000_000;
  }

  /**
   * Convert human-readable format to micro-units
   */
  static toMicroUnits(amount: number): string {
    return Math.floor(amount * 1_000_000).toString();
  }
}
