import { NextRequest, NextResponse } from 'next/server'
import { z } from 'zod'
import { createListing } from '@/lib/scripts'

// Validation schema for create listing request
const createListingSchema = z.object({
  tokenId: z.string().min(1, 'Token ID is required'),
  price: z.string().regex(/^\d+$/, 'Price must be a valid number'),
  sharesForSale: z.number().int().min(1, 'Shares for sale must be at least 1').max(10000, 'Shares for sale too high'),
})

export async function POST(request: NextRequest) {
  try {
    // Parse and validate request body
    const body = await request.json()
    const validatedData = createListingSchema.parse(body)

    console.log('Creating marketplace listing with data:', {
      tokenId: validatedData.tokenId,
      price: validatedData.price,
      sharesForSale: validatedData.sharesForSale,
    })

    // Call the TypeScript script function
    const result = await createListing({
      tokenId: validatedData.tokenId,
      price: validatedData.price,
      sharesForSale: validatedData.sharesForSale,
    })

    console.log('Marketplace listing creation successful:', {
      txHash: result.transactionHash,
      listingId: result.listingId,
      events: result.events?.length || 0,
    })

    return NextResponse.json({
      success: true,
      data: {
        transactionHash: result.transactionHash,
        listingId: result.listingId,
        events: result.events,
      },
      message: 'Marketplace listing created successfully',
    })

  } catch (error) {
    console.error('Marketplace listing creation failed:', error)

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
      error: 'Marketplace listing creation failed',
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
