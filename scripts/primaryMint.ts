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

export interface MintConfig {
  propertyId: number;
  quantity: number;
  buyerAddress?: string; // Optional, defaults to wallet address
}

export interface MintResult {
  propertyId: number;
  quantity: number;
  tokenIds: string[];
  totalCost: {
    amount: string;
    denom: string;
  };
  txHash: string;
  nftBalances: {
    beforeMint: number;
    afterMint: number;
  };
}

/**
 * Query NFT balance for an address
 */
async function queryNFTBalance(
  client: SigningCosmWasmClient,
  nftAddress: string,
  ownerAddress: string
): Promise<number> {
  try {
    const response = await client.queryContractSmart(nftAddress, {
      tokens: {
        owner: ownerAddress,
        limit: 1000 // Reasonable limit for counting
      }
    });
    return response.tokens ? response.tokens.length : 0;
  } catch (error) {
    console.warn(`Warning: Could not query NFT balance: ${error}`);
    return 0;
  }
}

/**
 * Query property details to get pricing information
 */
async function queryPropertyDetails(
  client: SigningCosmWasmClient,
  hubAddress: string,
  propertyId: number
): Promise<{
  pricePerShare: { amount: string; denom: string };
  totalShares: number;
  mintedShares: number;
  isActive: boolean;
  name: string;
}> {
  const response = await client.queryContractSmart(hubAddress, {
    get_property: { property_id: propertyId }
  });
  
  if (!response.property) {
    throw new Error(`Property ${propertyId} not found`);
  }

  return {
    pricePerShare: response.property.price_per_share,
    totalShares: response.property.total_shares,
    mintedShares: response.property.minted_shares,
    isActive: response.property.is_active,
    name: response.property.name
  };
}

/**
 * Calculate total cost for minting shares
 */
function calculateTotalCost(
  pricePerShare: { amount: string; denom: string },
  quantity: number
): { amount: string; denom: string } {
  const totalAmount = BigInt(pricePerShare.amount) * BigInt(quantity);
  return {
    amount: totalAmount.toString(),
    denom: pricePerShare.denom
  };
}

/**
 * Mint primary shares for a property
 */
export async function mintPrimaryShares(config: MintConfig): Promise<MintResult> {
  console.log(`🪙 Minting ${config.quantity} shares for property ${config.propertyId}`);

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

  // Query property details
  console.log('📋 Querying property details...');
  const propertyDetails = await queryPropertyDetails(client, hub, config.propertyId);
  
  console.log(`   🏠 Property: ${propertyDetails.name}`);
  console.log(`   💰 Price per Share: ${formatCoin(propertyDetails.pricePerShare.amount, propertyDetails.pricePerShare.denom)}`);
  console.log(`   📊 Available Shares: ${propertyDetails.totalShares - propertyDetails.mintedShares}/${propertyDetails.totalShares}`);

  if (!propertyDetails.isActive) {
    throw new Error(`Property ${config.propertyId} is not active`);
  }

  if (propertyDetails.mintedShares + config.quantity > propertyDetails.totalShares) {
    throw new Error(
      `Not enough shares available. Requested: ${config.quantity}, Available: ${propertyDetails.totalShares - propertyDetails.mintedShares}`
    );
  }

  // Calculate total cost
  const totalCost = calculateTotalCost(propertyDetails.pricePerShare, config.quantity);
  console.log(`   💸 Total Cost: ${formatCoin(totalCost.amount, totalCost.denom)}`);

  // Query current NFT balance
  console.log('🔍 Checking current NFT balance...');
  const balanceBeforeMint = await queryNFTBalance(client, propertyAddresses.nftAddress, buyerAddress);
  console.log(`   📊 Current Balance: ${balanceBeforeMint} NFTs`);

  // Execute mint transaction
  console.log('🚀 Executing mint transaction...');
  const mintMsg = {
    mint_primary: {
      property_id: config.propertyId,
      quantity: config.quantity
    }
  };

  const funds = [totalCost];
  const mintResult = await client.execute(
    senderAddress,
    hub,
    mintMsg,
    'auto',
    undefined,
    funds
  );

  console.log(`✅ Mint successful!`);
  console.log(`📝 Transaction: ${formatTxHash(mintResult.transactionHash)}`);

  // Verify NFT balance after mint
  console.log('🔍 Verifying NFT balance after mint...');
  
  // Wait a moment for the transaction to be processed
  await new Promise(resolve => setTimeout(resolve, 2000));
  
  const balanceAfterMint = await queryNFTBalance(client, propertyAddresses.nftAddress, buyerAddress);
  console.log(`   📊 New Balance: ${balanceAfterMint} NFTs`);
  
  const actualMinted = balanceAfterMint - balanceBeforeMint;
  if (actualMinted !== config.quantity) {
    console.warn(`⚠️  Warning: Expected ${config.quantity} new NFTs, but balance increased by ${actualMinted}`);
  } else {
    console.log(`✅ Balance verification successful: +${actualMinted} NFTs`);
  }

  // Generate token IDs (based on the pattern used in the contract)
  const tokenIds: string[] = [];
  const baseTokenId = propertyDetails.mintedShares;
  for (let i = 0; i < config.quantity; i++) {
    tokenIds.push(`${config.propertyId}_${baseTokenId + i}`);
  }

  // Record transaction
  addTransactionRecord(mintResult.transactionHash, 'mint_primary', {
    propertyId: config.propertyId,
    propertyName: propertyDetails.name,
    quantity: config.quantity,
    buyer: buyerAddress,
    totalCost: totalCost,
    tokenIds: tokenIds
  });

  console.log('\n📋 Mint Summary:');
  console.log(`   🏠 Property: ${propertyDetails.name} (ID: ${config.propertyId})`);
  console.log(`   👤 Buyer: ${buyerAddress}`);
  console.log(`   🪙 Shares Minted: ${config.quantity}`);
  console.log(`   💰 Total Cost: ${formatCoin(totalCost.amount, totalCost.denom)}`);
  console.log(`   🎫 Token IDs: ${tokenIds.join(', ')}`);
  console.log(`   📊 NFT Balance: ${balanceBeforeMint} → ${balanceAfterMint}`);

  return {
    propertyId: config.propertyId,
    quantity: config.quantity,
    tokenIds,
    totalCost,
    txHash: mintResult.transactionHash,
    nftBalances: {
      beforeMint: balanceBeforeMint,
      afterMint: balanceAfterMint
    }
  };
}

/**
 * Query and display detailed NFT information
 */
async function displayNFTDetails(
  client: SigningCosmWasmClient,
  nftAddress: string,
  ownerAddress: string
): Promise<void> {
  try {
    console.log('🔍 Querying detailed NFT information...');
    
    const tokensResponse = await client.queryContractSmart(nftAddress, {
      tokens: {
        owner: ownerAddress,
        limit: 50
      }
    });

    if (tokensResponse.tokens && tokensResponse.tokens.length > 0) {
      console.log(`   📄 NFTs owned by ${ownerAddress}:`);
      
      for (const tokenId of tokensResponse.tokens.slice(0, 10)) { // Show first 10
        try {
          const tokenInfo = await client.queryContractSmart(nftAddress, {
            nft_info: { token_id: tokenId }
          });
          
          console.log(`     🎫 Token ID: ${tokenId}`);
          if (tokenInfo.extension) {
            console.log(`        📝 Extension: ${JSON.stringify(tokenInfo.extension)}`);
          }
        } catch (error) {
          console.log(`     🎫 Token ID: ${tokenId} (details unavailable)`);
        }
      }
      
      if (tokensResponse.tokens.length > 10) {
        console.log(`     ... and ${tokensResponse.tokens.length - 10} more`);
      }
    }
  } catch (error) {
    console.warn('Warning: Could not retrieve detailed NFT information:', error);
  }
}

/**
 * Main function for CLI usage
 */
async function main(): Promise<void> {
  try {
    const args = process.argv.slice(2);
    
    if (args.length === 0 || args.includes('--help')) {
      console.log('Usage: ts-node primaryMint.ts [options]');
      console.log('');
      console.log('Options:');
      console.log('  --property-id=1                 Property ID to mint shares for (required)');
      console.log('  --quantity=10                   Number of shares to mint (required)');
      console.log('  --buyer=andr1...                Buyer address (optional, defaults to wallet)');
      console.log('  --details                       Show detailed NFT information after mint');
      console.log('');
      console.log('Example:');
      console.log('  ts-node primaryMint.ts --property-id=1 --quantity=10');
      console.log('  ts-node primaryMint.ts --property-id=1 --quantity=5 --buyer=andr1buyer... --details');
      return;
    }

    // Parse command line arguments
    const getArg = (name: string): string | undefined => {
      const arg = args.find((a: string) => a.startsWith(`--${name}=`));
      return arg?.split('=')[1];
    };

    const propertyId = parseInt(getArg('property-id') || '0');
    const quantity = parseInt(getArg('quantity') || '0');
    const buyerAddress = getArg('buyer');
    const showDetails = args.includes('--details');

    if (propertyId <= 0 || quantity <= 0) {
      console.error('❌ Invalid arguments:');
      if (propertyId <= 0) console.error('   property-id must be greater than 0');
      if (quantity <= 0) console.error('   quantity must be greater than 0');
      console.error('\nUse --help for usage information');
      process.exit(1);
    }

    const config: MintConfig = {
      propertyId,
      quantity,
      buyerAddress
    };

    console.log('🚀 TokenEstate Primary Mint\n');
    
    const result = await mintPrimaryShares(config);
    
    if (showDetails) {
      const propertyAddresses = getPropertyAddresses(propertyId);
      if (propertyAddresses) {
        const envConfig = getEnvironmentConfig();
        const wallet = await createWallet(envConfig.mnemonic, envConfig.chain.prefix);
        const client = await SigningCosmWasmClient.connectWithSigner(
          envConfig.chain.rpc,
          wallet,
          { gasPrice: envConfig.chain.gasPrice }
        );
        
        await displayNFTDetails(
          client, 
          propertyAddresses.nftAddress, 
          buyerAddress || await getWalletAddress(wallet)
        );
      }
    }
    
    console.log('\n✅ Primary mint completed successfully!');
    console.log(`🎉 Successfully minted ${result.quantity} shares of property ${result.propertyId}!`);
    
  } catch (error) {
    console.error('❌ Primary mint failed:', error);
    process.exit(1);
  }
}

// Run if this script is executed directly
if (require.main === module) {
  main();
}

export default { mintPrimaryShares };
