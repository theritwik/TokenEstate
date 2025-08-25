import * as dotenv from 'dotenv';
import { GasPrice } from '@cosmjs/stargate';
import { DirectSecp256k1HdWallet } from '@cosmjs/proto-signing';

// Load environment variables
dotenv.config();
dotenv.config({ path: '.env.local' });

export interface ChainConfig {
  rpc: string;
  rest: string;
  chainId: string;
  gasPrice: GasPrice;
  prefix: string;
}

export interface ADOCodeIds {
  cw721: number;
  marketplace: number;
  splitter: number;
  vesting?: number;
}

export interface ContractAddresses {
  hub?: string;
  distributor?: string;
  kernel?: string;
  // Property-specific addresses will be added dynamically
  [key: string]: string | undefined;
}

export interface EnvironmentConfig {
  chain: ChainConfig;
  mnemonic: string;
  adoCodeIds: ADOCodeIds;
  addresses: ContractAddresses;
}

/**
 * Read configuration from environment variables
 */
export function getEnvironmentConfig(): EnvironmentConfig {
  // Validate required environment variables
  const requiredVars = [
    'RPC_URL',
    'REST_URL', 
    'CHAIN_ID',
    'MNEMONIC',
    'CW721_CODE_ID',
    'MARKETPLACE_CODE_ID',
    'SPLITTER_CODE_ID'
  ];

  for (const varName of requiredVars) {
    if (!process.env[varName]) {
      throw new Error(`Missing required environment variable: ${varName}`);
    }
  }

  const chain: ChainConfig = {
    rpc: process.env.RPC_URL!,
    rest: process.env.REST_URL!,
    chainId: process.env.CHAIN_ID!,
    gasPrice: GasPrice.fromString(process.env.GAS_PRICE || '0.025uandr'),
    prefix: process.env.ADDRESS_PREFIX || 'andr'
  };

  const adoCodeIds: ADOCodeIds = {
    cw721: parseInt(process.env.CW721_CODE_ID!),
    marketplace: parseInt(process.env.MARKETPLACE_CODE_ID!),
    splitter: parseInt(process.env.SPLITTER_CODE_ID!),
    vesting: process.env.VESTING_CODE_ID ? parseInt(process.env.VESTING_CODE_ID) : undefined
  };

  const addresses: ContractAddresses = {
    hub: process.env.HUB_ADDRESS,
    distributor: process.env.DISTRIBUTOR_ADDRESS,
    kernel: process.env.KERNEL_ADDRESS
  };

  return {
    chain,
    mnemonic: process.env.MNEMONIC!,
    adoCodeIds,
    addresses
  };
}

/**
 * Create wallet from mnemonic
 */
export async function createWallet(mnemonic: string, prefix: string = 'andr'): Promise<DirectSecp256k1HdWallet> {
  return await DirectSecp256k1HdWallet.fromMnemonic(mnemonic, {
    prefix
  });
}

/**
 * Get the first account address from wallet
 */
export async function getWalletAddress(wallet: DirectSecp256k1HdWallet): Promise<string> {
  const accounts = await wallet.getAccounts();
  if (accounts.length === 0) {
    throw new Error('No accounts found in wallet');
  }
  return accounts[0].address;
}

/**
 * Validate ADO code IDs are positive integers
 */
export function validateCodeIds(codeIds: ADOCodeIds): void {
  const ids = Object.entries(codeIds);
  for (const [name, id] of ids) {
    if (id !== undefined && (!Number.isInteger(id) || id <= 0)) {
      throw new Error(`Invalid code ID for ${name}: ${id}. Must be a positive integer.`);
    }
  }
}

/**
 * Display environment configuration for verification
 */
export function displayConfig(config: EnvironmentConfig): void {
  console.log('🔧 Environment Configuration:');
  console.log(`  Chain ID: ${config.chain.chainId}`);
  console.log(`  RPC: ${config.chain.rpc}`);
  console.log(`  REST: ${config.chain.rest}`);
  console.log(`  Gas Price: ${config.chain.gasPrice.toString()}`);
  console.log(`  Address Prefix: ${config.chain.prefix}`);
  console.log('\n📋 ADO Code IDs:');
  console.log(`  CW721: ${config.adoCodeIds.cw721}`);
  console.log(`  Marketplace: ${config.adoCodeIds.marketplace}`);
  console.log(`  Splitter: ${config.adoCodeIds.splitter}`);
  if (config.adoCodeIds.vesting) {
    console.log(`  Vesting: ${config.adoCodeIds.vesting}`);
  }
  console.log('\n📍 Contract Addresses:');
  Object.entries(config.addresses).forEach(([name, address]) => {
    if (address) {
      console.log(`  ${name}: ${address}`);
    }
  });
  console.log('');
}

// Export default configuration
export const config = getEnvironmentConfig();
