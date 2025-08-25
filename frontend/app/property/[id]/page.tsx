'use client'

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { blockchainService, Property } from '@/lib/blockchain'
import { useAppStore } from '@/lib/store'
import { useState, useEffect, useMemo } from 'react'
import Image from 'next/image'
import Link from 'next/link'
import { useParams, useRouter } from 'next/navigation'

interface PurchaseCalculatorProps {
  property: Property
  onPurchase: (quantity: number, maxPrice: string) => Promise<void>
  isPurchasing: boolean
}

function PurchaseCalculator({ property, onPurchase, isPurchasing }: PurchaseCalculatorProps) {
  const [quantity, setQuantity] = useState(1)
  const [slippagePercent, setSlippagePercent] = useState(5)

  const pricePerToken = parseFloat(blockchainService.formatTokenAmount(property.pricePerToken))
  const totalCost = pricePerToken * quantity
  const maxPrice = totalCost * (1 + slippagePercent / 100)

  const canPurchase = quantity > 0 && quantity <= property.availableTokens && property.isActive

  const handlePurchase = async () => {
    if (!canPurchase) return
    
    const maxPriceString = blockchainService.parseTokenAmount(maxPrice.toString())
    await onPurchase(quantity, maxPriceString)
  }

  return (
    <div className="card">
      <div className="card-header">
        <h3 className="text-lg font-semibold">Purchase Shares</h3>
      </div>
      <div className="card-body space-y-4">
        <div>
          <label className="label">Number of shares</label>
          <div className="flex gap-2">
            <input
              type="number"
              min="1"
              max={property.availableTokens}
              value={quantity}
              onChange={(e) => setQuantity(Math.max(1, parseInt(e.target.value) || 1))}
              className="input flex-1"
            />
            <button
              onClick={() => setQuantity(Math.min(10, property.availableTokens))}
              className="btn btn-outline text-sm px-3"
            >
              10
            </button>
            <button
              onClick={() => setQuantity(Math.min(100, property.availableTokens))}
              className="btn btn-outline text-sm px-3"
            >
              100
            </button>
          </div>
          <p className="text-xs text-gray-500 mt-1">
            Available: {property.availableTokens} shares
          </p>
        </div>

        <div>
          <label className="label">Slippage tolerance</label>
          <div className="flex gap-2">
            {[1, 3, 5, 10].map(percent => (
              <button
                key={percent}
                onClick={() => setSlippagePercent(percent)}
                className={`btn text-sm px-3 ${
                  slippagePercent === percent ? 'btn-primary' : 'btn-outline'
                }`}
              >
                {percent}%
              </button>
            ))}
            <input
              type="number"
              min="0.1"
              max="50"
              step="0.1"
              value={slippagePercent}
              onChange={(e) => setSlippagePercent(parseFloat(e.target.value) || 1)}
              className="input w-20 text-sm"
            />
          </div>
        </div>

        <div className="border-t pt-4 space-y-2">
          <div className="flex justify-between text-sm">
            <span>Price per share:</span>
            <span className="font-medium">{pricePerToken.toFixed(6)} ANDR</span>
          </div>
          <div className="flex justify-between text-sm">
            <span>Total cost:</span>
            <span className="font-medium">{totalCost.toFixed(6)} ANDR</span>
          </div>
          <div className="flex justify-between text-sm text-gray-600">
            <span>Max price (with slippage):</span>
            <span>{maxPrice.toFixed(6)} ANDR</span>
          </div>
        </div>

        <button
          onClick={handlePurchase}
          disabled={!canPurchase || isPurchasing}
          className="btn btn-primary w-full"
        >
          {isPurchasing ? 'Processing...' : `Buy ${quantity} Share${quantity !== 1 ? 's' : ''}`}
        </button>

        {!property.isActive && (
          <p className="text-sm text-error-600 text-center">
            This property is not currently accepting investments
          </p>
        )}
      </div>
    </div>
  )
}

interface UserSharesProps {
  propertyId: string
  userTokens: number
  totalShares: number
  property: Property
}

function UserShares({ propertyId, userTokens, totalShares, property }: UserSharesProps) {
  const ownershipPercent = totalShares > 0 ? (userTokens / totalShares) * 100 : 0
  const router = useRouter()

  const expectedMonthlyIncome = useMemo(() => {
    if (userTokens === 0) return 0
    const annualYield = parseFloat(property.expectedYield) / 100
    const pricePerToken = parseFloat(blockchainService.formatTokenAmount(property.pricePerToken))
    const totalInvestment = userTokens * pricePerToken
    return (totalInvestment * annualYield) / 12
  }, [userTokens, property.expectedYield, property.pricePerToken])

  return (
    <div className="card">
      <div className="card-header">
        <h3 className="text-lg font-semibold">Your Investment</h3>
      </div>
      <div className="card-body space-y-4">
        {userTokens > 0 ? (
          <>
            <div className="grid grid-cols-2 gap-4">
              <div className="text-center p-3 bg-primary-50 rounded-lg">
                <div className="text-2xl font-bold text-primary-600">{userTokens}</div>
                <div className="text-sm text-gray-600">Shares Owned</div>
              </div>
              <div className="text-center p-3 bg-success-50 rounded-lg">
                <div className="text-2xl font-bold text-success-600">
                  {ownershipPercent.toFixed(2)}%
                </div>
                <div className="text-sm text-gray-600">Ownership</div>
              </div>
            </div>

            <div className="space-y-2">
              <div className="flex justify-between text-sm">
                <span>Expected monthly income:</span>
                <span className="font-medium text-success-600">
                  {expectedMonthlyIncome.toFixed(2)} ANDR
                </span>
              </div>
              <div className="flex justify-between text-sm">
                <span>Annual yield:</span>
                <span className="font-medium">{property.expectedYield}%</span>
              </div>
            </div>

            <div className="pt-3 border-t">
              <button
                onClick={() => router.push(`/sell/${propertyId}`)}
                className="btn btn-outline w-full"
              >
                List Shares for Sale
              </button>
            </div>
          </>
        ) : (
          <div className="text-center py-6">
            <div className="text-gray-400 mb-2">
              <svg className="w-8 h-8 mx-auto" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8c-1.657 0-3 .895-3 2s1.343 2 3 2 3 .895 3 2-1.343 2-3 2m0-8c1.11 0 2.08.402 2.599 1M12 8V7m0 1v8m0 0v1m0-1c-1.11 0-2.08-.402-2.599-1" />
              </svg>
            </div>
            <p className="text-sm text-gray-600">You don't own any shares of this property</p>
          </div>
        )}
      </div>
    </div>
  )
}

export default function PropertyDetails() {
  const params = useParams()
  const router = useRouter()
  const queryClient = useQueryClient()
  const { wallet } = useAppStore()
  const propertyId = params.id as string

  // Initialize blockchain service
  useEffect(() => {
    if (wallet.isConnected && wallet.address) {
      blockchainService.connect(wallet.address).catch(console.error)
    }
  }, [wallet.isConnected, wallet.address])

  // Fetch property data
  const { data: property, isLoading, error } = useQuery({
    queryKey: ['property', propertyId],
    queryFn: () => blockchainService.getProperty(propertyId),
    enabled: wallet.isConnected && !!propertyId,
  })

  // Fetch user tokens
  const { data: userTokens = [] } = useQuery({
    queryKey: ['userTokens', wallet.address],
    queryFn: () => blockchainService.getUserTokens(),
    enabled: wallet.isConnected && !!wallet.address,
  })

  // Purchase mutation
  const purchaseMutation = useMutation({
    mutationFn: async ({ quantity, maxPrice }: { quantity: number; maxPrice: string }) => {
      return blockchainService.buyTokens(propertyId, quantity, maxPrice)
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['property', propertyId] })
      queryClient.invalidateQueries({ queryKey: ['userTokens'] })
      queryClient.invalidateQueries({ queryKey: ['properties'] })
    },
  })

  const userPropertyTokens = userTokens.filter(token => token.propertyId === propertyId)
  const totalUserShares = userPropertyTokens.reduce((sum, token) => sum + token.sharesOwned, 0)

  if (!wallet.isConnected) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">
            Connect Your Wallet
          </h1>
          <p className="text-gray-600 mb-6">
            Please connect your wallet to view property details
          </p>
          <Link href="/" className="btn btn-primary">
            Back to Properties
          </Link>
        </div>
      </div>
    )
  }

  if (isLoading) {
    return (
      <div className="min-h-screen bg-gray-50">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
          <div className="animate-pulse">
            <div className="h-8 bg-gray-200 rounded w-1/4 mb-6" />
            <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
              <div className="lg:col-span-2 space-y-6">
                <div className="h-96 bg-gray-200 rounded-xl" />
                <div className="space-y-4">
                  <div className="h-6 bg-gray-200 rounded w-3/4" />
                  <div className="h-4 bg-gray-200 rounded" />
                  <div className="h-4 bg-gray-200 rounded" />
                </div>
              </div>
              <div className="space-y-6">
                <div className="h-64 bg-gray-200 rounded-xl" />
                <div className="h-48 bg-gray-200 rounded-xl" />
              </div>
            </div>
          </div>
        </div>
      </div>
    )
  }

  if (error || !property) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="text-center">
          <div className="text-error-600 mb-4">
            <svg className="w-12 h-12 mx-auto" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.876c1.114 0 2.276-.954 2.276-2.22 0-.394-.145-.766-.4-1.09L13.814 4.09C13.56 3.766 13.137 3.5 12.676 3.5s-.884.266-1.138.59L2.538 15.69c-.255.324-.4.696-.4 1.09 0 1.266 1.162 2.22 2.276 2.22z" />
            </svg>
          </div>
          <h1 className="text-2xl font-bold text-gray-900 mb-4">
            Property Not Found
          </h1>
          <p className="text-gray-600 mb-6">
            The property you're looking for doesn't exist or couldn't be loaded.
          </p>
          <Link href="/" className="btn btn-primary">
            Back to Properties
          </Link>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gray-50">
      {/* Header */}
      <header className="bg-white shadow-sm border-b border-gray-200">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex items-center h-16">
            <Link href="/" className="flex items-center text-primary-600 hover:text-primary-700">
              <svg className="w-5 h-5 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 19l-7-7m0 0l7-7m-7 7h18" />
              </svg>
              Back to Properties
            </Link>
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-8">
          {/* Property Details */}
          <div className="lg:col-span-2 space-y-6">
            {/* Property Header */}
            <div>
              <div className="flex items-center gap-3 mb-3">
                <h1 className="text-3xl font-bold text-gray-900">{property.name}</h1>
                <span className={`badge ${property.isActive ? 'badge-success' : 'badge-gray'}`}>
                  {property.isActive ? 'Active' : 'Inactive'}
                </span>
              </div>
              <p className="text-lg text-gray-600">{property.location}</p>
            </div>

            {/* Property Images */}
            <div className="card overflow-hidden">
              <div className="relative h-96">
                <Image
                  src={property.images[0] || '/placeholder-property.svg'}
                  alt={property.name}
                  fill
                  className="object-cover"
                />
              </div>
              {property.images.length > 1 && (
                <div className="p-4">
                  <div className="grid grid-cols-4 gap-2">
                    {property.images.slice(1, 5).map((image, index) => (
                      <div key={index} className="relative h-20 rounded-lg overflow-hidden">
                        <Image
                          src={image}
                          alt={`${property.name} - Image ${index + 2}`}
                          fill
                          className="object-cover"
                        />
                      </div>
                    ))}
                  </div>
                </div>
              )}
            </div>

            {/* Property Info */}
            <div className="card">
              <div className="card-header">
                <h2 className="text-xl font-semibold">Property Information</h2>
              </div>
              <div className="card-body space-y-4">
                <p className="text-gray-700">{property.description}</p>
                
                <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
                  {property.metadata.bedrooms && (
                    <div className="text-center">
                      <div className="text-2xl font-bold text-primary-600">
                        {property.metadata.bedrooms}
                      </div>
                      <div className="text-sm text-gray-600">Bedrooms</div>
                    </div>
                  )}
                  {property.metadata.bathrooms && (
                    <div className="text-center">
                      <div className="text-2xl font-bold text-primary-600">
                        {property.metadata.bathrooms}
                      </div>
                      <div className="text-sm text-gray-600">Bathrooms</div>
                    </div>
                  )}
                  {property.metadata.squareFeet && (
                    <div className="text-center">
                      <div className="text-2xl font-bold text-primary-600">
                        {property.metadata.squareFeet.toLocaleString()}
                      </div>
                      <div className="text-sm text-gray-600">Sq Ft</div>
                    </div>
                  )}
                  {property.metadata.yearBuilt && (
                    <div className="text-center">
                      <div className="text-2xl font-bold text-primary-600">
                        {property.metadata.yearBuilt}
                      </div>
                      <div className="text-sm text-gray-600">Year Built</div>
                    </div>
                  )}
                </div>

                <div className="grid grid-cols-1 md:grid-cols-2 gap-4 pt-4 border-t">
                  <div>
                    <span className="text-sm text-gray-600">Property Type</span>
                    <p className="font-medium">{property.metadata.propertyType}</p>
                  </div>
                  <div>
                    <span className="text-sm text-gray-600">Expected Annual Yield</span>
                    <p className="font-medium text-success-600">{property.expectedYield}%</p>
                  </div>
                </div>
              </div>
            </div>

            {/* Legal Documents */}
            {property.documents.length > 0 && (
              <div className="card">
                <div className="card-header">
                  <h2 className="text-xl font-semibold">Legal Documents</h2>
                </div>
                <div className="card-body">
                  <div className="space-y-2">
                    {property.documents.map((doc, index) => (
                      <a
                        key={index}
                        href={doc}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="flex items-center p-3 border border-gray-200 rounded-lg hover:bg-gray-50 transition-colors"
                      >
                        <svg className="w-5 h-5 text-gray-400 mr-3" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                        </svg>
                        <span className="text-sm">Document {index + 1}</span>
                        <svg className="w-4 h-4 text-gray-400 ml-auto" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14" />
                        </svg>
                      </a>
                    ))}
                  </div>
                </div>
              </div>
            )}
          </div>

          {/* Sidebar */}
          <div className="space-y-6">
            {/* Purchase Calculator */}
            <PurchaseCalculator
              property={property}
              onPurchase={async (quantity, maxPrice) => {
                await purchaseMutation.mutateAsync({ quantity, maxPrice })
              }}
              isPurchasing={purchaseMutation.isPending}
            />

            {/* User Shares */}
            <UserShares
              propertyId={propertyId}
              userTokens={totalUserShares}
              totalShares={property.totalTokens}
              property={property}
            />

            {/* Property Stats */}
            <div className="card">
              <div className="card-header">
                <h3 className="text-lg font-semibold">Property Statistics</h3>
              </div>
              <div className="card-body space-y-3">
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Total Shares</span>
                  <span className="font-medium">{property.totalTokens.toLocaleString()}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Available Shares</span>
                  <span className="font-medium">{property.availableTokens.toLocaleString()}</span>
                </div>
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Shares Sold</span>
                  <span className="font-medium">
                    {(property.totalTokens - property.availableTokens).toLocaleString()}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-sm text-gray-600">Price per Share</span>
                  <span className="font-medium">
                    {blockchainService.formatTokenAmount(property.pricePerToken)} ANDR
                  </span>
                </div>
                <div className="pt-2 border-t">
                  <div className="flex justify-between mb-1">
                    <span className="text-sm text-gray-600">Funding Progress</span>
                    <span className="text-sm font-medium">
                      {(((property.totalTokens - property.availableTokens) / property.totalTokens) * 100).toFixed(1)}%
                    </span>
                  </div>
                  <div className="w-full bg-gray-200 rounded-full h-2">
                    <div 
                      className="bg-primary-600 h-2 rounded-full transition-all duration-300"
                      style={{ 
                        width: `${((property.totalTokens - property.availableTokens) / property.totalTokens) * 100}%` 
                      }}
                    />
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </main>
    </div>
  )
}
