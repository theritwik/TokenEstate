import { NextRequest, NextResponse } from 'next/server'
import { z } from 'zod'
import { mintTokens } from '@/lib/scripts'

// Validation schema for mint tokens request
const mintTokensSchema = z.object({
  propertyId: z.string().min(1, 'Property ID is required'),
  recipient: z.string().min(1, 'Recipient address is required'),
  quantity: z.number().int().min(1, 'Quantity must be at least 1').max(10000, 'Quantity too high'),
  maxPrice: z.string().regex(/^\d+$/, 'Max price must be a valid number'),
})

export async function POST(request: NextRequest) {
  try {
    // Parse and validate request body
    const body = await request.json()
    const validatedData = mintTokensSchema.parse(body)

    console.log('Minting tokens with data:', {
      propertyId: validatedData.propertyId,
      recipient: validatedData.recipient,
      quantity: validatedData.quantity,
      maxPrice: validatedData.maxPrice,
    })

    // Call the TypeScript script function
    const result = await mintTokens({
      propertyId: validatedData.propertyId,
      recipient: validatedData.recipient,
      quantity: validatedData.quantity,
      maxPrice: validatedData.maxPrice,
    })

    console.log('Token minting successful:', {
      txHash: result.transactionHash,
      tokenId: result.tokenId,
      events: result.events?.length || 0,
    })

    return NextResponse.json({
      success: true,
      data: {
        transactionHash: result.transactionHash,
        tokenId: result.tokenId,
        events: result.events,
      },
      message: 'Tokens minted successfully',
    })

  } catch (error) {
    console.error('Token minting failed:', error)

    // Handle validation errors
    if (error instanceof z.ZodError) {
      return NextResponse.json({
        success: false,
        error: 'Validation failed',
        details: error.errors.map(err => ({
          field: err.path.join('.'),
          message: err.message,
        })),
      }, { status: 400 })
    }

    // Handle other errors
    const errorMessage = error instanceof Error ? error.message : 'Unknown error occurred'
    
    return NextResponse.json({
      success: false,
      error: 'Token minting failed',
      message: errorMessage,
    }, { status: 500 })
  }
}

export async function GET() {
  return NextResponse.json({
    success: false,
    error: 'Method not allowed',
    message: 'This endpoint only accepts POST requests',
  }, { status: 405 })
}
