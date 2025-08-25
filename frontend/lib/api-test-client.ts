/**
 * API Test Client for TokenEstate endpoints
 * Use this to test the API endpoints during development
 */

const API_BASE_URL = 'http://localhost:3000/api'

interface ApiResponse<T = any> {
  success: boolean
  data?: T
  error?: string
  message?: string
  details?: Array<{ field: string; message: string }>
}

class TokenEstateApiClient {
  private baseUrl: string

  constructor(baseUrl: string = API_BASE_URL) {
    this.baseUrl = baseUrl
  }

  private async makeRequest<T = any>(
    endpoint: string,
    method: 'GET' | 'POST' = 'POST',
    data?: any
  ): Promise<ApiResponse<T>> {
    try {
      const url = `${this.baseUrl}${endpoint}`
      console.log(`Making ${method} request to: ${url}`)
      
      const options: RequestInit = {
        method,
        headers: {
          'Content-Type': 'application/json',
        },
      }

      if (data && method === 'POST') {
        options.body = JSON.stringify(data)
        console.log('Request payload:', JSON.stringify(data, null, 2))
      }

      const response = await fetch(url, options)
      const result = await response.json()

      console.log('Response status:', response.status)
      console.log('Response data:', JSON.stringify(result, null, 2))

      return result
    } catch (error) {
      console.error('API request failed:', error)
      return {
        success: false,
        error: 'Network error',
        message: error instanceof Error ? error.message : 'Unknown error'
      }
    }
  }

  /**
   * Test the create property endpoint
   */
  async testCreateProperty() {
    console.log('\n=== Testing CREATE PROPERTY API ===')
    
    const propertyData = {
      name: 'Sunset Villa Estate',
      location: '123 Ocean View Drive, Malibu, CA 90265',
      description: 'Luxury beachfront property with stunning ocean views and private beach access. Features modern amenities and high-end finishes throughout.',
      totalTokens: 1000,
      pricePerToken: '1000000', // 1 ANDR per token
      expectedYield: '8.5',
      metadata: {
        bedrooms: 4,
        bathrooms: 3,
        squareFeet: 2500,
        yearBuilt: 2020,
        propertyType: 'Single Family Home',
        legalDescription: 'Lot 15, Block 3, Oceanview Estates Subdivision, Malibu County, California',
      },
      images: [
        'https://gateway.pinata.cloud/ipfs/QmExample1',
        'https://gateway.pinata.cloud/ipfs/QmExample2',
      ],
      documents: [
        'https://gateway.pinata.cloud/ipfs/QmLegalDoc1',
        'https://gateway.pinata.cloud/ipfs/QmLegalDoc2',
      ],
    }

    return await this.makeRequest('/create-property', 'POST', propertyData)
  }

  /**
   * Test the mint tokens endpoint
   */
  async testMintTokens() {
    console.log('\n=== Testing MINT TOKENS API ===')
    
    const mintData = {
      propertyId: 'property_001',
      recipient: 'andr1test123recipient456789',
      quantity: 10,
      maxPrice: '10500000', // 10.5 ANDR (with 5% slippage)
    }

    return await this.makeRequest('/mint', 'POST', mintData)
  }

  /**
   * Test the create listing endpoint
   */
  async testCreateListing() {
    console.log('\n=== Testing CREATE LISTING API ===')
    
    const listingData = {
      tokenId: 'token_001',
      price: '1050000', // 1.05 ANDR per share
      sharesForSale: 5,
    }

    return await this.makeRequest('/listing', 'POST', listingData)
  }

  /**
   * Test the deposit rent endpoint (admin only)
   */
  async testDepositRent() {
    console.log('\n=== Testing DEPOSIT RENT API (Admin) ===')
    
    const rentData = {
      propertyId: 'property_001',
      amount: '5000000', // 5 ANDR
      distributionType: 'rental' as const,
    }

    return await this.makeRequest('/deposit-rent', 'POST', rentData)
  }

  /**
   * Test all endpoints with error cases
   */
  async testValidationErrors() {
    console.log('\n=== Testing VALIDATION ERRORS ===')
    
    // Test invalid property data
    console.log('\n--- Testing invalid create property data ---')
    const invalidPropertyData = {
      name: '', // Invalid: empty name
      location: 'Test Location',
      totalTokens: -1, // Invalid: negative tokens
      pricePerToken: 'invalid_price', // Invalid: not a number
    }
    
    await this.makeRequest('/create-property', 'POST', invalidPropertyData)

    // Test invalid mint data
    console.log('\n--- Testing invalid mint data ---')
    const invalidMintData = {
      propertyId: '', // Invalid: empty property ID
      recipient: 'invalid_address',
      quantity: 0, // Invalid: zero quantity
    }
    
    await this.makeRequest('/mint', 'POST', invalidMintData)
  }

  /**
   * Run all tests
   */
  async runAllTests() {
    console.log('🏠 TokenEstate API Test Suite Starting...\n')

    try {
      // Test successful operations
      await this.testCreateProperty()
      await this.testMintTokens()
      await this.testCreateListing()
      await this.testDepositRent()

      // Test validation errors
      await this.testValidationErrors()

      console.log('\n✅ API Test Suite Completed!')
    } catch (error) {
      console.error('\n❌ API Test Suite Failed:', error)
    }
  }
}

// Export for use in tests or standalone execution
export default TokenEstateApiClient

// Auto-run if this file is executed directly
if (typeof window === 'undefined' && require.main === module) {
  const client = new TokenEstateApiClient()
  client.runAllTests()
}
