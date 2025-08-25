import IPFSManager from './ipfs';

/**
 * Simple workflow demonstration using IPFS integration
 */
export class TokenEstateWorkflow {
  private ipfs: IPFSManager;

  constructor(mock: boolean = true) {
    this.ipfs = new IPFSManager({ mock });
  }

  /**
   * Complete property tokenization workflow demonstration
   */
  async demonstratePropertyTokenization(): Promise<void> {
    console.log('🌟 TokenEstate Property Tokenization Demo\n');

    // Example property data
    const propertyData = {
      name: 'Sunset Villa Miami',
      location: 'Miami Beach, FL',
      description: 'Luxury beachfront villa with stunning ocean views and private beach access',
      totalShares: 1000,
      sharePrice: 1000, // $1000 per share
      images: ['QmImageExample1', 'QmImageExample2'],
      legalDocs: ['QmLegalDocExample1'],
      propertyType: 'Villa',
      yearBuilt: 2020,
      squareFootage: 3500,
      bedrooms: 4,
      bathrooms: 3,
      amenities: ['Pool', 'Beach Access', 'Garage', 'Security'],
      coordinates: {
        latitude: 25.7617,
        longitude: -80.1918
      }
    };

    try {
      // Step 1: Upload property metadata to IPFS
      console.log('📄 Step 1: Uploading property metadata to IPFS...');
      const propertyMetadata = {
        name: propertyData.name,
        location: propertyData.location,
        description: propertyData.description,
        images: propertyData.images,
        legalDocs: propertyData.legalDocs,
        propertyType: propertyData.propertyType,
        yearBuilt: propertyData.yearBuilt,
        squareFootage: propertyData.squareFootage,
        bedrooms: propertyData.bedrooms,
        bathrooms: propertyData.bathrooms,
        amenities: propertyData.amenities,
        coordinates: propertyData.coordinates
      };
      
      const propertyMetadataCid = await this.ipfs.pinPropertyMetadata(propertyMetadata);
      console.log(`✅ Property metadata uploaded: ${propertyMetadataCid}\n`);

      // Step 2: Generate NFT metadata for all shares (demonstrating batch processing)
      console.log('� Step 2: Generating NFT metadata for property shares...');
      const propertyId = 1; // In real implementation, this would come from contract creation
      
      // Generate first 10 shares as example
      const nftMetadataCids = await this.ipfs.pinBatchNFTMetadata(
        propertyId,
        10, // Generate 10 shares as demo
        propertyMetadataCid,
        propertyData.name
      );
      console.log(`✅ Generated ${nftMetadataCids.length} NFT metadata files\n`);

      // Step 3: Demonstrate individual NFT metadata access
      console.log('🔍 Step 3: Sample NFT metadata structure...');
      console.log('Sample NFT for Share #0:');
      console.log(`  - Token ID: 0`);
      console.log(`  - CID: ${nftMetadataCids[0]?.cid}`);
      console.log(`  - Name: ${propertyData.name} - Share #0`);
      console.log(`  - Rent Share: ${(10000 / 10 / 100).toFixed(2)}%`);
      console.log(`  - IPFS URL: ${this.ipfs.getIPFSUrl(nftMetadataCids[0]?.cid || '')}\n`);

      // Step 4: Show utility functions
      console.log('🔗 Step 4: IPFS utility functions...');
      console.log(`Standard IPFS URL: ${this.ipfs.getIPFSUrl(propertyMetadataCid)}`);
      console.log(`Pinata Gateway URL: ${this.ipfs.getGatewayUrl(propertyMetadataCid)}`);
      console.log(`Custom Gateway URL: ${this.ipfs.getGatewayUrl(propertyMetadataCid, 'https://cloudflare-ipfs.com')}\n`);

      console.log('🎉 Property tokenization demo completed successfully!');
      console.log('\n📊 Summary:');
      console.log(`   🏠 Property: ${propertyData.name}`);
      console.log(`   📄 Property Metadata CID: ${propertyMetadataCid}`);
      console.log(`   🎫 NFT Metadata Files: ${nftMetadataCids.length}`);
      console.log(`   � Total Property Value: $${(propertyData.sharePrice * propertyData.totalShares).toLocaleString()}`);
      console.log(`   📊 Share Price: $${propertyData.sharePrice.toLocaleString()}`);
      console.log('   ✅ All metadata uploaded to IPFS and ready for blockchain deployment\n');

      return;

    } catch (error) {
      console.error('❌ Property tokenization demo failed:', error);
      throw error;
    }
  }

  /**
   * Demonstrate multiple property tokenization
   */
  async demonstrateMultipleProperties(): Promise<void> {
    console.log('�️ Multiple Properties Tokenization Demo\n');

    const properties = [
      {
        name: 'Downtown Austin Condo',
        location: 'Austin, TX',
        description: 'Modern high-rise condo in the heart of downtown Austin',
        totalShares: 500,
        sharePrice: 2000,
        propertyType: 'Condo'
      },
      {
        name: 'Seattle Tech Hub Office',
        location: 'Seattle, WA', 
        description: 'Commercial office space in prime tech district',
        totalShares: 2000,
        sharePrice: 500,
        propertyType: 'Commercial'
      },
      {
        name: 'Napa Valley Vineyard',
        location: 'Napa Valley, CA',
        description: 'Premium vineyard estate with wine production facilities',
        totalShares: 5000,
        sharePrice: 1000,
        propertyType: 'Agricultural'
      }
    ];

    const results = [];

    for (let i = 0; i < properties.length; i++) {
      const property = properties[i]!;
      console.log(`🏠 Processing property ${i + 1}/3: ${property.name}...`);

      // Upload property metadata
      const propertyMetadataCid = await this.ipfs.pinPropertyMetadata({
        name: property.name,
        location: property.location,
        description: property.description,
        images: [],
        legalDocs: [],
        propertyType: property.propertyType
      });

      // Generate NFT metadata for first 5 shares of each property
      const nftMetadataCids = await this.ipfs.pinBatchNFTMetadata(
        i + 1,
        5,
        propertyMetadataCid,
        property.name
      );

      results.push({
        property,
        propertyMetadataCid,
        nftMetadataCids,
        totalValue: property.sharePrice * property.totalShares
      });

      console.log(`✅ Completed ${property.name}\n`);
    }

    console.log('📊 Multiple Properties Summary:');
    let totalValue = 0;
    let totalShares = 0;
    
    results.forEach((result, i) => {
      console.log(`\n${i + 1}. ${result.property.name}:`);
      console.log(`   📍 Location: ${result.property.location}`);
      console.log(`   🎫 Total Shares: ${result.property.totalShares.toLocaleString()}`);
      console.log(`   💰 Share Price: $${result.property.sharePrice.toLocaleString()}`);
      console.log(`   🏦 Total Value: $${result.totalValue.toLocaleString()}`);
      console.log(`   📄 Metadata CID: ${result.propertyMetadataCid}`);
      console.log(`   🎫 NFT Files Generated: ${result.nftMetadataCids.length}`);
      
      totalValue += result.totalValue;
      totalShares += result.property.totalShares;
    });

    console.log(`\n🌟 Platform Totals:`);
    console.log(`   🏠 Properties: ${results.length}`);
    console.log(`   � Total Shares: ${totalShares.toLocaleString()}`);
    console.log(`   💰 Total Platform Value: $${totalValue.toLocaleString()}`);
    console.log(`   📄 IPFS Files: ${results.length + results.reduce((sum, r) => sum + r.nftMetadataCids.length, 0)}\n`);

    console.log('✅ Multiple properties tokenization demo completed!\n');
  }

  /**
   * Run complete demonstration
   */
  async runCompleteDemo(): Promise<void> {
    console.log('🚀 Starting Complete TokenEstate IPFS Integration Demo\n');

    try {
      // Single property demo
      await this.demonstratePropertyTokenization();
      
      console.log('─'.repeat(80) + '\n');
      
      // Multiple properties demo
      await this.demonstrateMultipleProperties();

      console.log('🎉 Complete TokenEstate IPFS demo finished successfully!');
      console.log('\n💡 Next Steps:');
      console.log('   1. Deploy smart contracts using: npm run deploy');
      console.log('   2. Create properties using: npm run property:create');
      console.log('   3. Mint shares using: npm run mint:primary');
      console.log('   4. List on marketplace using: npm run marketplace:list');
      console.log('   5. Distribute rent using: npm run rent:deposit\n');

    } catch (error) {
      console.error('❌ Complete demo failed:', error);
      throw error;
    }
  }
}

/**
 * Main function for CLI usage
 */
async function main(): Promise<void> {
  try {
    const args = process.argv.slice(2);
    const action = args[0] || 'demo';
    const mock = !args.includes('--real-ipfs');

    console.log(`🌟 TokenEstate IPFS Integration Demo\n`);
    console.log(`   📡 IPFS: ${mock ? 'Mock' : 'Real'}\n`);

    const workflow = new TokenEstateWorkflow(mock);

    switch (action) {
      case 'single':
        await workflow.demonstratePropertyTokenization();
        break;

      case 'multiple':
        await workflow.demonstrateMultipleProperties();
        break;

      case 'demo':
      default:
        await workflow.runCompleteDemo();
        break;
    }

  } catch (error) {
    console.error('❌ Workflow failed:', error);
    process.exit(1);
  }
}

// Run if this script is executed directly
if (require.main === module) {
  main();
}

export default TokenEstateWorkflow;
