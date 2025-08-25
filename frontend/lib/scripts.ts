/**
 * TokenEstate Scripts API
 * Wrapper functions that call the TypeScript scripts from the scripts/ directory
 */

import { execFile } from 'child_process'
import { promisify } from 'util'
import path from 'path'

const execFileAsync = promisify(execFile)

// Base path to the scripts directory
const SCRIPTS_PATH = path.resolve(process.cwd(), '..', 'scripts')

interface CreatePropertyParams {
  name: string
  location: string
  description: string
  totalTokens: number
  pricePerToken: string
  expectedYield: string
  propertyManager?: string
  metadata: {
    bedrooms?: number
    bathrooms?: number
    squareFeet?: number
    yearBuilt?: number
    propertyType: string
    legalDescription: string
  }
  images: string[]
  documents: string[]
}

interface CreatePropertyResult {
  transactionHash: string
  propertyId: string
  contractAddress: string
  events: any[]
}

interface MintParams {
  propertyId: string
  recipient: string
  quantity: number
  maxPrice: string
}

interface MintResult {
  transactionHash: string
  tokenId: string
  events: any[]
}

interface ListingParams {
  tokenId: string
  price: string
  sharesForSale: number
}

interface ListingResult {
  transactionHash: string
  listingId: string
  events: any[]
}

interface DepositRentParams {
  propertyId: string
  amount: string
  distributionType: 'rental' | 'capital' | 'bonus'
}

interface DepositRentResult {
  transactionHash: string
  distributionId: string
  events: any[]
}

/**
 * Execute a TypeScript script with proper error handling
 */
async function executeScript(
  scriptName: string,
  args: string[] = [],
  useAdminMnemonic = false
): Promise<any> {
  try {
    const scriptPath = path.join(SCRIPTS_PATH, scriptName)
    const env = { ...process.env }
    
    if (useAdminMnemonic && process.env.ADMIN_MNEMONIC) {
      env.MNEMONIC = process.env.ADMIN_MNEMONIC
    }

    console.log(`Executing script: ${scriptName} with args:`, args)
    
    const { stdout, stderr } = await execFileAsync('npx', ['ts-node', scriptPath, ...args], {
      cwd: SCRIPTS_PATH,
      env,
      timeout: 60000, // 60 second timeout
    })

    if (stderr) {
      console.warn(`Script stderr output:`, stderr)
    }

    // Parse the JSON output from the script
    const output = stdout.trim()
    const lastLineIndex = output.lastIndexOf('\n')
    const jsonOutput = lastLineIndex >= 0 ? output.substring(lastLineIndex + 1) : output
    
    return JSON.parse(jsonOutput)
  } catch (error) {
    console.error(`Script execution failed for ${scriptName}:`, error)
    
    if (error instanceof Error) {
      // Check for specific error types
      if (error.message.includes('timeout')) {
        throw new Error('Script execution timed out')
      }
      if (error.message.includes('ENOENT')) {
        throw new Error('Script not found or ts-node not available')
      }
    }
    
    throw new Error(`Script execution failed: ${error instanceof Error ? error.message : 'Unknown error'}`)
  }
}

/**
 * Create a new property with tokenization
 */
export async function createProperty(params: CreatePropertyParams): Promise<CreatePropertyResult> {
  const args = [
    '--name', params.name,
    '--location', params.location,
    '--description', params.description,
    '--total-tokens', params.totalTokens.toString(),
    '--price-per-token', params.pricePerToken,
    '--expected-yield', params.expectedYield,
    '--property-type', params.metadata.propertyType,
    '--legal-description', params.metadata.legalDescription,
    '--images', JSON.stringify(params.images),
    '--documents', JSON.stringify(params.documents),
  ]

  if (params.propertyManager) {
    args.push('--property-manager', params.propertyManager)
  }

  if (params.metadata.bedrooms) {
    args.push('--bedrooms', params.metadata.bedrooms.toString())
  }

  if (params.metadata.bathrooms) {
    args.push('--bathrooms', params.metadata.bathrooms.toString())
  }

  if (params.metadata.squareFeet) {
    args.push('--square-feet', params.metadata.squareFeet.toString())
  }

  if (params.metadata.yearBuilt) {
    args.push('--year-built', params.metadata.yearBuilt.toString())
  }

  return executeScript('create-property.ts', args)
}

/**
 * Mint tokens for a property (buy shares)
 */
export async function mintTokens(params: MintParams): Promise<MintResult> {
  const args = [
    '--property-id', params.propertyId,
    '--recipient', params.recipient,
    '--quantity', params.quantity.toString(),
    '--max-price', params.maxPrice,
  ]

  return executeScript('mint-tokens.ts', args)
}

/**
 * Create a marketplace listing
 */
export async function createListing(params: ListingParams): Promise<ListingResult> {
  const args = [
    '--token-id', params.tokenId,
    '--price', params.price,
    '--shares-for-sale', params.sharesForSale.toString(),
  ]

  return executeScript('create-listing.ts', args)
}

/**
 * Deposit rent for distribution (admin only)
 */
export async function depositRent(params: DepositRentParams): Promise<DepositRentResult> {
  const args = [
    '--property-id', params.propertyId,
    '--amount', params.amount,
    '--distribution-type', params.distributionType,
  ]

  return executeScript('deposit-rent.ts', args, true) // Use admin mnemonic
}

/**
 * Validate environment variables
 */
export function validateEnvironment(): { isValid: boolean; missingVars: string[] } {
  const requiredVars = [
    'NEXT_PUBLIC_CHAIN_ID',
    'NEXT_PUBLIC_RPC_ENDPOINT',
    'NEXT_PUBLIC_HUB_CONTRACT',
  ]

  const adminVars = [
    'ADMIN_MNEMONIC',
  ]

  const missingVars: string[] = []

  // Check required environment variables
  for (const varName of requiredVars) {
    if (!process.env[varName]) {
      missingVars.push(varName)
    }
  }

  // Log warning for missing admin vars (not required for all operations)
  for (const varName of adminVars) {
    if (!process.env[varName]) {
      console.warn(`Warning: ${varName} not set - admin operations will not work`)
    }
  }

  return {
    isValid: missingVars.length === 0,
    missingVars,
  }
}
