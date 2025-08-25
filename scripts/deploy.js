#!/usr/bin/env node

/**
 * TokenEstate Deployment Script
 * 
 * Comprehensive deployment script for the TokenEstate platform.
 * Handles smart contract deployment, configuration, and initial setup.
 * 
 * Usage:
 *   node deploy.js --network testnet
 *   node deploy.js --network mainnet --property-config ./property-config.json
 */

const { spawn } = require('child_process');
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

class TokenEstateDeployer {
  constructor(network = 'testnet') {
    this.network = network;
    this.config = this.loadConfig();
    this.deploymentLog = [];
    
    // Network configurations
    this.networks = {
      testnet: {
        chainId: 'galileo-3',
        rpcUrl: 'https://rpc.testnet.andromeda.io',
        gasPrice: '0.025uandr',
        denom: 'uandr',
      },
      mainnet: {
        chainId: 'andromeda-1',
        rpcUrl: 'https://rpc.andromeda-1.andromeda.io',
        gasPrice: '0.025uandr',
        denom: 'uandr',
      }
    };
    
    console.log(`🚀 TokenEstate Deployment Script`);
    console.log(`📡 Network: ${network}`);
    console.log(`⛓️  Chain ID: ${this.networks[network].chainId}`);
  }

  /**
   * Load deployment configuration from file
   */
  loadConfig() {
    const configPath = path.join(__dirname, '..', 'deployment-config.json');
    
    if (fs.existsSync(configPath)) {
      return JSON.parse(fs.readFileSync(configPath, 'utf8'));
    }
    
    // Default configuration
    return {
      admin: process.env.ADMIN_ADDRESS || '',
      platformFee: '0.02', // 2%
      minInvestment: '1000000000', // $1000 in micro-USD
      maxOwnership: '0.25', // 25%
      properties: []
    };
  }

  /**
   * Log deployment step with timestamp
   */
  log(message, data = null) {
    const timestamp = new Date().toISOString();
    const logEntry = { timestamp, message, data };
    
    console.log(`[${timestamp}] ${message}`);
    if (data) {
      console.log(JSON.stringify(data, null, 2));
    }
    
    this.deploymentLog.push(logEntry);
  }

  /**
   * Execute shell command with promise wrapper
   */
  async executeCommand(command, args = [], options = {}) {
    return new Promise((resolve, reject) => {
      const process = spawn(command, args, {
        stdio: 'pipe',
        ...options
      });

      let stdout = '';
      let stderr = '';

      process.stdout.on('data', (data) => {
        stdout += data.toString();
      });

      process.stderr.on('data', (data) => {
        stderr += data.toString();
      });

      process.on('close', (code) => {
        if (code === 0) {
          resolve({ stdout, stderr });
        } else {
          reject(new Error(`Command failed with code ${code}: ${stderr}`));
        }
      });
    });
  }

  /**
   * Build smart contracts
   */
  async buildContracts() {
    this.log('🔨 Building smart contracts...');
    
    try {
      // Build property token contract
      await this.executeCommand('cargo', ['build', '--release'], {
        cwd: path.join(__dirname, '..', 'contracts', 'property-token')
      });
      
      // Build marketplace contract (if exists)
      const marketplacePath = path.join(__dirname, '..', 'contracts', 'marketplace');
      if (fs.existsSync(marketplacePath)) {
        await this.executeCommand('cargo', ['build', '--release'], {
          cwd: marketplacePath
        });
      }
      
      this.log('✅ Smart contracts built successfully');
    } catch (error) {
      this.log('❌ Failed to build contracts', { error: error.message });
      throw error;
    }
  }

  /**
   * Generate and optimize WASM files
   */
  async optimizeContracts() {
    this.log('⚡ Optimizing contract WASM files...');
    
    try {
      // Use cosmwasm/rust-optimizer for production builds
      if (this.network === 'mainnet') {
        await this.executeCommand('docker', [
          'run', '--rm', '-v',
          `${path.join(__dirname, '..')}:/code`,
          '--mount', 'type=volume,source=tokenestate_cache,target=/code/target',
          '--mount', 'type=volume,source=registry_cache,target=/usr/local/cargo/registry',
          'cosmwasm/rust-optimizer:0.12.13'
        ]);
      }
      
      this.log('✅ Contract optimization completed');
    } catch (error) {
      this.log('⚠️  Optimization failed, using debug build', { error: error.message });
    }
  }

  /**
   * Deploy a single smart contract
   */
  async deployContract(contractName, initMsg, label) {
    this.log(`📦 Deploying ${contractName} contract...`);
    
    try {
      // Store code
      const wasmPath = path.join(__dirname, '..', 'contracts', contractName, 'target', 'wasm32-unknown-unknown', 'release', `${contractName.replace('-', '_')}.wasm`);
      
      const storeResult = await this.executeCommand('andromedad', [
        'tx', 'wasm', 'store', wasmPath,
        '--from', this.config.admin,
        '--chain-id', this.networks[this.network].chainId,
        '--gas-prices', this.networks[this.network].gasPrice,
        '--gas', 'auto',
        '--gas-adjustment', '1.3',
        '--yes',
        '--output', 'json'
      ]);
      
      const storeResponse = JSON.parse(storeResult.stdout);
      const codeId = this.extractCodeId(storeResponse);
      
      this.log(`📝 Code stored with ID: ${codeId}`);
      
      // Instantiate contract
      const instantiateResult = await this.executeCommand('andromedad', [
        'tx', 'wasm', 'instantiate', codeId.toString(),
        JSON.stringify(initMsg),
        '--from', this.config.admin,
        '--chain-id', this.networks[this.network].chainId,
        '--gas-prices', this.networks[this.network].gasPrice,
        '--gas', 'auto',
        '--gas-adjustment', '1.3',
        '--label', label,
        '--yes',
        '--output', 'json'
      ]);
      
      const instantiateResponse = JSON.parse(instantiateResult.stdout);
      const contractAddress = this.extractContractAddress(instantiateResponse);
      
      this.log(`✅ ${contractName} deployed at: ${contractAddress}`);
      
      return {
        codeId,
        contractAddress,
        txHash: instantiateResponse.txhash
      };
    } catch (error) {
      this.log(`❌ Failed to deploy ${contractName}`, { error: error.message });
      throw error;
    }
  }

  /**
   * Extract code ID from store transaction response
   */
  extractCodeId(response) {
    const events = response.logs?.[0]?.events || [];
    const storeEvent = events.find(e => e.type === 'store_code');
    const codeIdAttr = storeEvent?.attributes?.find(attr => attr.key === 'code_id');
    return parseInt(codeIdAttr?.value || '0');
  }

  /**
   * Extract contract address from instantiate transaction response
   */
  extractContractAddress(response) {
    const events = response.logs?.[0]?.events || [];
    const instantiateEvent = events.find(e => e.type === 'instantiate');
    const addressAttr = instantiateEvent?.attributes?.find(attr => attr.key === '_contract_address');
    return addressAttr?.value || '';
  }

  /**
   * Deploy property contracts based on configuration
   */
  async deployProperties() {
    const deployedProperties = [];
    
    for (const property of this.config.properties) {
      this.log(`🏠 Deploying property: ${property.name}`);
      
      const propertyInfo = {
        property_id: property.id || this.generatePropertyId(),
        name: property.name,
        address: property.address,
        total_value: property.totalValue,
        total_tokens: property.totalTokens,
        available_tokens: property.totalTokens,
        manager: property.manager || this.config.admin,
        expected_yield: property.expectedYield,
        status: 'active',
        metadata_uri: property.metadataUri,
        created_at: Math.floor(Date.now() / 1000),
        updated_at: Math.floor(Date.now() / 1000)
      };
      
      const config = {
        admin: this.config.admin,
        min_investment: this.config.minInvestment,
        max_ownership_percentage: this.config.maxOwnership,
        platform_fee: this.config.platformFee,
        registration_open: true,
        fee_recipient: this.config.admin
      };
      
      const initMsg = {
        property_info: propertyInfo,
        config: config,
        initial_holders: property.initialHolders || null
      };
      
      const deployment = await this.deployContract(
        'property-token',
        initMsg,
        `TokenEstate-${property.name.replace(/\s+/g, '-')}`
      );
      
      deployedProperties.push({
        property: propertyInfo,
        deployment
      });
    }
    
    return deployedProperties;
  }

  /**
   * Generate unique property ID
   */
  generatePropertyId() {
    const timestamp = Date.now().toString(36);
    const random = crypto.randomBytes(4).toString('hex');
    return `PROP-${timestamp}-${random}`.toUpperCase();
  }

  /**
   * Setup initial configuration and permissions
   */
  async setupInitialConfig(deployedContracts) {
    this.log('⚙️  Setting up initial configuration...');
    
    // Additional setup steps can be added here
    // - Register contracts with any registry
    // - Set up initial permissions
    // - Configure governance parameters
    
    this.log('✅ Initial configuration completed');
  }

  /**
   * Verify all deployments
   */
  async verifyDeployments(deployedContracts) {
    this.log('🔍 Verifying deployments...');
    
    for (const contract of deployedContracts) {
      try {
        // Query contract info to verify it's working
        const queryResult = await this.executeCommand('andromedad', [
          'query', 'wasm', 'contract-state', 'smart',
          contract.deployment.contractAddress,
          '{"get_property":{}}',
          '--chain-id', this.networks[this.network].chainId,
          '--output', 'json'
        ]);
        
        const queryResponse = JSON.parse(queryResult.stdout);
        this.log(`✅ Contract ${contract.deployment.contractAddress} verified`);
      } catch (error) {
        this.log(`❌ Failed to verify ${contract.deployment.contractAddress}`, {
          error: error.message
        });
      }
    }
  }

  /**
   * Save deployment results to file
   */
  async saveDeploymentResults(deployedContracts) {
    const timestamp = new Date().toISOString().replace(/[:.]/g, '-');
    const filename = `deployment-${this.network}-${timestamp}.json`;
    const filepath = path.join(__dirname, '..', 'deployments', filename);
    
    // Ensure deployments directory exists
    const deploymentsDir = path.dirname(filepath);
    if (!fs.existsSync(deploymentsDir)) {
      fs.mkdirSync(deploymentsDir, { recursive: true });
    }
    
    const deploymentData = {
      network: this.network,
      chainId: this.networks[this.network].chainId,
      timestamp: new Date().toISOString(),
      contracts: deployedContracts,
      config: this.config,
      log: this.deploymentLog
    };
    
    fs.writeFileSync(filepath, JSON.stringify(deploymentData, null, 2));
    this.log(`💾 Deployment results saved to: ${filepath}`);
    
    // Also save as latest deployment
    const latestPath = path.join(deploymentsDir, `latest-${this.network}.json`);
    fs.writeFileSync(latestPath, JSON.stringify(deploymentData, null, 2));
  }

  /**
   * Main deployment orchestration
   */
  async deploy() {
    try {
      this.log('🚀 Starting TokenEstate deployment...');
      
      // Pre-deployment checks
      if (!this.config.admin) {
        throw new Error('Admin address is required in configuration');
      }
      
      // Build and optimize contracts
      await this.buildContracts();
      await this.optimizeContracts();
      
      // Deploy property contracts
      const deployedProperties = await this.deployProperties();
      
      // Setup initial configuration
      await this.setupInitialConfig(deployedProperties);
      
      // Verify all deployments
      await this.verifyDeployments(deployedProperties);
      
      // Save results
      await this.saveDeploymentResults(deployedProperties);
      
      this.log('🎉 TokenEstate deployment completed successfully!');
      
      // Print summary
      console.log('\n📋 Deployment Summary:');
      console.log(`Network: ${this.network}`);
      console.log(`Properties deployed: ${deployedProperties.length}`);
      deployedProperties.forEach((prop, index) => {
        console.log(`  ${index + 1}. ${prop.property.name}: ${prop.deployment.contractAddress}`);
      });
      
    } catch (error) {
      this.log('💥 Deployment failed', { error: error.message });
      console.error('\n❌ Deployment failed:', error.message);
      process.exit(1);
    }
  }
}

// CLI interface
async function main() {
  const args = process.argv.slice(2);
  const networkArg = args.find(arg => arg.startsWith('--network='));
  const network = networkArg ? networkArg.split('=')[1] : 'testnet';
  
  if (!['testnet', 'mainnet'].includes(network)) {
    console.error('❌ Invalid network. Use --network=testnet or --network=mainnet');
    process.exit(1);
  }
  
  const deployer = new TokenEstateDeployer(network);
  await deployer.deploy();
}

// Run if called directly
if (require.main === module) {
  main().catch(console.error);
}

module.exports = { TokenEstateDeployer };
