import { SigningCosmWasmClient } from '@cosmjs/cosmwasm-stargate';
import { 
  getEnvironmentConfig, 
  createWallet, 
  getWalletAddress 
} from './env';
import { 
  validateDeployedContracts,
  addTransactionRecord,
  getPropertyAddresses,
  formatTxHash,
  formatCoin
} from './utils';

export interface ListingConfig {
  propertyId: number;
  tokenId: string;
  price: {
    amount: string;
    denom: string;
  };
  expiresAt?: number; // Block height, optional
}

export interface PurchaseConfig {
  propertyId: number;
  tokenId: string;
  buyerAddress?: string; // Optional, defaults to wallet address
}

export interface MarketplaceResult {
  propertyId: number;
  tokenId: string;
  txHash: string;
  action: 'list' | 'delist' | 'purchase';
  details: Record<string, unknown>;
}

/**
 * Query current NFT owner
 */
async function queryNFTOwner(
  client: SigningCosmWasmClient,
  nftAddress: string,
  tokenId: string
): Promise<{ owner: string; approved?: string }> {
  const response = await client.queryContractSmart(nftAddress, {
    owner_of: { token_id: tokenId }
  });
  
  return {
    owner: response.owner,
    approved: response.approvals?.[0]?.spender
  };
}

/**
 * Query NFT metadata and information
 */
async function queryNFTInfo(
  client: SigningCosmWasmClient,
  nftAddress: string,
  tokenId: string
): Promise<{
  tokenUri?: string;
  extension?: Record<string, unknown>;
}> {
  try {
    const response = await client.queryContractSmart(nftAddress, {
      nft_info: { token_id: tokenId }
    });
    
    return {
      tokenUri: response.token_uri,
      extension: response.extension
    };
  } catch (error) {
    console.warn(`Warning: Could not query NFT info for token ${tokenId}:`, error);
    return {};
  }
}

/**
 * Query marketplace listing information
 */
async function queryMarketplaceListing(
  client: SigningCosmWasmClient,
  hubAddress: string,
  propertyId: number,
  tokenId: string
): Promise<{
  isListed: boolean;
  price?: { amount: string; denom: string };
  seller?: string;
  expiresAt?: number;
}> {
  try {
    const response = await client.queryContractSmart(hubAddress, {
      get_marketplace_listing: { 
        property_id: propertyId,
        token_id: tokenId 
      }
    });
    
    if (response.listing) {
      return {
        isListed: true,
        price: response.listing.price,
        seller: response.listing.seller,
        expiresAt: response.listing.expires_at
      };
    }
    
    return { isListed: false };
  } catch (error) {
    return { isListed: false };
  }
}

/**
 * List an NFT on the marketplace
 */
export async function listOnMarketplace(config: ListingConfig): Promise<MarketplaceResult> {
  console.log(`🏪 Listing NFT on marketplace`);
  console.log(`   🎫 Token ID: ${config.tokenId}`);
  console.log(`   💰 Price: ${formatCoin(config.price.amount, config.price.denom)}`);
  if (config.expiresAt) {
    console.log(`   ⏰ Expires at block: ${config.expiresAt}`);
  }

  // Validate prerequisites
  const { hub } = validateDeployedContracts();
  const propertyAddresses = getPropertyAddresses(config.propertyId);
  
  if (!propertyAddresses) {
    throw new Error(`Property ${config.propertyId} not found in address book. Create the property first.`);
  }

  const envConfig = getEnvironmentConfig();
  const wallet = await createWallet(envConfig.mnemonic, envConfig.chain.prefix);
  const senderAddress = await getWalletAddress(wallet);

  const client = await SigningCosmWasmClient.connectWithSigner(
    envConfig.chain.rpc,
    wallet,
    { gasPrice: envConfig.chain.gasPrice }
  );

  // Verify NFT ownership
  console.log('🔍 Verifying NFT ownership...');
  const ownerInfo = await queryNFTOwner(client, propertyAddresses.nftAddress, config.tokenId);
  
  if (ownerInfo.owner !== senderAddress) {
    throw new Error(`Cannot list NFT: Token ${config.tokenId} is owned by ${ownerInfo.owner}, not ${senderAddress}`);
  }
  
  console.log(`   ✅ Confirmed ownership by ${senderAddress}`);

  // Query NFT information
  const nftInfo = await queryNFTInfo(client, propertyAddresses.nftAddress, config.tokenId);
  console.log(`   📄 Token Info: ${nftInfo.tokenUri ? 'Has URI' : 'No URI'}`);

  // Check if already listed
  const existingListing = await queryMarketplaceListing(client, hub, config.propertyId, config.tokenId);
  if (existingListing.isListed) {
    console.warn(`⚠️  Warning: Token ${config.tokenId} is already listed at ${formatCoin(existingListing.price!.amount, existingListing.price!.denom)}`);
    console.log('   Proceeding with new listing (will overwrite existing)...');
  }

  // List on marketplace
  console.log('🚀 Creating marketplace listing...');
  const listMsg = {
    list_on_marketplace: {
      property_id: config.propertyId,
      token_id: config.tokenId,
      price: config.price,
      expires_at: config.expiresAt
    }
  };

  const listResult = await client.execute(
    senderAddress,
    hub,
    listMsg,
    'auto'
  );

  console.log(`✅ NFT listed successfully!`);
  console.log(`📝 Transaction: ${formatTxHash(listResult.transactionHash)}`);

  // Verify listing was created
  console.log('🔍 Verifying marketplace listing...');
  const newListing = await queryMarketplaceListing(client, hub, config.propertyId, config.tokenId);
  
  if (newListing.isListed) {
    console.log(`   ✅ Listing confirmed:`);
    console.log(`      💰 Price: ${formatCoin(newListing.price!.amount, newListing.price!.denom)}`);
    console.log(`      👤 Seller: ${newListing.seller}`);
    if (newListing.expiresAt) {
      console.log(`      ⏰ Expires: Block ${newListing.expiresAt}`);
    }
  } else {
    console.warn(`⚠️  Warning: Could not verify listing creation`);
  }

  // Record transaction
  addTransactionRecord(listResult.transactionHash, 'list_marketplace', {
    propertyId: config.propertyId,
    tokenId: config.tokenId,
    seller: senderAddress,
    price: config.price,
    expiresAt: config.expiresAt
  });

  return {
    propertyId: config.propertyId,
    tokenId: config.tokenId,
    txHash: listResult.transactionHash,
    action: 'list',
    details: {
      seller: senderAddress,
      price: config.price,
      expiresAt: config.expiresAt
    }
  };
}

/**
 * Remove an NFT listing from the marketplace
 */
export async function delistFromMarketplace(propertyId: number, tokenId: string): Promise<MarketplaceResult> {
  console.log(`🏪 Removing NFT from marketplace`);
  console.log(`   🎫 Token ID: ${tokenId}`);

  // Validate prerequisites
  const { hub } = validateDeployedContracts();
  const propertyAddresses = getPropertyAddresses(propertyId);
  
  if (!propertyAddresses) {
    throw new Error(`Property ${propertyId} not found in address book. Create the property first.`);
  }

  const envConfig = getEnvironmentConfig();
  const wallet = await createWallet(envConfig.mnemonic, envConfig.chain.prefix);
  const senderAddress = await getWalletAddress(wallet);

  const client = await SigningCosmWasmClient.connectWithSigner(
    envConfig.chain.rpc,
    wallet,
    { gasPrice: envConfig.chain.gasPrice }
  );

  // Check current listing
  console.log('🔍 Checking current listing...');
  const existingListing = await queryMarketplaceListing(client, hub, propertyId, tokenId);
  
  if (!existingListing.isListed) {
    throw new Error(`Token ${tokenId} is not currently listed on the marketplace`);
  }

  console.log(`   📊 Current listing: ${formatCoin(existingListing.price!.amount, existingListing.price!.denom)} by ${existingListing.seller}`);

  // Verify authorization (owner or seller can delist)
  const ownerInfo = await queryNFTOwner(client, propertyAddresses.nftAddress, tokenId);
  if (ownerInfo.owner !== senderAddress && existingListing.seller !== senderAddress) {
    throw new Error(`Cannot delist: You are not the owner (${ownerInfo.owner}) or seller (${existingListing.seller}) of token ${tokenId}`);
  }

  // Delist from marketplace
  console.log('🚀 Removing marketplace listing...');
  const delistMsg = {
    delist_from_marketplace: {
      property_id: propertyId,
      token_id: tokenId
    }
  };

  const delistResult = await client.execute(
    senderAddress,
    hub,
    delistMsg,
    'auto'
  );

  console.log(`✅ NFT delisted successfully!`);
  console.log(`📝 Transaction: ${formatTxHash(delistResult.transactionHash)}`);

  // Verify delisting
  console.log('🔍 Verifying delisting...');
  const updatedListing = await queryMarketplaceListing(client, hub, propertyId, tokenId);
  
  if (!updatedListing.isListed) {
    console.log(`   ✅ Delisting confirmed: Token is no longer listed`);
  } else {
    console.warn(`⚠️  Warning: Token may still be listed`);
  }

  // Record transaction
  addTransactionRecord(delistResult.transactionHash, 'delist_marketplace', {
    propertyId,
    tokenId,
    delister: senderAddress,
    previousPrice: existingListing.price
  });

  return {
    propertyId,
    tokenId,
    txHash: delistResult.transactionHash,
    action: 'delist',
    details: {
      delister: senderAddress,
      previousPrice: existingListing.price
    }
  };
}

/**
 * Purchase an NFT from the marketplace
 */
export async function purchaseFromMarketplace(config: PurchaseConfig): Promise<MarketplaceResult> {
  console.log(`🛒 Purchasing NFT from marketplace`);
  console.log(`   🎫 Token ID: ${config.tokenId}`);

  // Validate prerequisites
  const { hub } = validateDeployedContracts();
  const propertyAddresses = getPropertyAddresses(config.propertyId);
  
  if (!propertyAddresses) {
    throw new Error(`Property ${config.propertyId} not found in address book. Create the property first.`);
  }

  const envConfig = getEnvironmentConfig();
  const wallet = await createWallet(envConfig.mnemonic, envConfig.chain.prefix);
  const senderAddress = await getWalletAddress(wallet);
  const buyerAddress = config.buyerAddress || senderAddress;

  const client = await SigningCosmWasmClient.connectWithSigner(
    envConfig.chain.rpc,
    wallet,
    { gasPrice: envConfig.chain.gasPrice }
  );

  // Check listing
  console.log('🔍 Checking marketplace listing...');
  const listing = await queryMarketplaceListing(client, hub, config.propertyId, config.tokenId);
  
  if (!listing.isListed) {
    throw new Error(`Token ${config.tokenId} is not listed on the marketplace`);
  }

  console.log(`   💰 Listed Price: ${formatCoin(listing.price!.amount, listing.price!.denom)}`);
  console.log(`   👤 Seller: ${listing.seller}`);
  if (listing.expiresAt) {
    console.log(`   ⏰ Expires: Block ${listing.expiresAt}`);
  }

  // Verify buyer is not the seller
  if (buyerAddress === listing.seller) {
    throw new Error(`Cannot purchase your own listing`);
  }

  // Query current owner to verify listing is still valid
  const ownerInfo = await queryNFTOwner(client, propertyAddresses.nftAddress, config.tokenId);
  if (ownerInfo.owner !== listing.seller) {
    throw new Error(`Listing is invalid: Token owner (${ownerInfo.owner}) does not match seller (${listing.seller})`);
  }

  // Purchase from marketplace
  console.log('🚀 Purchasing NFT...');
  const purchaseMsg = {
    buy_from_marketplace: {
      property_id: config.propertyId,
      token_id: config.tokenId
    }
  };

  const funds = [listing.price!];
  const purchaseResult = await client.execute(
    senderAddress,
    hub,
    purchaseMsg,
    'auto',
    undefined,
    funds
  );

  console.log(`✅ NFT purchased successfully!`);
  console.log(`📝 Transaction: ${formatTxHash(purchaseResult.transactionHash)}`);

  // Verify ownership transfer
  console.log('🔍 Verifying ownership transfer...');
  
  // Wait a moment for the transaction to be processed
  await new Promise(resolve => setTimeout(resolve, 2000));
  
  const newOwnerInfo = await queryNFTOwner(client, propertyAddresses.nftAddress, config.tokenId);
  
  if (newOwnerInfo.owner === buyerAddress) {
    console.log(`   ✅ Ownership transferred to ${buyerAddress}`);
  } else {
    console.warn(`⚠️  Warning: Expected owner ${buyerAddress}, but token is owned by ${newOwnerInfo.owner}`);
  }

  // Verify listing was removed
  const updatedListing = await queryMarketplaceListing(client, hub, config.propertyId, config.tokenId);
  if (!updatedListing.isListed) {
    console.log(`   ✅ Listing removed from marketplace`);
  } else {
    console.warn(`⚠️  Warning: Listing may still exist on marketplace`);
  }

  // Record transaction
  addTransactionRecord(purchaseResult.transactionHash, 'purchase_marketplace', {
    propertyId: config.propertyId,
    tokenId: config.tokenId,
    buyer: buyerAddress,
    seller: listing.seller,
    price: listing.price,
    previousOwner: ownerInfo.owner,
    newOwner: newOwnerInfo.owner
  });

  console.log('\n📋 Purchase Summary:');
  console.log(`   🎫 Token ID: ${config.tokenId}`);
  console.log(`   👤 Buyer: ${buyerAddress}`);
  console.log(`   👤 Seller: ${listing.seller}`);
  console.log(`   💰 Price: ${formatCoin(listing.price!.amount, listing.price!.denom)}`);
  console.log(`   🔄 Ownership: ${ownerInfo.owner} → ${newOwnerInfo.owner}`);

  return {
    propertyId: config.propertyId,
    tokenId: config.tokenId,
    txHash: purchaseResult.transactionHash,
    action: 'purchase',
    details: {
      buyer: buyerAddress,
      seller: listing.seller,
      price: listing.price,
      previousOwner: ownerInfo.owner,
      newOwner: newOwnerInfo.owner
    }
  };
}

/**
 * Main function for CLI usage
 */
async function main(): Promise<void> {
  try {
    const args = process.argv.slice(2);
    
    if (args.length === 0 || args.includes('--help')) {
      console.log('Usage: ts-node marketplace.ts <action> [options]');
      console.log('');
      console.log('Actions:');
      console.log('  list                            List an NFT on marketplace');
      console.log('  delist                          Remove NFT listing from marketplace');
      console.log('  buy                             Purchase NFT from marketplace');
      console.log('');
      console.log('List Options:');
      console.log('  --property-id=1                 Property ID (required)');
      console.log('  --token-id="1_0"                Token ID to list (required)');
      console.log('  --price-amount=1000             Listing price amount (required)');
      console.log('  --price-denom=uusd              Listing price denomination (optional)');
      console.log('  --expires-at=12345              Expiration block height (optional)');
      console.log('');
      console.log('Delist Options:');
      console.log('  --property-id=1                 Property ID (required)');
      console.log('  --token-id="1_0"                Token ID to delist (required)');
      console.log('');
      console.log('Buy Options:');
      console.log('  --property-id=1                 Property ID (required)');
      console.log('  --token-id="1_0"                Token ID to purchase (required)');
      console.log('  --buyer=andr1...                Buyer address (optional, defaults to wallet)');
      console.log('');
      console.log('Examples:');
      console.log('  ts-node marketplace.ts list --property-id=1 --token-id="1_0" --price-amount=500000');
      console.log('  ts-node marketplace.ts delist --property-id=1 --token-id="1_0"');
      console.log('  ts-node marketplace.ts buy --property-id=1 --token-id="1_0"');
      return;
    }

    const action = args[0];
    if (!['list', 'delist', 'buy'].includes(action)) {
      console.error('❌ Invalid action. Use: list, delist, or buy');
      process.exit(1);
    }

    // Parse command line arguments
    const getArg = (name: string): string | undefined => {
      const arg = args.find((a: string) => a.startsWith(`--${name}=`));
      return arg?.split('=')[1];
    };

    const propertyId = parseInt(getArg('property-id') || '0');
    const tokenId = getArg('token-id') || '';

    if (propertyId <= 0 || !tokenId) {
      console.error('❌ Missing required arguments:');
      if (propertyId <= 0) console.error('   property-id must be greater than 0');
      if (!tokenId) console.error('   token-id is required');
      console.error('\nUse --help for usage information');
      process.exit(1);
    }

    console.log('🚀 TokenEstate Marketplace\n');

    let result: MarketplaceResult;

    switch (action) {
      case 'list':
        const priceAmount = getArg('price-amount') || '0';
        const priceDenom = getArg('price-denom') || 'uusd';
        const expiresAt = getArg('expires-at') ? parseInt(getArg('expires-at')!) : undefined;

        if (priceAmount === '0') {
          console.error('❌ price-amount is required for listing');
          process.exit(1);
        }

        const listConfig: ListingConfig = {
          propertyId,
          tokenId,
          price: { amount: priceAmount, denom: priceDenom },
          expiresAt
        };

        result = await listOnMarketplace(listConfig);
        break;

      case 'delist':
        result = await delistFromMarketplace(propertyId, tokenId);
        break;

      case 'buy':
        const buyerAddress = getArg('buyer');
        const purchaseConfig: PurchaseConfig = {
          propertyId,
          tokenId,
          buyerAddress
        };

        result = await purchaseFromMarketplace(purchaseConfig);
        break;

      default:
        throw new Error(`Unknown action: ${action}`);
    }

    console.log(`\n✅ Marketplace ${result.action} completed successfully!`);
    console.log(`🎉 Token ${result.tokenId} ${result.action} operation completed!`);
    
  } catch (error) {
    console.error('❌ Marketplace operation failed:', error);
    process.exit(1);
  }
}

// Run if this script is executed directly
if (require.main === module) {
  main();
}

export default { 
  listOnMarketplace, 
  delistFromMarketplace, 
  purchaseFromMarketplace 
};
