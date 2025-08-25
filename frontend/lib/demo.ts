// Demo mode utilities for TokenEstate
// Provides mock data when Keplr wallet is not available

export const isDemoMode = () => {
  if (typeof window === 'undefined') return true
  return !window.keplr
}

export const mockProperties = [
  {
    id: '1',
    name: 'Downtown Seattle Apartment Complex',
    location: 'Seattle, WA',
    description: 'Modern 50-unit apartment complex in the heart of downtown Seattle',
    totalTokens: 1000,
    availableTokens: 750,
    pricePerToken: '100',
    expectedYield: '8.5%',
    images: ['/placeholder-property.svg'],
    documents: ['lease_agreement.pdf', 'property_deed.pdf'],
    propertyManager: 'Seattle Property Management LLC',
    isActive: true,
    metadata: {
      bedrooms: 2,
      bathrooms: 2,
      squareFeet: 45000,
      yearBuilt: 2020,
      propertyType: 'Multi-Family',
      legalDescription: 'Lot 15, Block 3, Downtown Seattle Subdivision'
    }
  },
  {
    id: '2',
    name: 'Austin Tech District Office',
    location: 'Austin, TX',
    description: 'Premium office space in Austin\'s thriving tech district',
    totalTokens: 2000,
    availableTokens: 1200,
    pricePerToken: '250',
    expectedYield: '12.3%',
    images: ['/placeholder-property.svg'],
    documents: ['commercial_lease.pdf', 'zoning_permit.pdf'],
    propertyManager: 'Austin Commercial Properties',
    isActive: true,
    metadata: {
      squareFeet: 25000,
      yearBuilt: 2019,
      propertyType: 'Commercial Office',
      legalDescription: 'Suite 400-500, Tech Plaza Building'
    }
  },
  {
    id: '3',
    name: 'Miami Beach Luxury Condo',
    location: 'Miami Beach, FL',
    description: 'Oceanfront luxury condominium with stunning views',
    totalTokens: 500,
    availableTokens: 125,
    pricePerToken: '500',
    expectedYield: '6.8%',
    images: ['/placeholder-property.svg'],
    documents: ['condo_declaration.pdf', 'hoa_documents.pdf'],
    propertyManager: 'Miami Luxury Properties',
    isActive: true,
    metadata: {
      bedrooms: 3,
      bathrooms: 3,
      squareFeet: 2200,
      yearBuilt: 2021,
      propertyType: 'Luxury Residential',
      legalDescription: 'Unit 1205, Ocean View Towers'
    }
  }
]

export const mockPortfolio = [
  {
    tokenId: 'token_1',
    propertyId: '1',
    owner: 'demo_user_address',
    purchasePrice: '10000',
    purchaseDate: '2024-12-01',
    sharesOwned: 100
  },
  {
    tokenId: 'token_2',
    propertyId: '2',
    owner: 'demo_user_address',
    purchasePrice: '25000',
    purchaseDate: '2024-11-15',
    sharesOwned: 100
  }
]

export const mockDistributions = [
  {
    id: 'dist_1',
    propertyId: '1',
    amount: '850.00',
    distributionType: 'rental' as const,
    distributionDate: '2025-01-01',
    recipients: [
      {
        address: 'demo_user_address',
        amount: '85.00',
        shares: 100
      }
    ],
    txHash: 'demo_tx_hash_1'
  },
  {
    id: 'dist_2',
    propertyId: '2',
    amount: '1200.00',
    distributionType: 'rental' as const,
    distributionDate: '2025-01-01',
    recipients: [
      {
        address: 'demo_user_address',
        amount: '120.00',
        shares: 100
      }
    ],
    txHash: 'demo_tx_hash_2'
  }
]

export const mockAnalytics = {
  totalProperties: 3,
  totalTokensIssued: 3500,
  totalValueLocked: '$875,000',
  averageYield: '9.2%',
  activeInvestors: 156,
  monthlyDistributions: '$8,450'
}

export class DemoBlockchainService {
  async getProperties() {
    // Simulate API delay
    await new Promise(resolve => setTimeout(resolve, 500))
    return mockProperties
  }

  async getProperty(propertyId: string) {
    await new Promise(resolve => setTimeout(resolve, 300))
    return mockProperties.find(p => p.id === propertyId) || null
  }

  async getUserTokens() {
    await new Promise(resolve => setTimeout(resolve, 400))
    return mockPortfolio
  }

  async getDistributions() {
    await new Promise(resolve => setTimeout(resolve, 350))
    return mockDistributions
  }

  async getUserDistributions() {
    await new Promise(resolve => setTimeout(resolve, 300))
    return mockDistributions
  }

  async buyTokens(propertyId: string, quantity: number, maxPrice: string) {
    await new Promise(resolve => setTimeout(resolve, 1000))
    return 'demo_transaction_hash_' + Date.now()
  }

  formatTokenAmount(amount: string | number, decimals: number = 6): string {
    const num = typeof amount === 'string' ? parseInt(amount) : amount
    return (num / Math.pow(10, decimals)).toFixed(decimals)
  }

  parseTokenAmount(amount: string, decimals: number = 6): string {
    const num = parseFloat(amount)
    return Math.floor(num * Math.pow(10, decimals)).toString()
  }
}
