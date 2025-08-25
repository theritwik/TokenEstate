import { SigningCosmWasmClient } from '@cosmjs/cosmwasm-stargate';
import { 
  getEnvironmentConfig, 
  createWallet, 
  getWalletAddress 
} from './env';
import { 
  validateDeployedContracts,
  addPropertyAddresses,
  addTransactionRecord,
  formatTxHash,
  generateContractLabel
} from './utils';

export interface PropertyConfig {
  name: string;
  location: string;
  cid: string; // IPFS CID for metadata
  totalShares: number;
  pricePerShare: {
    amount: string;
    denom: string;
  };
  royaltyBps: number; // Basis points (0-10000)
  manager?: string; // Optional, defaults to deployer
  enableVesting?: boolean;
}

export interface PropertyCreationResult {
  propertyId: number;
  nftAddress: string;
  marketplaceAddress: string;
  splitterAddress: string;
  vestingAddress?: string;
  txHash: string;
}

/**
 * Instantiate ADO contracts for a property
 */
async function instantiatePropertyADOs(
  client: SigningCosmWasmClient,
  senderAddress: string,
  config: PropertyConfig,
  propertyId: number
): Promise<{
  nftAddress: string;
  marketplaceAddress: string;
  splitterAddress: string;
  vestingAddress?: string;
  txHashes: string[];
}> {
  const envConfig = getEnvironmentConfig();
  const txHashes: string[] = [];

  console.log('🏗️  Instantiating property ADOs...');

  // 1. Instantiate CW721 NFT contract
  console.log('  📄 Creating CW721 NFT contract...');
  const nftInstantiateMsg = {
    name: `${config.name} Shares`,
    symbol: config.name.replace(/\s+/g, '').toUpperCase().substring(0, 10),
    minter: senderAddress // Hub will be the minter
  };

  const nftResult = await client.instantiate(
    senderAddress,
    envConfig.adoCodeIds.cw721,
    nftInstantiateMsg,
    generateContractLabel('nft', propertyId),
    'auto',
    { admin: senderAddress }
  );
  txHashes.push(nftResult.transactionHash);
  console.log(`    ✅ NFT: ${nftResult.contractAddress}`);

  // 2. Instantiate Marketplace contract
  console.log('  🏪 Creating Marketplace contract...');
  const marketplaceInstantiateMsg = {
    modules: [{
      name: 'cw721',
      address: nftResult.contractAddress
    }],
    kernel_address: envConfig.addresses.kernel
  };

  const marketplaceResult = await client.instantiate(
    senderAddress,
    envConfig.adoCodeIds.marketplace,
    marketplaceInstantiateMsg,
    generateContractLabel('marketplace', propertyId),
    'auto',
    { admin: senderAddress }
  );
  txHashes.push(marketplaceResult.transactionHash);
  console.log(`    ✅ Marketplace: ${marketplaceResult.contractAddress}`);

  // 3. Instantiate Splitter contract for rent distribution
  console.log('  💰 Creating Splitter contract...');
  const splitterInstantiateMsg = {
    recipients: [
      {
        address: senderAddress,
        percent: "1.0" // Initially 100% to creator, will be updated as shares are sold
      }
    ],
    kernel_address: envConfig.addresses.kernel
  };

  const splitterResult = await client.instantiate(
    senderAddress,
    envConfig.adoCodeIds.splitter,
    splitterInstantiateMsg,
    generateContractLabel('splitter', propertyId),
    'auto',
    { admin: senderAddress }
  );
  txHashes.push(splitterResult.transactionHash);
  console.log(`    ✅ Splitter: ${splitterResult.contractAddress}`);

  // 4. Optionally instantiate Vesting contract
  let vestingAddress: string | undefined;
  if (config.enableVesting && envConfig.adoCodeIds.vesting) {
    console.log('  ⏰ Creating Vesting contract...');
    const vestingInstantiateMsg = {
      denom: config.pricePerShare.denom,
      kernel_address: envConfig.addresses.kernel
    };

    const vestingResult = await client.instantiate(
      senderAddress,
      envConfig.adoCodeIds.vesting,
      vestingInstantiateMsg,
      generateContractLabel('vesting', propertyId),
      'auto',
      { admin: senderAddress }
    );
    txHashes.push(vestingResult.transactionHash);
    vestingAddress = vestingResult.contractAddress;
    console.log(`    ✅ Vesting: ${vestingAddress}`);
  }

  return {
    nftAddress: nftResult.contractAddress,
    marketplaceAddress: marketplaceResult.contractAddress,
    splitterAddress: splitterResult.contractAddress,
    vestingAddress,
    txHashes
  };
}

/**
 * Create a new property and register it with the hub
 */
export async function createProperty(config: PropertyConfig): Promise<PropertyCreationResult> {
  console.log(`🏗️  Creating property: ${config.name}`);
  console.log(`   📍 Location: ${config.location}`);
  console.log(`   🔗 IPFS CID: ${config.cid}`);
  console.log(`   📊 Total Shares: ${config.totalShares}`);
  console.log(`   💰 Price per Share: ${config.pricePerShare.amount} ${config.pricePerShare.denom}`);
  console.log(`   👑 Royalty: ${config.royaltyBps / 100}%\n`);

  // Validate prerequisites
  const { hub } = validateDeployedContracts();
  
  const envConfig = getEnvironmentConfig();
  const wallet = await createWallet(envConfig.mnemonic, envConfig.chain.prefix);
  const senderAddress = await getWalletAddress(wallet);

  const client = await SigningCosmWasmClient.connectWithSigner(
    envConfig.chain.rpc,
    wallet,
    { gasPrice: envConfig.chain.gasPrice }
  );

  // First, query the hub for the next property ID
  const hubState = await client.queryContractSmart(hub, { get_config: {} });
  console.log('📋 Hub configuration retrieved');

  // For this demo, we'll simulate getting the next property ID
  // In a real implementation, this would be queried from the hub
  const propertyId = Date.now() % 1000000; // Simple ID generation for demo

  // Instantiate ADO contracts
  const adoResults = await instantiatePropertyADOs(
    client,
    senderAddress,
    config,
    propertyId
  );

  // Register property with the hub
  console.log('📝 Registering property with hub...');
  const createPropertyMsg = {
    create_property: {
      name: config.name,
      location: config.location,
      ipfs_cid: config.cid,
      total_shares: config.totalShares,
      price_per_share: config.pricePerShare,
      manager: config.manager || senderAddress,
      royalty_bps: config.royaltyBps,
      collection_name: `${config.name} Collection`,
      collection_symbol: config.name.replace(/\s+/g, '').toUpperCase().substring(0, 6),
      enable_vesting: config.enableVesting || false
    }
  };

  const createResult = await client.execute(
    senderAddress,
    hub,
    createPropertyMsg,
    'auto'
  );

  console.log(`✅ Property created with ID: ${propertyId}`);
  console.log(`📝 Transaction: ${formatTxHash(createResult.transactionHash)}\n`);

  // Save addresses and transaction records
  addPropertyAddresses(
    propertyId,
    config.name,
    {
      nftAddress: adoResults.nftAddress,
      marketplaceAddress: adoResults.marketplaceAddress,
      splitterAddress: adoResults.splitterAddress,
      vestingAddress: adoResults.vestingAddress
    },
    createResult.transactionHash
  );

  // Record all transactions
  const allTxHashes = [...adoResults.txHashes, createResult.transactionHash];
  allTxHashes.forEach((hash, index) => {
    const txType = index < adoResults.txHashes.length 
      ? `instantiate_ado_${index + 1}` 
      : 'create_property';
    
    addTransactionRecord(hash, txType, {
      propertyId,
      propertyName: config.name,
      step: index + 1,
      totalSteps: allTxHashes.length
    });
  });

  console.log('📋 Property Summary:');
  console.log(`   🆔 Property ID: ${propertyId}`);
  console.log(`   📄 NFT Contract: ${adoResults.nftAddress}`);
  console.log(`   🏪 Marketplace: ${adoResults.marketplaceAddress}`);
  console.log(`   💰 Splitter: ${adoResults.splitterAddress}`);
  if (adoResults.vestingAddress) {
    console.log(`   ⏰ Vesting: ${adoResults.vestingAddress}`);
  }
  console.log(`   📝 Total Transactions: ${allTxHashes.length}`);

  return {
    propertyId,
    nftAddress: adoResults.nftAddress,
    marketplaceAddress: adoResults.marketplaceAddress,
    splitterAddress: adoResults.splitterAddress,
    vestingAddress: adoResults.vestingAddress,
    txHash: createResult.transactionHash
  };
}

/**
 * Main function for CLI usage
 */
async function main(): Promise<void> {
  try {
    const args = process.argv.slice(2);
    
    if (args.length === 0 || args.includes('--help')) {
      console.log('Usage: ts-node createProperty.ts [options]');
      console.log('');
      console.log('Options:');
      console.log('  --name="Property Name"          Property name (required)');
      console.log('  --location="City, State"        Property location (required)');
      console.log('  --cid="QmXXX..."               IPFS CID for metadata (required)');
      console.log('  --total-shares=1000             Total number of shares (required)');
      console.log('  --price-amount=100              Price per share amount (required)');
      console.log('  --price-denom=uusd              Price per share denomination (required)');
      console.log('  --royalty-bps=250               Royalty in basis points (optional, default: 250)');
      console.log('  --manager=andr1...              Property manager address (optional)');
      console.log('  --enable-vesting                Enable vesting contract (optional)');
      console.log('');
      console.log('Example:');
      console.log('  ts-node createProperty.ts \\');
      console.log('    --name="Sunset Villa" \\');
      console.log('    --location="Miami, FL" \\');
      console.log('    --cid="QmSunsetVilla123" \\');
      console.log('    --total-shares=1000 \\');
      console.log('    --price-amount=100 \\');
      console.log('    --price-denom=uusd \\');
      console.log('    --royalty-bps=250');
      return;
    }

    // Parse command line arguments
    const getArg = (name: string): string | undefined => {
      const arg = args.find(a => a.startsWith(`--${name}=`));
      return arg?.split('=')[1];
    };

    const config: PropertyConfig = {
      name: getArg('name') || '',
      location: getArg('location') || '',
      cid: getArg('cid') || '',
      totalShares: parseInt(getArg('total-shares') || '0'),
      pricePerShare: {
        amount: getArg('price-amount') || '0',
        denom: getArg('price-denom') || 'uusd'
      },
      royaltyBps: parseInt(getArg('royalty-bps') || '250'),
      manager: getArg('manager'),
      enableVesting: args.includes('--enable-vesting')
    };

    // Validate required fields
    const requiredFields = ['name', 'location', 'cid'];
    const missingFields = requiredFields.filter(field => !config[field as keyof PropertyConfig]);
    
    if (missingFields.length > 0 || config.totalShares <= 0 || config.pricePerShare.amount === '0') {
      console.error('❌ Missing required arguments:');
      if (missingFields.length > 0) {
        console.error(`   Missing: ${missingFields.join(', ')}`);
      }
      if (config.totalShares <= 0) {
        console.error('   total-shares must be greater than 0');
      }
      if (config.pricePerShare.amount === '0') {
        console.error('   price-amount must be greater than 0');
      }
      console.error('\nUse --help for usage information');
      process.exit(1);
    }

    console.log('🚀 TokenEstate Property Creation\n');
    
    const result = await createProperty(config);
    
    console.log('\n✅ Property creation completed successfully!');
    console.log(`🎉 Your property "${config.name}" is now ready for minting!`);
    
  } catch (error) {
    console.error('❌ Property creation failed:', error);
    process.exit(1);
  }
}

// Run if this script is executed directly
if (require.main === module) {
  main();
}

export default { createProperty };
