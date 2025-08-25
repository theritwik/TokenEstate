import { SigningCosmWasmClient } from '@cosmjs/cosmwasm-stargate';
import { readFileSync, writeFileSync, existsSync } from 'fs';
import * as path from 'path';
import { 
  getEnvironmentConfig, 
  createWallet, 
  getWalletAddress, 
  displayConfig,
  ContractAddresses 
} from './env';
import { updateAddressesFile, loadAddressesFile } from './utils';

interface DeploymentResult {
  hubCodeId: number;
  distributorCodeId: number;
  hubAddress: string;
  distributorAddress: string;
  txHashes: string[];
}

interface DeploymentOptions {
  dryRun: boolean;
  wasmDir: string;
}

/**
 * Upload WASM bytecode and get code ID
 */
async function uploadWasm(
  client: SigningCosmWasmClient,
  senderAddress: string,
  wasmPath: string,
  dryRun: boolean = false
): Promise<{ codeId: number; txHash: string }> {
  console.log(`📦 Uploading WASM: ${path.basename(wasmPath)}`);
  
  if (dryRun) {
    console.log(`  🔍 DRY RUN: Would upload ${wasmPath}`);
    return { codeId: 999, txHash: 'dry-run-tx-hash' };
  }

  if (!existsSync(wasmPath)) {
    throw new Error(`WASM file not found: ${wasmPath}`);
  }

  const wasmCode = readFileSync(wasmPath);
  const uploadResult = await client.upload(senderAddress, wasmCode, 'auto');
  
  console.log(`  ✅ Code ID: ${uploadResult.codeId}`);
  console.log(`  📝 Tx Hash: ${uploadResult.transactionHash}`);
  
  return {
    codeId: uploadResult.codeId,
    txHash: uploadResult.transactionHash
  };
}

/**
 * Instantiate a contract
 */
async function instantiateContract(
  client: SigningCosmWasmClient,
  senderAddress: string,
  codeId: number,
  instantiateMsg: Record<string, unknown>,
  label: string,
  admin?: string,
  dryRun: boolean = false
): Promise<{ contractAddress: string; txHash: string }> {
  console.log(`🚀 Instantiating: ${label}`);
  
  if (dryRun) {
    console.log(`  🔍 DRY RUN: Would instantiate code ${codeId} with label "${label}"`);
    console.log(`  📋 Message: ${JSON.stringify(instantiateMsg, null, 2)}`);
    return { contractAddress: 'andr1dry-run-address', txHash: 'dry-run-tx-hash' };
  }

  const instantiateResult = await client.instantiate(
    senderAddress,
    codeId,
    instantiateMsg,
    label,
    'auto',
    admin ? { admin } : undefined
  );
  
  console.log(`  ✅ Contract: ${instantiateResult.contractAddress}`);
  console.log(`  📝 Tx Hash: ${instantiateResult.transactionHash}`);
  
  return {
    contractAddress: instantiateResult.contractAddress,
    txHash: instantiateResult.transactionHash
  };
}

/**
 * Deploy contracts hub and rent distributor
 */
async function deployContracts(options: DeploymentOptions): Promise<DeploymentResult> {
  const config = getEnvironmentConfig();
  displayConfig(config);

  const wallet = await createWallet(config.mnemonic, config.chain.prefix);
  const senderAddress = await getWalletAddress(wallet);
  
  console.log(`👤 Deployer Address: ${senderAddress}\n`);

  let client: SigningCosmWasmClient;
  
  if (options.dryRun) {
    console.log('🔍 DRY RUN MODE - No actual transactions will be sent\n');
    // Create a mock client for dry run
    client = {} as SigningCosmWasmClient;
  } else {
    client = await SigningCosmWasmClient.connectWithSigner(
      config.chain.rpc,
      wallet,
      {
        gasPrice: config.chain.gasPrice,
      }
    );
  }

  const txHashes: string[] = [];

  // Upload contracts-hub WASM
  const hubWasmPath = path.join(options.wasmDir, 'contracts_hub.wasm');
  const hubUploadResult = await uploadWasm(client, senderAddress, hubWasmPath, options.dryRun);
  txHashes.push(hubUploadResult.txHash);

  // Upload contracts-rent-distributor WASM
  const distributorWasmPath = path.join(options.wasmDir, 'contracts_rent_distributor.wasm');
  const distributorUploadResult = await uploadWasm(client, senderAddress, distributorWasmPath, options.dryRun);
  txHashes.push(distributorUploadResult.txHash);

  // Instantiate hub contract
  const hubInstantiateMsg = {
    admin: senderAddress,
    modules: {
      cw721_code_id: config.adoCodeIds.cw721,
      splitter_code_id: config.adoCodeIds.splitter,
      marketplace_code_id: config.adoCodeIds.marketplace,
      vesting_code_id: config.adoCodeIds.vesting,
      kernel_address: config.addresses.kernel || senderAddress
    }
  };

  const hubInstantiateResult = await instantiateContract(
    client,
    senderAddress,
    hubUploadResult.codeId,
    hubInstantiateMsg,
    'TokenEstate Hub',
    senderAddress,
    options.dryRun
  );
  txHashes.push(hubInstantiateResult.txHash);

  // Instantiate rent distributor contract
  const distributorInstantiateMsg = {
    admin: senderAddress,
    hub_address: hubInstantiateResult.contractAddress
  };

  const distributorInstantiateResult = await instantiateContract(
    client,
    senderAddress,
    distributorUploadResult.codeId,
    distributorInstantiateMsg,
    'TokenEstate Rent Distributor',
    senderAddress,
    options.dryRun
  );
  txHashes.push(distributorInstantiateResult.txHash);

  return {
    hubCodeId: hubUploadResult.codeId,
    distributorCodeId: distributorUploadResult.codeId,
    hubAddress: hubInstantiateResult.contractAddress,
    distributorAddress: distributorInstantiateResult.contractAddress,
    txHashes
  };
}

/**
 * Save deployment results to environment files
 */
async function saveDeploymentResults(result: DeploymentResult, dryRun: boolean): Promise<void> {
  if (dryRun) {
    console.log('\n🔍 DRY RUN: Would save the following to .env.local:');
    console.log(`HUB_CODE_ID=${result.hubCodeId}`);
    console.log(`DISTRIBUTOR_CODE_ID=${result.distributorCodeId}`);
    console.log(`HUB_ADDRESS=${result.hubAddress}`);
    console.log(`DISTRIBUTOR_ADDRESS=${result.distributorAddress}`);
    return;
  }

  // Update .env.local file
  const envLocalPath = '.env.local';
  let envContent = '';
  
  if (existsSync(envLocalPath)) {
    envContent = readFileSync(envLocalPath, 'utf8');
  }

  const updates = [
    `HUB_CODE_ID=${result.hubCodeId}`,
    `DISTRIBUTOR_CODE_ID=${result.distributorCodeId}`,
    `HUB_ADDRESS=${result.hubAddress}`,
    `DISTRIBUTOR_ADDRESS=${result.distributorAddress}`
  ];

  for (const update of updates) {
    const [key, value] = update.split('=');
    const regex = new RegExp(`^${key}=.*$`, 'm');
    if (regex.test(envContent)) {
      envContent = envContent.replace(regex, update);
    } else {
      envContent += `\n${update}`;
    }
  }

  writeFileSync(envLocalPath, envContent.trim() + '\n');
  console.log(`💾 Updated ${envLocalPath}`);

  // Update addresses.json
  const addresses: ContractAddresses = loadAddressesFile();
  addresses.hub = result.hubAddress;
  addresses.distributor = result.distributorAddress;
  addresses[`hub_code_${result.hubCodeId}`] = result.hubAddress;
  addresses[`distributor_code_${result.distributorCodeId}`] = result.distributorAddress;
  
  updateAddressesFile(addresses);
  console.log('💾 Updated addresses.json');
}

/**
 * Main deployment function
 */
async function main(): Promise<void> {
  try {
    const args = process.argv.slice(2);
    const dryRun = args.includes('dry-run');
    const wasmDir = args.find(arg => arg.startsWith('--wasm-dir='))?.split('=')[1] || '../target/wasm32-unknown-unknown/release';

    console.log('🚀 TokenEstate Contract Deployment\n');

    const result = await deployContracts({
      dryRun,
      wasmDir
    });

    console.log('\n📋 Deployment Summary:');
    console.log(`  Hub Code ID: ${result.hubCodeId}`);
    console.log(`  Hub Address: ${result.hubAddress}`);
    console.log(`  Distributor Code ID: ${result.distributorCodeId}`);
    console.log(`  Distributor Address: ${result.distributorAddress}`);
    console.log(`  Total Transactions: ${result.txHashes.length}`);
    
    if (!dryRun) {
      console.log('\n📝 Transaction Hashes:');
      result.txHashes.forEach((hash, index) => {
        console.log(`  ${index + 1}. ${hash}`);
      });
    }

    await saveDeploymentResults(result, dryRun);

    console.log('\n✅ Deployment completed successfully!');
    
  } catch (error) {
    console.error('❌ Deployment failed:', error);
    process.exit(1);
  }
}

// Run deployment if this script is executed directly
if (require.main === module) {
  main();
}

export { deployContracts, DeploymentResult, DeploymentOptions };
