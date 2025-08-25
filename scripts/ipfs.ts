import { readFileSync, existsSync } from 'fs';
import * as path from 'path';

// Simple IPFS client interface
interface SimpleIPFSClient {
  add(content: any): Promise<{ cid: { toString(): string }; size: number }>;
  pin?: {
    add(cid: string): Promise<void>;
  };
}

/**
 * Property metadata interface for IPFS storage
 */
export interface PropertyMetadata {
  name: string;
  location: string;
  images: string[];
  legalDocs: string[];
  description: string;
  // Optional additional fields
  propertyType?: string;
  yearBuilt?: number;
  squareFootage?: number;
  bedrooms?: number;
  bathrooms?: number;
  amenities?: string[];
  coordinates?: {
    latitude: number;
    longitude: number;
  };
}

/**
 * NFT metadata interface (ERC721-compatible with TokenEstate extensions)
 */
export interface NFTMetadata {
  name: string;
  description: string;
  image: string;
  external_url?: string;
  animation_url?: string;
  background_color?: string;
  attributes: Array<{
    trait_type: string;
    value: string | number;
    display_type?: string;
  }>;
  // TokenEstate-specific extensions
  property_id: number;
  fraction_no: number;
  fraction_total: number;
  rent_share_bps: number; // Basis points (1/10000)
  property_metadata_cid: string;
}

/**
 * IPFS client configuration interface
 */
export interface IPFSConfig {
  url?: string;
  timeout?: number;
  headers?: Record<string, string>;
  mock?: boolean; // For testing without network
}

/**
 * IPFS operation result
 */
export interface IPFSResult {
  cid: string;
  size: number;
  url?: string;
}

/**
 * Real IPFS client wrapper (placeholder for actual implementation)
 */
class RealIPFSClient implements SimpleIPFSClient {
  private config: IPFSConfig;

  constructor(config: IPFSConfig) {
    this.config = config;
    console.log(`🌐 IPFS client configured for ${config.url}`);
    console.log('⚠️  Note: Using placeholder implementation. Replace with actual IPFS client in production.'); 
  }

  async add(content: any): Promise<{ cid: { toString(): string }; size: number }> {
    // This is a placeholder - in production, use actual IPFS client
    const mockCID = `QmReal${Date.now()}${Math.random().toString(36).substr(2, 9)}`;
    const size = typeof content === 'string' ? content.length : JSON.stringify(content).length;
    
    console.log(`📦 REAL IPFS: Would add content with CID ${mockCID} (${size} bytes)`);
    console.log(`   🔗 URL: https://ipfs.io/ipfs/${mockCID}`);
    
    return {
      cid: { toString: () => mockCID },
      size
    };
  }

  pin = {
    add: async (cid: string): Promise<void> => {
      console.log(`📌 REAL IPFS: Would pin content ${cid}`);
    }
  };
}
class MockIPFSClient implements SimpleIPFSClient {
  private mockCIDCounter = 0;

  async add(content: any): Promise<{ cid: { toString(): string }; size: number }> {
    this.mockCIDCounter++;
    const mockCID = `QmMock${this.mockCIDCounter.toString().padStart(10, '0')}TestCID`;
    const size = typeof content === 'string' ? content.length : JSON.stringify(content).length;
    
    console.log(`📦 MOCK IPFS: Added content with CID ${mockCID} (${size} bytes)`);
    
    return {
      cid: { toString: () => mockCID },
      size
    };
  }

  pin = {
    add: async (cid: string): Promise<void> => {
      console.log(`📌 MOCK IPFS: Content pinned ${cid}`);
    }
  };
}

/**
 * IPFS utility class for TokenEstate platform
 */
export class IPFSManager {
  private client: SimpleIPFSClient;
  private config: IPFSConfig;
  private isMock: boolean;

  constructor(config: IPFSConfig = {}) {
    this.config = {
      url: config.url || process.env.IPFS_URL || 'https://ipfs.infura.io:5001',
      timeout: config.timeout || 60000,
      headers: config.headers || {},
      mock: config.mock || process.env.NODE_ENV === 'test' || false,
      ...config
    };

    this.isMock = this.config.mock || false;

    if (this.isMock) {
      console.log('🧪 Using mock IPFS client for testing');
      this.client = new MockIPFSClient();
    } else {
      console.log(`🌐 Using placeholder IPFS client`);
      this.client = new RealIPFSClient(this.config);
    }
  }

  /**
   * Pin property metadata to IPFS
   */
  async pinPropertyMetadata(metadata: PropertyMetadata): Promise<string> {
    console.log(`📄 Pinning property metadata: ${metadata.name}`);
    
    // Validate metadata
    this.validatePropertyMetadata(metadata);

    // Add timestamp and version
    const enhancedMetadata = {
      ...metadata,
      version: '1.0.0',
      created_at: new Date().toISOString(),
      schema: 'https://tokenestate.com/schemas/property-metadata-v1.json'
    };

    try {
      const result = await this.client.add(JSON.stringify(enhancedMetadata, null, 2));
      const cid = result.cid.toString();

      // Pin the content to ensure persistence
      if (this.client.pin) {
        await this.client.pin.add(cid);
      }

      console.log(`✅ Property metadata pinned with CID: ${cid}`);
      console.log(`   📊 Size: ${result.size} bytes`);
      console.log(`   🔗 URL: https://ipfs.io/ipfs/${cid}`);

      return cid;
    } catch (error) {
      console.error('❌ Failed to pin property metadata:', error);
      throw new Error(`IPFS pinning failed: ${error}`);
    }
  }

  /**
   * Pin file to IPFS
   */
  async pinFile(filePath: string): Promise<string> {
    console.log(`📁 Pinning file: ${path.basename(filePath)}`);

    if (!existsSync(filePath)) {
      throw new Error(`File not found: ${filePath}`);
    }

    try {
      const fileContent = readFileSync(filePath);
      const result = await this.client.add(fileContent);
      const cid = result.cid.toString();

      // Pin the content
      if (this.client.pin) {
        await this.client.pin.add(cid);
      }

      console.log(`✅ File pinned with CID: ${cid}`);
      console.log(`   📊 Size: ${result.size} bytes`);
      console.log(`   🔗 URL: https://ipfs.io/ipfs/${cid}`);

      return cid;
    } catch (error) {
      console.error('❌ Failed to pin file:', error);
      throw new Error(`File pinning failed: ${error}`);
    }
  }

  /**
   * Generate and pin NFT metadata
   */
  async pinNFTMetadata(
    propertyId: number,
    fractionNo: number,
    fractionTotal: number,
    rentShareBps: number,
    propertyMetadataCid: string,
    propertyName: string,
    imageCid?: string
  ): Promise<string> {
    console.log(`🎫 Generating NFT metadata for property ${propertyId}, fraction ${fractionNo}/${fractionTotal}`);

    const nftMetadata: NFTMetadata = {
      name: `${propertyName} - Share #${fractionNo}`,
      description: `Fractional ownership share #${fractionNo} of ${fractionTotal} for ${propertyName}. Each share represents ${(rentShareBps / 100).toFixed(2)}% of rental income rights.`,
      image: imageCid ? `ipfs://${imageCid}` : `https://api.tokenestate.com/property/${propertyId}/image`,
      external_url: `https://tokenestate.com/property/${propertyId}`,
      attributes: [
        {
          trait_type: "Property ID",
          value: propertyId
        },
        {
          trait_type: "Fraction Number",
          value: fractionNo
        },
        {
          trait_type: "Total Fractions",
          value: fractionTotal
        },
        {
          trait_type: "Rent Share",
          value: (rentShareBps / 100).toFixed(2),
          display_type: "number"
        },
        {
          trait_type: "Rent Share (BPS)",
          value: rentShareBps
        },
        {
          trait_type: "Property Name",
          value: propertyName
        },
        {
          trait_type: "Asset Type",
          value: "Real Estate Share"
        }
      ],
      // TokenEstate-specific fields
      property_id: propertyId,
      fraction_no: fractionNo,
      fraction_total: fractionTotal,
      rent_share_bps: rentShareBps,
      property_metadata_cid: propertyMetadataCid
    };

    try {
      const result = await this.client.add(JSON.stringify(nftMetadata, null, 2));
      const cid = result.cid.toString();

      // Pin the content
      if (this.client.pin) {
        await this.client.pin.add(cid);
      }

      console.log(`✅ NFT metadata pinned with CID: ${cid}`);
      console.log(`   🎫 Token: ${nftMetadata.name}`);
      console.log(`   💰 Rent Share: ${(rentShareBps / 100).toFixed(2)}%`);
      console.log(`   🔗 URL: https://ipfs.io/ipfs/${cid}`);

      return cid;
    } catch (error) {
      console.error('❌ Failed to pin NFT metadata:', error);
      throw new Error(`NFT metadata pinning failed: ${error}`);
    }
  }

  /**
   * Generate NFT metadata for a batch of tokens
   */
  async pinBatchNFTMetadata(
    propertyId: number,
    totalShares: number,
    propertyMetadataCid: string,
    propertyName: string,
    imageCid?: string,
    batchSize: number = 10
  ): Promise<{ tokenId: number; cid: string }[]> {
    console.log(`🎫 Generating batch NFT metadata for ${totalShares} shares`);

    const results: { tokenId: number; cid: string }[] = [];
    const rentShareBps = Math.floor(10000 / totalShares); // Equal distribution

    for (let i = 0; i < totalShares; i += batchSize) {
      const batch: Promise<{ tokenId: number; cid: string }>[] = [];
      const endIndex = Math.min(i + batchSize, totalShares);

      for (let j = i; j < endIndex; j++) {
        const promise = this.pinNFTMetadata(
          propertyId,
          j,
          totalShares,
          rentShareBps,
          propertyMetadataCid,
          propertyName,
          imageCid
        ).then(cid => ({ tokenId: j, cid }));

        batch.push(promise);
      }

      const batchResults = await Promise.all(batch);
      results.push(...batchResults);

      console.log(`📦 Processed batch ${Math.floor(i / batchSize) + 1}/${Math.ceil(totalShares / batchSize)}`);
    }

    console.log(`✅ Generated ${results.length} NFT metadata files`);
    return results;
  }

  /**
   * Validate property metadata
   */
  private validatePropertyMetadata(metadata: PropertyMetadata): void {
    const required = ['name', 'location', 'description'];
    const missing = required.filter(field => !metadata[field as keyof PropertyMetadata]);

    if (missing.length > 0) {
      throw new Error(`Missing required metadata fields: ${missing.join(', ')}`);
    }

    if (metadata.images && !Array.isArray(metadata.images)) {
      throw new Error('Images must be an array of strings');
    }

    if (metadata.legalDocs && !Array.isArray(metadata.legalDocs)) {
      throw new Error('Legal documents must be an array of strings');
    }
  }

  /**
   * Get IPFS URL for a CID
   */
  getIPFSUrl(cid: string): string {
    return `https://ipfs.io/ipfs/${cid}`;
  }

  /**
   * Get gateway URL for a CID
   */
  getGatewayUrl(cid: string, gateway: string = 'https://gateway.pinata.cloud'): string {
    return `${gateway}/ipfs/${cid}`;
  }
}

/**
 * Main function for CLI usage
 */
async function main(): Promise<void> {
  try {
    const args = process.argv.slice(2);

    if (args.length === 0 || args.includes('--help')) {
      console.log('Usage: ts-node ipfs.ts <action> [options]');
      console.log('');
      console.log('Actions:');
      console.log('  pin-property                   Pin property metadata to IPFS');
      console.log('  pin-file                       Pin file to IPFS');
      console.log('  pin-nft                        Pin NFT metadata to IPFS');
      console.log('  pin-batch                      Pin batch of NFT metadata');
      console.log('');
      console.log('Pin Property Options:');
      console.log('  --name="Property Name"         Property name (required)');
      console.log('  --location="City, State"       Property location (required)');
      console.log('  --description="Description"    Property description (required)');
      console.log('  --images="cid1,cid2"           Comma-separated image CIDs');
      console.log('  --legal-docs="cid1,cid2"       Comma-separated legal doc CIDs');
      console.log('  --mock                         Use mock IPFS client');
      console.log('');
      console.log('Pin File Options:');
      console.log('  --file-path="/path/to/file"    File to pin (required)');
      console.log('  --mock                         Use mock IPFS client');
      console.log('');
      console.log('Pin NFT Options:');
      console.log('  --property-id=1                Property ID (required)');
      console.log('  --fraction-no=0                Fraction number (required)');
      console.log('  --fraction-total=1000          Total fractions (required)');
      console.log('  --property-name="Name"         Property name (required)');
      console.log('  --property-cid="QmXXX"         Property metadata CID (required)');
      console.log('  --image-cid="QmYYY"            Image CID (optional)');
      console.log('  --mock                         Use mock IPFS client');
      console.log('');
      console.log('Examples:');
      console.log('  ts-node ipfs.ts pin-property --name="Sunset Villa" --location="Miami" --description="Luxury villa" --mock');
      console.log('  ts-node ipfs.ts pin-file --file-path="./property.jpg" --mock');
      console.log('  ts-node ipfs.ts pin-nft --property-id=1 --fraction-no=0 --fraction-total=1000 --property-name="Villa" --property-cid="QmXXX" --mock');
      return;
    }

    const action = args[0];
    const mock = args.includes('--mock');

    const getArg = (name: string): string | undefined => {
      const arg = args.find((a: string) => a.startsWith(`--${name}=`));
      return arg?.split('=')[1];
    };

    const ipfsManager = new IPFSManager({ mock });

    switch (action) {
      case 'pin-property': {
        const name = getArg('name');
        const location = getArg('location');
        const description = getArg('description');
        const imagesStr = getArg('images');
        const legalDocsStr = getArg('legal-docs');

        if (!name || !location || !description) {
          console.error('❌ Missing required arguments: name, location, description');
          process.exit(1);
        }

        const metadata: PropertyMetadata = {
          name: name!,
          location: location!,
          description: description!,
          images: imagesStr ? imagesStr.split(',') : [],
          legalDocs: legalDocsStr ? legalDocsStr.split(',') : []
        };

        const cid = await ipfsManager.pinPropertyMetadata(metadata);
        console.log(`\n✅ Property metadata CID: ${cid}`);
        break;
      }

      case 'pin-file': {
        const filePath = getArg('file-path');

        if (!filePath) {
          console.error('❌ Missing required argument: file-path');
          process.exit(1);
        }

        const cid = await ipfsManager.pinFile(filePath!);
        console.log(`\n✅ File CID: ${cid}`);
        break;
      }

      case 'pin-nft': {
        const propertyId = parseInt(getArg('property-id') || '0');
        const fractionNo = parseInt(getArg('fraction-no') || '0');
        const fractionTotal = parseInt(getArg('fraction-total') || '0');
        const propertyName = getArg('property-name');
        const propertyCid = getArg('property-cid');
        const imageCid = getArg('image-cid');

        if (!propertyId || fractionTotal <= 0 || !propertyName || !propertyCid) {
          console.error('❌ Missing required arguments: property-id, fraction-total, property-name, property-cid');
          process.exit(1);
        }

        const rentShareBps = Math.floor(10000 / fractionTotal);
        const cid = await ipfsManager.pinNFTMetadata(
          propertyId,
          fractionNo,
          fractionTotal,
          rentShareBps,
          propertyCid!,
          propertyName!,
          imageCid
        );
        console.log(`\n✅ NFT metadata CID: ${cid}`);
        break;
      }

      case 'pin-batch': {
        const propertyId = parseInt(getArg('property-id') || '0');
        const totalShares = parseInt(getArg('total-shares') || '0');
        const propertyName = getArg('property-name');
        const propertyCid = getArg('property-cid');
        const imageCid = getArg('image-cid');

        if (!propertyId || totalShares <= 0 || !propertyName || !propertyCid) {
          console.error('❌ Missing required arguments: property-id, total-shares, property-name, property-cid');
          process.exit(1);
        }

        const results = await ipfsManager.pinBatchNFTMetadata(
          propertyId,
          totalShares,
          propertyCid!,
          propertyName!,
          imageCid
        );
        console.log(`\n✅ Generated ${results.length} NFT metadata files`);
        break;
      }

      default:
        console.error('❌ Invalid action. Use: pin-property, pin-file, pin-nft, or pin-batch');
        process.exit(1);
    }

    console.log('\n✅ IPFS operation completed successfully!');

  } catch (error) {
    console.error('❌ IPFS operation failed:', error);
    process.exit(1);
  }
}

// Run if this script is executed directly
if (require.main === module) {
  main();
}

export default IPFSManager;
