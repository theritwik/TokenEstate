import { SigningCosmWasmClient } from '@cosmjs/cosmwasm-stargate'
import { GasPrice } from '@cosmjs/stargate'
import { DemoBlockchainService, isDemoMode } from './demo'

export interface Property {
  id: string
  name: string
  location: string
  description: string
  totalTokens: number
  availableTokens: number
  pricePerToken: string
  expectedYield: string
  images: string[]
  documents: string[]
  propertyManager: string
  isActive: boolean
  metadata: {
    bedrooms?: number
    bathrooms?: number
    squareFeet?: number
    yearBuilt?: number
    propertyType: string
    legalDescription: string
  }
}

export interface PropertyToken {
  tokenId: string
  propertyId: string
  owner: string
  purchasePrice: string
  purchaseDate: string
  sharesOwned: number
}

export interface Distribution {
  id: string
  propertyId: string
  amount: string
  distributionType: 'rental' | 'capital' | 'bonus'
  distributionDate: string
  recipients: Array<{
    address: string
    amount: string
    shares: number
  }>
  txHash: string
}

export interface MarketplaceListing {
  tokenId: string
  propertyId: string
  seller: string
  price: string
  sharesForSale: number
  createdAt: string
  isActive: boolean
}

export class BlockchainService {
  private client: SigningCosmWasmClient | null = null
  private address: string = ''
  private demoService: DemoBlockchainService = new DemoBlockchainService()

  async connect(address: string) {
    // Check if we're in demo mode (no Keplr available)
    if (isDemoMode()) {
      console.log('Running in demo mode - Keplr not available')
      this.address = 'demo_address_' + Math.random().toString(36).substr(2, 9)
      return { success: true, address: this.address, isDemo: true }
    }

    if (!window.keplr) {
      throw new Error('Keplr wallet not found. Please install Keplr extension.')
    }

    try {
      const chainId = process.env.NEXT_PUBLIC_CHAIN_ID || 'elgafar-1'
      await window.keplr.enable(chainId)
      
      const offlineSigner = window.keplr.getOfflineSigner(chainId)
      const rpcEndpoint = process.env.NEXT_PUBLIC_RPC_ENDPOINT || 'https://rpc.elgafar-1.andromeda.aviaone.com'
      
      this.client = await SigningCosmWasmClient.connectWithSigner(
        rpcEndpoint,
        offlineSigner,
        {
          gasPrice: GasPrice.fromString('0.025uandr'),
        }
      )
      
      this.address = address
      return { success: true, address: this.address, isDemo: false }
    } catch (error) {
      console.error('Failed to connect to Keplr:', error)
      throw error
    }
  }

  async getProperties(): Promise<Property[]> {
    if (isDemoMode() || !this.client) {
      return this.demoService.getProperties()
    }
    
    const hubContract = process.env.NEXT_PUBLIC_HUB_CONTRACT
    if (!hubContract) throw new Error('Hub contract not configured')

    try {
      const result = await this.client.queryContractSmart(hubContract, {
        get_properties: {}
      })
      
      return result.properties || []
    } catch (error) {
      console.error('Error fetching properties:', error)
      // Fallback to demo data on error
      return this.demoService.getProperties()
    }
  }

  async getProperty(propertyId: string): Promise<Property | null> {
    if (isDemoMode() || !this.client) {
      return this.demoService.getProperty(propertyId)
    }
    
    const hubContract = process.env.NEXT_PUBLIC_HUB_CONTRACT
    if (!hubContract) throw new Error('Hub contract not configured')

    try {
      const result = await this.client.queryContractSmart(hubContract, {
        get_property: { property_id: propertyId }
      })
      
      return result.property || null
    } catch (error) {
      console.error('Error fetching property:', error)
      return this.demoService.getProperty(propertyId)
    }
  }

  async getUserTokens(userAddress?: string): Promise<PropertyToken[]> {
    if (isDemoMode() || !this.client) {
      return this.demoService.getUserTokens()
    }
    
    const address = userAddress || this.address
    if (!address) throw new Error('No address provided')

    const hubContract = process.env.NEXT_PUBLIC_HUB_CONTRACT
    if (!hubContract) throw new Error('Hub contract not configured')

    try {
      const result = await this.client.queryContractSmart(hubContract, {
        get_user_tokens: { user: address }
      })
      
      return result.tokens || []
    } catch (error) {
      console.error('Error fetching user tokens:', error)
      return this.demoService.getUserTokens()
    }
  }

  async buyTokens(propertyId: string, quantity: number, maxPrice: string): Promise<string> {
    if (!this.client) throw new Error('Client not connected')
    if (!this.address) throw new Error('Wallet not connected')

    const hubContract = process.env.NEXT_PUBLIC_HUB_CONTRACT
    if (!hubContract) throw new Error('Hub contract not configured')

    const msg = {
      buy_tokens: {
        property_id: propertyId,
        quantity,
        max_price: maxPrice
      }
    }

    const fee = {
      amount: [{ denom: 'uandr', amount: '5000' }],
      gas: '200000',
    }

    const result = await this.client.execute(
      this.address,
      hubContract,
      msg,
      fee,
      'Buy property tokens'
    )

    return result.transactionHash
  }

  async createMarketplaceListing(
    tokenId: string,
    price: string,
    sharesForSale: number
  ): Promise<string> {
    if (!this.client) throw new Error('Client not connected')
    if (!this.address) throw new Error('Wallet not connected')

    const marketplaceContract = process.env.NEXT_PUBLIC_MARKETPLACE_CONTRACT
    if (!marketplaceContract) throw new Error('Marketplace contract not configured')

    const msg = {
      create_listing: {
        token_id: tokenId,
        price,
        shares_for_sale: sharesForSale
      }
    }

    const fee = {
      amount: [{ denom: 'uandr', amount: '5000' }],
      gas: '200000',
    }

    const result = await this.client.execute(
      this.address,
      marketplaceContract,
      msg,
      fee,
      'Create marketplace listing'
    )

    return result.transactionHash
  }

  async getDistributions(propertyId?: string): Promise<Distribution[]> {
    if (!this.client) throw new Error('Client not connected')

    const rentDistributorContract = process.env.NEXT_PUBLIC_RENT_DISTRIBUTOR_CONTRACT
    if (!rentDistributorContract) throw new Error('Rent distributor contract not configured')

    try {
      const result = await this.client.queryContractSmart(rentDistributorContract, {
        get_distributions: propertyId ? { property_id: propertyId } : {}
      })
      
      return result.distributions || []
    } catch (error) {
      console.error('Error fetching distributions:', error)
      return []
    }
  }

  async getUserDistributions(userAddress?: string): Promise<Distribution[]> {
    if (!this.client) throw new Error('Client not connected')
    
    const address = userAddress || this.address
    if (!address) throw new Error('No address provided')

    const rentDistributorContract = process.env.NEXT_PUBLIC_RENT_DISTRIBUTOR_CONTRACT
    if (!rentDistributorContract) throw new Error('Rent distributor contract not configured')

    try {
      const result = await this.client.queryContractSmart(rentDistributorContract, {
        get_user_distributions: { user: address }
      })
      
      return result.distributions || []
    } catch (error) {
      console.error('Error fetching user distributions:', error)
      return []
    }
  }

  async getMarketplaceListings(propertyId?: string): Promise<MarketplaceListing[]> {
    if (!this.client) throw new Error('Client not connected')

    const marketplaceContract = process.env.NEXT_PUBLIC_MARKETPLACE_CONTRACT
    if (!marketplaceContract) throw new Error('Marketplace contract not configured')

    try {
      const result = await this.client.queryContractSmart(marketplaceContract, {
        get_listings: propertyId ? { property_id: propertyId } : {}
      })
      
      return result.listings || []
    } catch (error) {
      console.error('Error fetching marketplace listings:', error)
      return []
    }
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

export const blockchainService = new BlockchainService()
