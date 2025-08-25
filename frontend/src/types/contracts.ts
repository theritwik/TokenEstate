/**
 * TypeScript definitions for TokenEstate smart contracts
 * 
 * These types mirror the Rust contract definitions and provide
 * type safety for frontend interactions with the blockchain.
 */

export interface PropertyInfo {
  property_id: string;
  name: string;
  address: string;
  total_value: string; // Uint128 as string
  total_tokens: string; // Uint128 as string
  available_tokens: string; // Uint128 as string
  manager: string; // Address as string
  expected_yield: string; // Decimal as string
  status: PropertyStatus;
  metadata_uri?: string;
  created_at: number; // u64 timestamp
  updated_at: number; // u64 timestamp
}

export enum PropertyStatus {
  UnderReview = 'under_review',
  Active = 'active',
  FullyTokenized = 'fully_tokenized',
  Suspended = 'suspended',
  Retired = 'retired',
}

export interface TokenHolder {
  holder: string; // Address as string
  token_count: string; // Uint128 as string
  invested_amount: string; // Uint128 as string
  first_acquired: number; // u64 timestamp
  last_acquired: number; // u64 timestamp
  total_yield_received: string; // Uint128 as string
}

export interface YieldDistribution {
  distribution_id: string;
  property_id: string;
  total_amount: string; // Uint128 as string
  amount_per_token: string; // Decimal as string
  period: string;
  yield_type: YieldType;
  distributed_at: number; // u64 timestamp
  notes?: string;
}

export enum YieldType {
  Rental = 'rental',
  Bonus = 'bonus',
  Capital = 'capital',
  Miscellaneous = 'miscellaneous',
}

export interface Config {
  admin: string; // Address as string
  min_investment: string; // Uint128 as string
  max_ownership_percentage: string; // Decimal as string
  platform_fee: string; // Decimal as string
  registration_open: boolean;
  fee_recipient: string; // Address as string
}

// Contract message types
export interface InstantiateMsg {
  property_info: PropertyInfo;
  config: Config;
  initial_holders?: TokenHolder[];
}

export interface PurchaseTokensMsg {
  token_count: string; // Uint128 as string
  max_amount: string; // Uint128 as string
}

export interface TransferTokensMsg {
  to: string; // Address as string
  token_count: string; // Uint128 as string
}

export interface DistributeYieldMsg {
  total_amount: string; // Uint128 as string
  period: string;
  yield_type: YieldType;
  notes?: string;
}

export interface UpdatePropertyMsg {
  name?: string;
  expected_yield?: string; // Decimal as string
  status?: PropertyStatus;
  metadata_uri?: string;
}

export interface UpdateConfigMsg {
  admin?: string;
  min_investment?: string;
  max_ownership_percentage?: string;
  platform_fee?: string;
  registration_open?: boolean;
  fee_recipient?: string;
}

// Query response types
export interface PurchaseCostResponse {
  base_cost: string; // Uint128 as string
  platform_fee: string; // Uint128 as string
  total_cost: string; // Uint128 as string
  price_per_token: string; // Decimal as string
  exceeds_ownership_limit: boolean;
}

export interface YieldSummaryResponse {
  holder: string; // Address as string
  token_count: string; // Uint128 as string
  ownership_percentage: string; // Decimal as string
  total_yield_received: string; // Uint128 as string
  average_yield_per_token: string; // Decimal as string
  distribution_count: number; // u64
  last_distribution_date?: number; // u64 timestamp
}

export interface PropertyStatsResponse {
  total_holders: number; // u64
  tokenization_percentage: string; // Decimal as string
  total_raised: string; // Uint128 as string
  total_yield_distributed: string; // Uint128 as string
  distribution_count: number; // u64
  average_holding_size: string; // Decimal as string
  last_distribution_date?: number; // u64 timestamp
  current_valuation: string; // Uint128 as string
}

// Frontend-specific types
export interface FormattedPropertyInfo extends Omit<PropertyInfo, 'total_value' | 'total_tokens' | 'available_tokens' | 'expected_yield'> {
  total_value: number;
  total_tokens: number;
  available_tokens: number;
  expected_yield: number;
  price_per_token: number;
  tokenization_percentage: number;
}

export interface FormattedTokenHolder extends Omit<TokenHolder, 'token_count' | 'invested_amount' | 'total_yield_received'> {
  token_count: number;
  invested_amount: number;
  total_yield_received: number;
  ownership_percentage: number;
}

export interface FormattedYieldDistribution extends Omit<YieldDistribution, 'total_amount' | 'amount_per_token'> {
  total_amount: number;
  amount_per_token: number;
}

// Wallet and connection types
export interface WalletInfo {
  address: string;
  isConnected: boolean;
  balance: string; // USD balance
  chainId: string;
}

export interface TransactionResult {
  success: boolean;
  transactionHash?: string;
  error?: string;
}

// API response wrapper
export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
  message?: string;
}

// Investment calculation types
export interface InvestmentCalculation {
  tokenCount: number;
  baseCost: number;
  platformFee: number;
  totalCost: number;
  pricePerToken: number;
  ownershipPercentage: number;
  exceedsLimit: boolean;
  estimatedAnnualYield: number;
  estimatedMonthlyYield: number;
}

// Filter and pagination types
export interface PropertyFilters {
  status?: PropertyStatus[];
  minValue?: number;
  maxValue?: number;
  minYield?: number;
  maxYield?: number;
  location?: string;
  sortBy?: 'value' | 'yield' | 'created_at' | 'tokenization_percentage';
  sortOrder?: 'asc' | 'desc';
}

export interface PaginationParams {
  page: number;
  limit: number;
  total?: number;
}

export interface PropertyListResponse {
  properties: FormattedPropertyInfo[];
  pagination: PaginationParams;
  filters: PropertyFilters;
}

// Chart and analytics types
export interface YieldChartData {
  period: string;
  amount: number;
  cumulativeAmount: number;
  annualizedYield: number;
}

export interface PropertyPerformanceData {
  totalValue: number;
  totalYield: number;
  yieldHistory: YieldChartData[];
  holderCount: number;
  tokenizationProgress: number;
}

// Error types
export interface ContractError {
  type: string;
  message: string;
  details?: Record<string, any>;
}

export interface ValidationError {
  field: string;
  message: string;
}

// Form types
export interface PropertyForm {
  name: string;
  address: string;
  totalValue: number;
  totalTokens: number;
  expectedYield: number;
  metadataUri?: string;
}

export interface InvestmentForm {
  propertyId: string;
  tokenCount: number;
  maxAmount: number;
  agreedToTerms: boolean;
}

export interface TransferForm {
  recipient: string;
  tokenCount: number;
  note?: string;
}
