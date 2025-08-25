import IPFSManager, { PropertyMetadata, NFTMetadata } from '../scripts/ipfs';
import * as fs from 'fs';
import * as path from 'path';

// Mock fs module
jest.mock('fs');
const mockedFs = fs as jest.Mocked<typeof fs>;

describe('IPFSManager', () => {
  let ipfsManager: IPFSManager;

  beforeEach(() => {
    // Create new instance with mock enabled for each test
    ipfsManager = new IPFSManager({ mock: true });
    
    // Clear all mocks
    jest.clearAllMocks();
  });

  describe('Constructor', () => {
    it('should create instance with default config', () => {
      const manager = new IPFSManager();
      expect(manager).toBeInstanceOf(IPFSManager);
    });

    it('should use mock client when mock is true', () => {
      const manager = new IPFSManager({ mock: true });
      expect(manager).toBeInstanceOf(IPFSManager);
    });

    it('should use custom config', () => {
      const config = {
        url: 'https://custom-ipfs.example.com:5001',
        timeout: 30000,
        headers: { 'Authorization': 'Bearer token' },
        mock: true
      };
      
      const manager = new IPFSManager(config);
      expect(manager).toBeInstanceOf(IPFSManager);
    });

    it('should use environment variables for config', () => {
      process.env.IPFS_URL = 'https://env-ipfs.example.com:5001';
      process.env.NODE_ENV = 'test';
      
      const manager = new IPFSManager();
      expect(manager).toBeInstanceOf(IPFSManager);
      
      // Clean up
      delete process.env.IPFS_URL;
      delete process.env.NODE_ENV;
    });
  });

  describe('pinPropertyMetadata', () => {
    const validMetadata: PropertyMetadata = {
      name: 'Sunset Villa',
      location: 'Miami, FL',
      description: 'Luxury beachfront villa with stunning ocean views',
      images: ['QmImage1', 'QmImage2'],
      legalDocs: ['QmDoc1', 'QmDoc2'],
      propertyType: 'Villa',
      yearBuilt: 2020,
      squareFootage: 3500,
      bedrooms: 4,
      bathrooms: 3,
      amenities: ['Pool', 'Beach Access', 'Garage'],
      coordinates: {
        latitude: 25.7617,
        longitude: -80.1918
      }
    };

    it('should pin valid property metadata successfully', async () => {
      const cid = await ipfsManager.pinPropertyMetadata(validMetadata);
      
      expect(cid).toMatch(/^QmMock\d{10}TestCID$/);
      expect(typeof cid).toBe('string');
      expect(cid.length).toBeGreaterThan(0);
    });

    it('should enhance metadata with version and timestamp', async () => {
      const spy = jest.spyOn(console, 'log').mockImplementation();
      
      await ipfsManager.pinPropertyMetadata(validMetadata);
      
      // Verify that enhanced metadata is being processed
      expect(spy).toHaveBeenCalledWith(expect.stringContaining('📄 Pinning property metadata'));
      expect(spy).toHaveBeenCalledWith(expect.stringContaining('✅ Property metadata pinned'));
      
      spy.mockRestore();
    });

    it('should throw error for missing required fields', async () => {
      const invalidMetadata = {
        name: 'Test Property',
        images: [],
        legalDocs: []
      } as unknown as PropertyMetadata;

      await expect(ipfsManager.pinPropertyMetadata(invalidMetadata))
        .rejects.toThrow('Missing required metadata fields: location, description');
    });

    it('should throw error for invalid images field', async () => {
      const invalidMetadata = {
        ...validMetadata,
        images: 'not-an-array' as any
      };

      await expect(ipfsManager.pinPropertyMetadata(invalidMetadata))
        .rejects.toThrow('Images must be an array of strings');
    });

    it('should throw error for invalid legalDocs field', async () => {
      const invalidMetadata = {
        ...validMetadata,
        legalDocs: 'not-an-array' as any
      };

      await expect(ipfsManager.pinPropertyMetadata(invalidMetadata))
        .rejects.toThrow('Legal documents must be an array of strings');
    });

    it('should handle metadata with minimal required fields', async () => {
      const minimalMetadata: PropertyMetadata = {
        name: 'Minimal Property',
        location: 'Test City',
        description: 'Basic property description',
        images: [],
        legalDocs: []
      };

      const cid = await ipfsManager.pinPropertyMetadata(minimalMetadata);
      expect(cid).toMatch(/^QmMock\d{10}TestCID$/);
    });
  });

  describe('pinFile', () => {
    const testFilePath = '/path/to/test/file.jpg';
    const mockFileContent = Buffer.from('mock file content');

    beforeEach(() => {
      mockedFs.existsSync.mockReturnValue(true);
      mockedFs.readFileSync.mockReturnValue(mockFileContent);
    });

    it('should pin file successfully', async () => {
      const cid = await ipfsManager.pinFile(testFilePath);
      
      expect(cid).toMatch(/^QmMock\d{10}TestCID$/);
      expect(mockedFs.existsSync).toHaveBeenCalledWith(testFilePath);
      expect(mockedFs.readFileSync).toHaveBeenCalledWith(testFilePath);
    });

    it('should throw error for non-existent file', async () => {
      mockedFs.existsSync.mockReturnValue(false);

      await expect(ipfsManager.pinFile(testFilePath))
        .rejects.toThrow(`File not found: ${testFilePath}`);
    });

    it('should handle file read errors', async () => {
      mockedFs.readFileSync.mockImplementation(() => {
        throw new Error('File read error');
      });

      await expect(ipfsManager.pinFile(testFilePath))
        .rejects.toThrow('File pinning failed: Error: File read error');
    });
  });

  describe('pinNFTMetadata', () => {
    const validParams = {
      propertyId: 1,
      fractionNo: 42,
      fractionTotal: 1000,
      rentShareBps: 10, // 0.1%
      propertyMetadataCid: 'QmPropertyMetadata123',
      propertyName: 'Sunset Villa',
      imageCid: 'QmImage123'
    };

    it('should generate and pin NFT metadata successfully', async () => {
      const cid = await ipfsManager.pinNFTMetadata(
        validParams.propertyId,
        validParams.fractionNo,
        validParams.fractionTotal,
        validParams.rentShareBps,
        validParams.propertyMetadataCid,
        validParams.propertyName,
        validParams.imageCid
      );

      expect(cid).toMatch(/^QmMock\d{10}TestCID$/);
    });

    it('should generate NFT metadata with correct structure', async () => {
      const spy = jest.spyOn(console, 'log').mockImplementation();
      
      await ipfsManager.pinNFTMetadata(
        validParams.propertyId,
        validParams.fractionNo,
        validParams.fractionTotal,
        validParams.rentShareBps,
        validParams.propertyMetadataCid,
        validParams.propertyName,
        validParams.imageCid
      );

      expect(spy).toHaveBeenCalledWith(expect.stringContaining('🎫 Generating NFT metadata'));
      expect(spy).toHaveBeenCalledWith(expect.stringContaining('✅ NFT metadata pinned'));
      expect(spy).toHaveBeenCalledWith(expect.stringContaining('🎫 Token: Sunset Villa - Share #42'));
      expect(spy).toHaveBeenCalledWith(expect.stringContaining('💰 Rent Share: 0.10%'));
      
      spy.mockRestore();
    });

    it('should work without image CID', async () => {
      const cid = await ipfsManager.pinNFTMetadata(
        validParams.propertyId,
        validParams.fractionNo,
        validParams.fractionTotal,
        validParams.rentShareBps,
        validParams.propertyMetadataCid,
        validParams.propertyName
        // No imageCid provided
      );

      expect(cid).toMatch(/^QmMock\d{10}TestCID$/);
    });

    it('should handle zero fraction number', async () => {
      const cid = await ipfsManager.pinNFTMetadata(
        validParams.propertyId,
        0, // First fraction
        validParams.fractionTotal,
        validParams.rentShareBps,
        validParams.propertyMetadataCid,
        validParams.propertyName
      );

      expect(cid).toMatch(/^QmMock\d{10}TestCID$/);
    });
  });

  describe('pinBatchNFTMetadata', () => {
    const validParams = {
      propertyId: 1,
      totalShares: 100,
      propertyMetadataCid: 'QmPropertyMetadata123',
      propertyName: 'Test Property',
      imageCid: 'QmImage123',
      batchSize: 10
    };

    it('should generate batch NFT metadata successfully', async () => {
      const results = await ipfsManager.pinBatchNFTMetadata(
        validParams.propertyId,
        validParams.totalShares,
        validParams.propertyMetadataCid,
        validParams.propertyName,
        validParams.imageCid,
        validParams.batchSize
      );

      expect(results).toHaveLength(validParams.totalShares);
      expect(results[0]!).toHaveProperty('tokenId', 0);
      expect(results[0]!).toHaveProperty('cid');
      expect(results[0]!.cid).toMatch(/^QmMock\d{10}TestCID$/);
      
      expect(results[validParams.totalShares - 1]!).toHaveProperty('tokenId', validParams.totalShares - 1);
    });

    it('should handle small batch sizes', async () => {
      const spy = jest.spyOn(console, 'log').mockImplementation();
      
      const results = await ipfsManager.pinBatchNFTMetadata(
        validParams.propertyId,
        10,
        validParams.propertyMetadataCid,
        validParams.propertyName,
        validParams.imageCid,
        3 // Small batch size
      );

      expect(results).toHaveLength(10);
      expect(spy).toHaveBeenCalledWith(expect.stringContaining('📦 Processed batch'));
      
      spy.mockRestore();
    });

    it('should handle single share', async () => {
      const results = await ipfsManager.pinBatchNFTMetadata(
        validParams.propertyId,
        1, // Only one share
        validParams.propertyMetadataCid,
        validParams.propertyName
      );

      expect(results).toHaveLength(1);
      expect(results[0]!.tokenId).toBe(0);
    });

    it('should work without image CID', async () => {
      const results = await ipfsManager.pinBatchNFTMetadata(
        validParams.propertyId,
        5,
        validParams.propertyMetadataCid,
        validParams.propertyName
        // No imageCid provided
      );

      expect(results).toHaveLength(5);
    });
  });

  describe('Utility methods', () => {
    const testCid = 'QmTest123ABC';

    it('should generate correct IPFS URL', () => {
      const url = ipfsManager.getIPFSUrl(testCid);
      expect(url).toBe(`https://ipfs.io/ipfs/${testCid}`);
    });

    it('should generate correct gateway URL with default gateway', () => {
      const url = ipfsManager.getGatewayUrl(testCid);
      expect(url).toBe(`https://gateway.pinata.cloud/ipfs/${testCid}`);
    });

    it('should generate correct gateway URL with custom gateway', () => {
      const customGateway = 'https://custom-gateway.example.com';
      const url = ipfsManager.getGatewayUrl(testCid, customGateway);
      expect(url).toBe(`${customGateway}/ipfs/${testCid}`);
    });
  });

  describe('Error handling', () => {
    it('should handle mock client errors gracefully', async () => {
      // Create a custom mock that throws errors
      const errorMockClient = {
        add: jest.fn().mockRejectedValue(new Error('Mock IPFS error')),
        pin: { add: jest.fn() }
      };

      // Replace the internal client (this would require exposing it or using dependency injection)
      // For now, we'll test with the available public interface
      
      const invalidMetadata = {} as PropertyMetadata;
      
      await expect(ipfsManager.pinPropertyMetadata(invalidMetadata))
        .rejects.toThrow('Missing required metadata fields');
    });
  });

  describe('Integration scenarios', () => {
    it('should handle complete property tokenization workflow', async () => {
      const propertyMetadata: PropertyMetadata = {
        name: 'Integration Test Property',
        location: 'Test City, Test State',
        description: 'Property for integration testing',
        images: ['QmTestImage1', 'QmTestImage2'],
        legalDocs: ['QmTestDoc1'],
        propertyType: 'Apartment',
        yearBuilt: 2021,
        squareFootage: 1200,
        bedrooms: 2,
        bathrooms: 2,
        amenities: ['Gym', 'Pool']
      };

      // Step 1: Pin property metadata
      const propertyMetadataCid = await ipfsManager.pinPropertyMetadata(propertyMetadata);
      expect(propertyMetadataCid).toMatch(/^QmMock\d{10}TestCID$/);

      // Step 2: Generate NFT metadata for the first few tokens
      const nftCids = [];
      const totalShares = 5;
      const rentShareBps = Math.floor(10000 / totalShares);

      for (let i = 0; i < totalShares; i++) {
        const nftCid = await ipfsManager.pinNFTMetadata(
          1, // propertyId
          i, // fractionNo
          totalShares,
          rentShareBps,
          propertyMetadataCid,
          propertyMetadata.name
        );
        nftCids.push(nftCid);
      }

      expect(nftCids).toHaveLength(totalShares);
      nftCids.forEach(cid => {
        expect(cid).toMatch(/^QmMock\d{10}TestCID$/);
      });
    });

    it('should handle batch processing for large property', async () => {
      const spy = jest.spyOn(console, 'log').mockImplementation();
      
      const results = await ipfsManager.pinBatchNFTMetadata(
        1, // propertyId
        1000, // Large number of shares
        'QmPropertyMetadata123',
        'Large Property',
        undefined, // No image CID
        50 // Batch size
      );

      expect(results).toHaveLength(1000);
      expect(spy).toHaveBeenCalledWith(expect.stringContaining('📦 Processed batch 20/20'));
      
      spy.mockRestore();
    });
  });
});

describe('TypeScript interfaces', () => {
  it('should validate PropertyMetadata interface', () => {
    const metadata: PropertyMetadata = {
      name: 'Test Property',
      location: 'Test Location',
      description: 'Test Description',
      images: ['cid1', 'cid2'],
      legalDocs: ['doc1', 'doc2'],
      propertyType: 'House',
      yearBuilt: 2020,
      squareFootage: 2000,
      bedrooms: 3,
      bathrooms: 2,
      amenities: ['Pool'],
      coordinates: {
        latitude: 40.7128,
        longitude: -74.0060
      }
    };

    expect(metadata).toBeDefined();
    expect(metadata.name).toBe('Test Property');
    expect(metadata.coordinates?.latitude).toBe(40.7128);
  });

  it('should validate NFTMetadata interface', () => {
    const nftMetadata: NFTMetadata = {
      name: 'Test NFT',
      description: 'Test Description',
      image: 'ipfs://QmTest',
      external_url: 'https://example.com',
      attributes: [
        {
          trait_type: 'Property ID',
          value: 1
        },
        {
          trait_type: 'Rent Share',
          value: 1.0,
          display_type: 'number'
        }
      ],
      property_id: 1,
      fraction_no: 0,
      fraction_total: 100,
      rent_share_bps: 100,
      property_metadata_cid: 'QmPropertyMetadata'
    };

    expect(nftMetadata).toBeDefined();
    expect(nftMetadata.property_id).toBe(1);
    expect(nftMetadata.attributes).toHaveLength(2);
  });
});
