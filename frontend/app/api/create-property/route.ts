import { NextRequest, NextResponse } from 'next/server'
import { z } from 'zod'
import { createProperty } from '@/lib/scripts'

// Validation schema for create property request
const createPropertySchema = z.object({
  name: z.string().min(1, 'Property name is required').max(100, 'Property name too long'),
  location: z.string().min(1, 'Location is required').max(200, 'Location too long'),
  description: z.string().min(10, 'Description must be at least 10 characters').max(1000, 'Description too long'),
  totalTokens: z.number().int().min(1, 'Total tokens must be at least 1').max(1000000, 'Total tokens too high'),
  pricePerToken: z.string().regex(/^\d+$/, 'Price per token must be a valid number'),
  expectedYield: z.string().regex(/^\d+(\.\d{1,2})?$/, 'Expected yield must be a valid percentage'),
  propertyManager: z.string().optional(),
  metadata: z.object({
    bedrooms: z.number().int().min(0).optional(),
    bathrooms: z.number().int().min(0).optional(),
    squareFeet: z.number().int().min(1).optional(),
    yearBuilt: z.number().int().min(1800).max(new Date().getFullYear()).optional(),
    propertyType: z.string().min(1, 'Property type is required'),
    legalDescription: z.string().min(10, 'Legal description is required'),
  }),
  images: z.array(z.string().url('Invalid image URL')).min(1, 'At least one image is required'),
  documents: z.array(z.string().url('Invalid document URL')).optional().default([]),
})

export async function POST(request: NextRequest) {
  try {
    // Parse and validate request body
    const body = await request.json()
    const validatedData = createPropertySchema.parse(body)

    console.log('Creating property with data:', {
      name: validatedData.name,
      location: validatedData.location,
      totalTokens: validatedData.totalTokens,
      pricePerToken: validatedData.pricePerToken,
    })

    // Call the TypeScript script function
    const result = await createProperty({
      name: validatedData.name,
      location: validatedData.location,
      description: validatedData.description,
      totalTokens: validatedData.totalTokens,
      pricePerToken: validatedData.pricePerToken,
      expectedYield: validatedData.expectedYield,
      propertyManager: validatedData.propertyManager,
      metadata: validatedData.metadata,
      images: validatedData.images,
      documents: validatedData.documents,
    })

    console.log('Property creation successful:', {
      txHash: result.transactionHash,
      propertyId: result.propertyId,
      events: result.events?.length || 0,
    })

    return NextResponse.json({
      success: true,
      data: {
        transactionHash: result.transactionHash,
        propertyId: result.propertyId,
        contractAddress: result.contractAddress,
        events: result.events,
      },
      message: 'Property created successfully',
    })

  } catch (error) {
    console.error('Property creation failed:', error)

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
      error: 'Property creation failed',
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
