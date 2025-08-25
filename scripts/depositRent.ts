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

export interface RentDepositConfig {
  propertyId: number;
  amount: string;
  denom: string;
  depositorAddress?: string; // Optional, defaults to wallet address
}

export interface RentDepositResult {
  propertyId: number;
  depositAmount: {
    amount: string;
    denom: string;
  };
  distributionAmount: {
    amount: string;
    denom: string;
  };
  depositTxHash: string;
  distributionTxHash?: string;
  totalRentCollected: {
    amount: string;
    denom: string;
  };
  shareholderCount: number;
}

/**
 * Query property rent information
 */
async function queryPropertyRentInfo(
  client: SigningCosmWasmClient,
  hubAddress: string,
  propertyId: number
): Promise<{
  name: string;
  totalShares: number;
  mintedShares: number;
  totalRentCollected: { amount: string; denom: string };
  manager: string;
  isActive: boolean;
}> {
  const response = await client.queryContractSmart(hubAddress, {
    get_property: { property_id: propertyId }
  });
  
  if (!response.property) {
    throw new Error(`Property ${propertyId} not found`);
  }

  return {
    name: response.property.name,
    totalShares: response.property.total_shares,
    mintedShares: response.property.minted_shares,
    totalRentCollected: response.property.total_rent_collected,
    manager: response.property.manager,
    isActive: response.property.is_active
  };
}

/**
 * Query distributor configuration and status
 */
async function queryDistributorInfo(
  client: SigningCosmWasmClient,
  distributorAddress: string,
  propertyId: number
): Promise<{
  distributorAddress: string;
  isConfigured: boolean;
  lastDistribution?: string;
  totalDistributed?: { amount: string; denom: string };
}> {
  try {
    const response = await client.queryContractSmart(distributorAddress, {
      get_property_config: { property_id: propertyId }
    });
    
    return {
      distributorAddress,
      isConfigured: true,
      lastDistribution: response.last_distribution,
      totalDistributed: response.total_distributed
    };
  } catch (error) {
    // Property might not be configured in distributor yet
    return {
      distributorAddress,
      isConfigured: false
    };
  }
}

/**
 * Estimate distribution amounts based on current shareholdings
 */
async function estimateDistribution(
  client: SigningCosmWasmClient,
  nftAddress: string,
  amount: string,
  totalShares: number,
  mintedShares: number
): Promise<{
  estimatedShareholderCount: number;
  amountPerShare: string;
  dustAmount: string;
}> {
  try {
    // Query all token holders (simplified - in production, this would use pagination)
    const allTokensResponse = await client.queryContractSmart(nftAddress, {
      all_tokens: { limit: mintedShares }
    });
    
    // Count unique owners
    const uniqueOwners = new Set();
    if (allTokensResponse.tokens) {
      for (const tokenId of allTokensResponse.tokens) {
        try {
          const ownerResponse = await client.queryContractSmart(nftAddress, {
            owner_of: { token_id: tokenId }
          });
          uniqueOwners.add(ownerResponse.owner);
        } catch (error) {
          // Skip tokens that can't be queried
        }
      }
    }

    const totalAmount = BigInt(amount);
    const amountPerShare = totalAmount / BigInt(mintedShares);
    const dustAmount = totalAmount % BigInt(mintedShares);

    return {
      estimatedShareholderCount: uniqueOwners.size,
      amountPerShare: amountPerShare.toString(),
      dustAmount: dustAmount.toString()
    };
  } catch (error) {
    console.warn('Warning: Could not estimate distribution details:', error);
    return {
      estimatedShareholderCount: 0,
      amountPerShare: '0',
      dustAmount: '0'
    };
  }
}

/**
 * Deposit rent for a property and trigger distribution
 */
export async function depositRent(config: RentDepositConfig): Promise<RentDepositResult> {
  console.log(`💰 Depositing rent for property ${config.propertyId}`);
  console.log(`   💸 Amount: ${formatCoin(config.amount, config.denom)}`);

  // Validate prerequisites
  const { hub, distributor } = validateDeployedContracts();
  const propertyAddresses = getPropertyAddresses(config.propertyId);
  
  if (!propertyAddresses) {
    throw new Error(`Property ${config.propertyId} not found in address book. Create the property first.`);
  }

  const envConfig = getEnvironmentConfig();
  const wallet = await createWallet(envConfig.mnemonic, envConfig.chain.prefix);
  const senderAddress = await getWalletAddress(wallet);
  const depositorAddress = config.depositorAddress || senderAddress;

  const client = await SigningCosmWasmClient.connectWithSigner(
    envConfig.chain.rpc,
    wallet,
    { gasPrice: envConfig.chain.gasPrice }
  );

  // Query property information
  console.log('📋 Querying property information...');
  const propertyInfo = await queryPropertyRentInfo(client, hub, config.propertyId);
  
  console.log(`   🏠 Property: ${propertyInfo.name}`);
  console.log(`   📊 Minted Shares: ${propertyInfo.mintedShares}/${propertyInfo.totalShares}`);
  console.log(`   💰 Previous Rent: ${formatCoin(propertyInfo.totalRentCollected.amount, propertyInfo.totalRentCollected.denom)}`);
  console.log(`   👤 Manager: ${propertyInfo.manager}`);

  if (!propertyInfo.isActive) {
    throw new Error(`Property ${config.propertyId} is not active`);
  }

  if (propertyInfo.mintedShares === 0) {
    throw new Error(`Property ${config.propertyId} has no minted shares to distribute rent to`);
  }

  // Check authorization (admin or property manager can deposit rent)
  if (depositorAddress !== propertyInfo.manager && depositorAddress !== senderAddress) {
    console.warn(`⚠️  Warning: Depositor ${depositorAddress} is not the property manager. Continuing anyway...`);
  }

  // Query distributor status
  console.log('📋 Checking rent distributor status...');
  const distributorInfo = await queryDistributorInfo(client, distributor, config.propertyId);
  console.log(`   🔧 Distributor: ${distributorInfo.isConfigured ? 'Configured' : 'Not configured'}`);

  // Estimate distribution
  console.log('🔍 Estimating distribution...');
  const distribution = await estimateDistribution(
    client,
    propertyAddresses.nftAddress,
    config.amount,
    propertyInfo.totalShares,
    propertyInfo.mintedShares
  );
  
  console.log(`   👥 Estimated Shareholders: ${distribution.estimatedShareholderCount}`);
  console.log(`   💰 Amount per Share: ${formatCoin(distribution.amountPerShare, config.denom)}`);
  if (BigInt(distribution.dustAmount) > 0) {
    console.log(`   🪙 Dust Amount: ${formatCoin(distribution.dustAmount, config.denom)}`);
  }

  // Deposit rent to hub
  console.log('🚀 Depositing rent to hub...');
  const depositMsg = {
    deposit_rent: {
      property_id: config.propertyId
    }
  };

  const funds = [{ amount: config.amount, denom: config.denom }];
  const depositResult = await client.execute(
    senderAddress,
    hub,
    depositMsg,
    'auto',
    undefined,
    funds
  );

  console.log(`✅ Rent deposited successfully!`);
  console.log(`📝 Deposit Transaction: ${formatTxHash(depositResult.transactionHash)}`);

  // Trigger distribution
  console.log('🔄 Triggering rent distribution...');
  const distributeMsg = {
    distribute_rent: {
      property_id: config.propertyId
    }
  };

  let distributionTxHash: string | undefined;
  try {
    const distributeResult = await client.execute(
      senderAddress,
      hub,
      distributeMsg,
      'auto'
    );

    distributionTxHash = distributeResult.transactionHash;
    console.log(`✅ Distribution triggered successfully!`);
    console.log(`📝 Distribution Transaction: ${formatTxHash(distributeResult.transactionHash)}`);
  } catch (error) {
    console.warn(`⚠️  Warning: Could not trigger automatic distribution: ${error}`);
    console.log('💡 You may need to call distribute manually later');
  }

  // Query updated property information
  console.log('🔍 Verifying updated rent total...');
  const updatedPropertyInfo = await queryPropertyRentInfo(client, hub, config.propertyId);
  
  const newRentTotal = BigInt(updatedPropertyInfo.totalRentCollected.amount);
  const previousRentTotal = BigInt(propertyInfo.totalRentCollected.amount);
  const actualDeposit = newRentTotal - previousRentTotal;

  console.log(`   💰 New Total Rent: ${formatCoin(updatedPropertyInfo.totalRentCollected.amount, updatedPropertyInfo.totalRentCollected.denom)}`);
  console.log(`   ➕ Actual Deposit: ${formatCoin(actualDeposit.toString(), config.denom)}`);

  if (actualDeposit.toString() !== config.amount) {
    console.warn(`⚠️  Warning: Expected deposit ${config.amount}, but total increased by ${actualDeposit}`);
  }

  // Record transactions
  addTransactionRecord(depositResult.transactionHash, 'deposit_rent', {
    propertyId: config.propertyId,
    propertyName: propertyInfo.name,
    depositor: depositorAddress,
    amount: config.amount,
    denom: config.denom,
    totalRentAfter: updatedPropertyInfo.totalRentCollected
  });

  if (distributionTxHash) {
    addTransactionRecord(distributionTxHash, 'distribute_rent', {
      propertyId: config.propertyId,
      propertyName: propertyInfo.name,
      distributedAmount: config.amount,
      shareholderCount: distribution.estimatedShareholderCount,
      amountPerShare: distribution.amountPerShare
    });
  }

  console.log('\n📋 Rent Deposit Summary:');
  console.log(`   🏠 Property: ${propertyInfo.name} (ID: ${config.propertyId})`);
  console.log(`   👤 Depositor: ${depositorAddress}`);
  console.log(`   💰 Deposited: ${formatCoin(config.amount, config.denom)}`);
  console.log(`   📊 Total Rent Collected: ${formatCoin(updatedPropertyInfo.totalRentCollected.amount, updatedPropertyInfo.totalRentCollected.denom)}`);
  console.log(`   👥 Shareholders: ${distribution.estimatedShareholderCount}`);
  console.log(`   💸 Distribution: ${distributionTxHash ? 'Triggered' : 'Pending'}`);

  return {
    propertyId: config.propertyId,
    depositAmount: { amount: config.amount, denom: config.denom },
    distributionAmount: { amount: config.amount, denom: config.denom },
    depositTxHash: depositResult.transactionHash,
    distributionTxHash,
    totalRentCollected: updatedPropertyInfo.totalRentCollected,
    shareholderCount: distribution.estimatedShareholderCount
  };
}

/**
 * Main function for CLI usage
 */
async function main(): Promise<void> {
  try {
    const args = process.argv.slice(2);
    
    if (args.length === 0 || args.includes('--help')) {
      console.log('Usage: ts-node depositRent.ts [options]');
      console.log('');
      console.log('Options:');
      console.log('  --property-id=1                 Property ID to deposit rent for (required)');
      console.log('  --amount=1000                   Rent amount to deposit (required)');
      console.log('  --denom=uusd                    Token denomination (optional, default: uusd)');
      console.log('  --depositor=andr1...            Depositor address (optional, defaults to wallet)');
      console.log('');
      console.log('Example:');
      console.log('  ts-node depositRent.ts --property-id=1 --amount=1000000 --denom=uusd');
      console.log('  ts-node depositRent.ts --property-id=1 --amount=500000 --depositor=andr1manager...');
      return;
    }

    // Parse command line arguments
    const getArg = (name: string): string | undefined => {
      const arg = args.find((a: string) => a.startsWith(`--${name}=`));
      return arg?.split('=')[1];
    };

    const propertyId = parseInt(getArg('property-id') || '0');
    const amount = getArg('amount') || '0';
    const denom = getArg('denom') || 'uusd';
    const depositorAddress = getArg('depositor');

    if (propertyId <= 0 || amount === '0') {
      console.error('❌ Invalid arguments:');
      if (propertyId <= 0) console.error('   property-id must be greater than 0');
      if (amount === '0') console.error('   amount must be greater than 0');
      console.error('\nUse --help for usage information');
      process.exit(1);
    }

    const config: RentDepositConfig = {
      propertyId,
      amount,
      denom,
      depositorAddress
    };

    console.log('🚀 TokenEstate Rent Deposit\n');
    
    const result = await depositRent(config);
    
    console.log('\n✅ Rent deposit completed successfully!');
    console.log(`🎉 Successfully deposited ${formatCoin(result.depositAmount.amount, result.depositAmount.denom)} for property ${result.propertyId}!`);
    
    if (result.distributionTxHash) {
      console.log(`💸 Rent distribution was automatically triggered to ${result.shareholderCount} shareholders!`);
    } else {
      console.log(`💡 Remember to trigger distribution manually when ready.`);
    }
    
  } catch (error) {
    console.error('❌ Rent deposit failed:', error);
    process.exit(1);
  }
}

// Run if this script is executed directly
if (require.main === module) {
  main();
}

export default { depositRent };
