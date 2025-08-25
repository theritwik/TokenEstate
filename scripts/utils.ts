import { writeFileSync, readFileSync, existsSync } from 'fs';
import * as path from 'path';
import { ContractAddresses } from './env';

/**
 * Address book for deployed contracts and properties
 */
export interface AddressBook {
  // Core contract addresses
  hub?: string;
  distributor?: string;
  kernel?: string;
  // Property-specific addresses
  properties?: Record<string, PropertyAddresses>;
  // Transaction history
  transactions?: TransactionRecord[];
  // Other addresses (code IDs, etc.)
  [key: string]: string | Record<string, PropertyAddresses> | TransactionRecord[] | undefined;
}

export interface PropertyAddresses {
  id: number;
  name: string;
  nftAddress: string;
  marketplaceAddress: string;
  splitterAddress: string;
  vestingAddress?: string;
  createdAt: string;
  txHash: string;
}

export interface TransactionRecord {
  hash: string;
  type: string;
  timestamp: string;
  details: Record<string, unknown>;
}

const ADDRESSES_FILE = 'addresses.json';

/**
 * Load addresses from JSON file
 */
export function loadAddressesFile(): AddressBook {
  if (!existsSync(ADDRESSES_FILE)) {
    return {
      properties: {},
      transactions: []
    };
  }

  try {
    const content = readFileSync(ADDRESSES_FILE, 'utf8');
    return JSON.parse(content);
  } catch (error) {
    console.warn(`Warning: Could not parse ${ADDRESSES_FILE}, starting fresh`);
    return {
      properties: {},
      transactions: []
    };
  }
}

/**
 * Save addresses to JSON file
 */
export function updateAddressesFile(addresses: AddressBook): void {
  try {
    const content = JSON.stringify(addresses, null, 2);
    writeFileSync(ADDRESSES_FILE, content);
  } catch (error) {
    console.error(`Error writing ${ADDRESSES_FILE}:`, error);
    throw error;
  }
}

/**
 * Add property addresses to the address book
 */
export function addPropertyAddresses(
  propertyId: number,
  name: string,
  addresses: {
    nftAddress: string;
    marketplaceAddress: string;
    splitterAddress: string;
    vestingAddress?: string;
  },
  txHash: string
): void {
  const addressBook = loadAddressesFile();
  
  if (!addressBook.properties) {
    addressBook.properties = {};
  }

  const propertyKey = `property_${propertyId}`;
  addressBook.properties[propertyKey] = {
    id: propertyId,
    name,
    nftAddress: addresses.nftAddress,
    marketplaceAddress: addresses.marketplaceAddress,
    splitterAddress: addresses.splitterAddress,
    vestingAddress: addresses.vestingAddress,
    createdAt: new Date().toISOString(),
    txHash
  };

  updateAddressesFile(addressBook);
}

/**
 * Add transaction record
 */
export function addTransactionRecord(
  hash: string,
  type: string,
  details: Record<string, unknown>
): void {
  const addressBook = loadAddressesFile();
  
  if (!addressBook.transactions) {
    addressBook.transactions = [];
  }

  addressBook.transactions.push({
    hash,
    type,
    timestamp: new Date().toISOString(),
    details
  });

  updateAddressesFile(addressBook);
}

/**
 * Get property addresses by ID
 */
export function getPropertyAddresses(propertyId: number): PropertyAddresses | undefined {
  const addressBook = loadAddressesFile();
  const propertyKey = `property_${propertyId}`;
  return addressBook.properties?.[propertyKey];
}

/**
 * List all properties
 */
export function listAllProperties(): PropertyAddresses[] {
  const addressBook = loadAddressesFile();
  if (!addressBook.properties) {
    return [];
  }
  return Object.values(addressBook.properties);
}

/**
 * Display address book summary
 */
export function displayAddressBook(): void {
  const addressBook = loadAddressesFile();
  
  console.log('📚 Address Book Summary:');
  console.log(`  Hub: ${addressBook.hub || 'Not deployed'}`);
  console.log(`  Distributor: ${addressBook.distributor || 'Not deployed'}`);
  console.log(`  Kernel: ${addressBook.kernel || 'Not configured'}`);
  
  if (addressBook.properties && Object.keys(addressBook.properties).length > 0) {
    console.log('\n🏠 Properties:');
    Object.values(addressBook.properties).forEach(property => {
      console.log(`  ${property.id}. ${property.name}`);
      console.log(`     NFT: ${property.nftAddress}`);
      console.log(`     Marketplace: ${property.marketplaceAddress}`);
      console.log(`     Splitter: ${property.splitterAddress}`);
      if (property.vestingAddress) {
        console.log(`     Vesting: ${property.vestingAddress}`);
      }
    });
  }
  
  if (addressBook.transactions && addressBook.transactions.length > 0) {
    console.log(`\n📝 Transaction History: ${addressBook.transactions.length} records`);
    const recentTxs = addressBook.transactions.slice(-3);
    recentTxs.forEach(tx => {
      console.log(`  ${tx.type}: ${tx.hash.substring(0, 12)}... (${tx.timestamp.split('T')[0]})`);
    });
  }
  
  console.log('');
}

/**
 * Validate required contract addresses
 */
export function validateDeployedContracts(): { hub: string; distributor: string } {
  const addressBook = loadAddressesFile();
  
  if (!addressBook.hub) {
    throw new Error('Hub contract not deployed. Run deploy.ts first.');
  }
  
  if (!addressBook.distributor) {
    throw new Error('Distributor contract not deployed. Run deploy.ts first.');
  }
  
  return {
    hub: addressBook.hub,
    distributor: addressBook.distributor
  };
}

/**
 * Format transaction hash for display
 */
export function formatTxHash(hash: string): string {
  return `${hash.substring(0, 8)}...${hash.substring(hash.length - 8)}`;
}

/**
 * Format coin amount for display
 */
export function formatCoin(amount: string, denom: string): string {
  const num = parseInt(amount);
  if (num >= 1000000) {
    return `${(num / 1000000).toFixed(2)}M ${denom}`;
  } else if (num >= 1000) {
    return `${(num / 1000).toFixed(2)}K ${denom}`;
  }
  return `${num} ${denom}`;
}

/**
 * Wait for a specified number of milliseconds
 */
export function sleep(ms: number): Promise<void> {
  return new Promise(resolve => setTimeout(resolve, ms));
}

/**
 * Generate a unique label for contract instantiation
 */
export function generateContractLabel(prefix: string, propertyId?: number): string {
  const timestamp = Date.now();
  if (propertyId !== undefined) {
    return `${prefix}-property-${propertyId}-${timestamp}`;
  }
  return `${prefix}-${timestamp}`;
}

export default {
  loadAddressesFile,
  updateAddressesFile,
  addPropertyAddresses,
  addTransactionRecord,
  getPropertyAddresses,
  listAllProperties,
  displayAddressBook,
  validateDeployedContracts,
  formatTxHash,
  formatCoin,
  sleep,
  generateContractLabel
};
