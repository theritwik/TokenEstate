import { NextRequest, NextResponse } from 'next/server'
import { z } from 'zod'
import { depositRent, validateEnvironment } from '@/lib/scripts'

// Validation schema for deposit rent request
const depositRentSchema = z.object({
  propertyId: z.string().min(1, 'Property ID is required'),
  amount: z.string().regex(/^\d+$/, 'Amount must be a valid number'),
  distributionType: z.enum(['rental', 'capital', 'bonus'], {
    errorMap: () => ({ message: 'Distribution type must be rental, capital, or bonus' })
  }),
})

// Admin authentication middleware
function validateAdminAccess(): { isValid: boolean; error?: string } {
  const { isValid, missingVars } = validateEnvironment()
  
  if (!isValid) {
    return {
      isValid: false,
      error: `Missing required environment variables: ${missingVars.join(', ')}`
    }
  }

  if (!process.env.ADMIN_MNEMONIC) {
    return {
      isValid: false,
      error: 'Admin access denied: ADMIN_MNEMONIC not configured'
    }
  }

  return { isValid: true }
}

export async function POST(request: NextRequest) {
  try {
    // Validate admin access
    const adminCheck = validateAdminAccess()
    if (!adminCheck.isValid) {
      console.error('Admin access denied:', adminCheck.error)
      return NextResponse.json({
        success: false,
        error: 'Admin access denied',
        message: adminCheck.error,
      }, { status: 403 })
    }

    // Parse and validate request body
    const body = await request.json()
    const validatedData = depositRentSchema.parse(body)

    console.log('Depositing rent with data:', {
      propertyId: validatedData.propertyId,
      amount: validatedData.amount,
      distributionType: validatedData.distributionType,
    })

    // Call the TypeScript script function (with admin privileges)
    const result = await depositRent({
      propertyId: validatedData.propertyId,
      amount: validatedData.amount,
      distributionType: validatedData.distributionType,
    })

    console.log('Rent deposit successful:', {
      txHash: result.transactionHash,
      distributionId: result.distributionId,
      events: result.events?.length || 0,
    })

    return NextResponse.json({
      success: true,
      data: {
        transactionHash: result.transactionHash,
        distributionId: result.distributionId,
        events: result.events,
      },
      message: `${validatedData.distributionType} distribution deposited successfully`,
    })

  } catch (error) {
    console.error('Rent deposit failed:', error)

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
      error: 'Rent deposit failed',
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
