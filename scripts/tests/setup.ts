/**
 * Jest test setup for TokenEstate e2e tests
 * Configures mocks and global test utilities
 */

// Mock process.env for consistent testing
process.env.MNEMONIC = 'abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about';
process.env.CHAIN_ID = 'galileo-4';
process.env.RPC_ENDPOINT = 'https://rpc.galileo-4.andromedaprotocol.io:443';
process.env.ADMIN_ADDRESS = 'andr1admin123';

// Export mock data for tests
export const mockContractAddresses = {
  hub: 'andr1hub123',
  distributor: 'andr1distributor123',
  marketplace: 'andr1marketplace123',
  allowlist: 'andr1allowlist123',
  kyc: 'andr1kyc123',
};

export const mockResponses = {
  instantiate: { transactionHash: 'mock_tx_hash', contractAddress: 'andr1contract123' },
  execute: { transactionHash: 'mock_execute_hash', gasUsed: 200000 },
  query: { data: 'mock_query_result' },
};
