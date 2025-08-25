'use client'

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query'
import { blockchainService } from '@/lib/blockchain'
import { useAppStore } from '@/lib/store'
import { useState, useEffect, useMemo } from 'react'
import Image from 'next/image'
import Link from 'next/link'
import { useParams, useRouter } from 'next/navigation'

export default function SellTokens() {
  const params = useParams()
  const router = useRouter()
  const queryClient = useQueryClient()
  const { wallet } = useAppStore()
  const tokenId = params.tokenId as string

  const [sharesForSale, setSharesForSale] = useState(1)
  const [pricePerShare, setPricePerShare] = useState('')
  const [isSubmitting, setIsSubmitting] = useState(false)

  // Initialize blockchain service
  useEffect(() => {
    if (wallet.isConnected && wallet.address) {
      blockchainService.connect(wallet.address).catch(console.error)
    }
  }, [wallet.isConnected, wallet.address])

  // Fetch user tokens to find the specific token
  const { data: userTokens = [], isLoading: tokensLoading } = useQuery({
    queryKey: ['userTokens', wallet.address],
    queryFn: () => blockchainService.getUserTokens(),
    enabled: wallet.isConnected && !!wallet.address,
  })

  // Find the specific token
  const token = userTokens.find(t => t.tokenId === tokenId)

  // Fetch property data if token is found
  const { data: property, isLoading: propertyLoading } = useQuery({
    queryKey: ['property', token?.propertyId],
    queryFn: () => blockchainService.getProperty(token!.propertyId),
    enabled: !!token?.propertyId,
  })

  // Fetch existing marketplace listings for this property
  const { data: marketplaceListings = [] } = useQuery({
    queryKey: ['marketplaceListings', token?.propertyId],
    queryFn: () => blockchainService.getMarketplaceListings(token!.propertyId),
    enabled: !!token?.propertyId,
  })

  // Create listing mutation
  const createListingMutation = useMutation({
    mutationFn: async ({ price, shares }: { price: string; shares: number }) => {
      const priceInMicroTokens = blockchainService.parseTokenAmount(price)
      return blockchainService.createMarketplaceListing(tokenId, priceInMicroTokens, shares)
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['marketplaceListings'] })
      queryClient.invalidateQueries({ queryKey: ['userTokens'] })
      router.push(`/property/${token?.propertyId}`)
    },
  })

  const originalPricePerShare = useMemo(() => {
    if (!token) return 0
    return parseFloat(blockchainService.formatTokenAmount(token.purchasePrice)) / token.sharesOwned
  }, [token])

  const currentMarketPrice = useMemo(() => {
    if (!property) return 0
    return parseFloat(blockchainService.formatTokenAmount(property.pricePerToken))
  }, [property])

  const totalSalePrice = useMemo(() => {
    const price = parseFloat(pricePerShare) || 0
    return price * sharesForSale
  }, [pricePerShare, sharesForSale])

  const profitLoss = useMemo(() => {
    const salePrice = parseFloat(pricePerShare) || 0
    return ((salePrice - originalPricePerShare) / originalPricePerShare) * 100
  }, [pricePerShare, originalPricePerShare])

  const canCreateListing = useMemo(() => {
    return (
      sharesForSale > 0 &&
      sharesForSale <= (token?.sharesOwned || 0) &&
      parseFloat(pricePerShare) > 0 &&
      !isSubmitting
    )
  }, [sharesForSale, token?.sharesOwned, pricePerShare, isSubmitting])

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!canCreateListing) return

    setIsSubmitting(true)
    try {
      await createListingMutation.mutateAsync({
        price: pricePerShare,
        shares: sharesForSale,
      })
    } catch (error) {
      console.error('Failed to create listing:', error)
    } finally {
      setIsSubmitting(false)
    }
  }

  if (!wallet.isConnected) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">
            Connect Your Wallet
          </h1>
          <p className="text-gray-600 mb-6">
            Please connect your wallet to list tokens for sale
          </p>
          <Link href="/" className="btn btn-primary">
            Back to Properties
          </Link>
        </div>
      </div>
    )
  }

  if (tokensLoading || propertyLoading) {
    return (
      <div className="min-h-screen bg-gray-50">
        <div className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
          <div className="animate-pulse">
            <div className="h-8 bg-gray-200 rounded w-1/4 mb-6" />
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
              <div className="space-y-6">
                <div className="h-64 bg-gray-200 rounded-xl" />
                <div className="h-48 bg-gray-200 rounded-xl" />
              </div>
              <div className="h-96 bg-gray-200 rounded-xl" />
            </div>
          </div>
        </div>
      </div>
    )
  }

  if (!token) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="text-center">
          <div className="text-error-600 mb-4">
            <svg className="w-12 h-12 mx-auto" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.876c1.114 0 2.276-.954 2.276-2.22 0-.394-.145-.766-.4-1.09L13.814 4.09C13.56 3.766 13.137 3.5 12.676 3.5s-.884.266-1.138.59L2.538 15.69c-.255.324-.4.696-.4 1.09 0 1.266 1.162 2.22 2.276 2.22z" />
            </svg>
          </div>
          <h1 className="text-2xl font-bold text-gray-900 mb-4">
            Token Not Found
          </h1>
          <p className="text-gray-600 mb-6">
            You don't own this token or it doesn't exist.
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
            <Link 
              href={`/property/${token.propertyId}`} 
              className="flex items-center text-primary-600 hover:text-primary-700"
            >
              <svg className="w-5 h-5 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 19l-7-7m0 0l7-7m-7 7h18" />
              </svg>
              Back to Property
            </Link>
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        <div className="mb-8">
          <h1 className="text-3xl font-bold text-gray-900 mb-2">
            List Shares for Sale
          </h1>
          <p className="text-gray-600">
            Create a marketplace listing for your property shares
          </p>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
          {/* Property & Token Info */}
          <div className="space-y-6">
            {/* Property Card */}
            {property && (
              <div className="card">
                <div className="card-header">
                  <h2 className="text-xl font-semibold">Property Details</h2>
                </div>
                <div className="card-body">
                  <div className="flex gap-4">
                    <div className="relative w-24 h-24 rounded-lg overflow-hidden flex-shrink-0">
                      <Image
                        src={property.images[0] || '/placeholder-property.svg'}
                        alt={property.name}
                        fill
                        className="object-cover"
                      />
                    </div>
                    <div className="flex-1">
                      <h3 className="font-semibold text-lg text-gray-900 mb-1">
                        {property.name}
                      </h3>
                      <p className="text-sm text-gray-600 mb-2">{property.location}</p>
                      <div className="flex items-center gap-4 text-sm">
                        <span className="text-gray-600">
                          Current Price: 
                          <span className="font-medium ml-1">
                            {currentMarketPrice.toFixed(6)} ANDR
                          </span>
                        </span>
                        <span className="text-gray-600">
                          Yield: 
                          <span className="font-medium text-success-600 ml-1">
                            {property.expectedYield}%
                          </span>
                        </span>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            )}

            {/* Your Investment */}
            <div className="card">
              <div className="card-header">
                <h2 className="text-xl font-semibold">Your Investment</h2>
              </div>
              <div className="card-body space-y-4">
                <div className="grid grid-cols-2 gap-4">
                  <div>
                    <span className="text-sm text-gray-600">Shares Owned</span>
                    <p className="text-2xl font-bold text-primary-600">{token.sharesOwned}</p>
                  </div>
                  <div>
                    <span className="text-sm text-gray-600">Purchase Date</span>
                    <p className="font-medium">
                      {new Date(token.purchaseDate).toLocaleDateString()}
                    </p>
                  </div>
                </div>
                
                <div className="grid grid-cols-2 gap-4 pt-4 border-t">
                  <div>
                    <span className="text-sm text-gray-600">Original Price/Share</span>
                    <p className="font-medium">{originalPricePerShare.toFixed(6)} ANDR</p>
                  </div>
                  <div>
                    <span className="text-sm text-gray-600">Total Investment</span>
                    <p className="font-medium">
                      {blockchainService.formatTokenAmount(token.purchasePrice)} ANDR
                    </p>
                  </div>
                </div>
              </div>
            </div>

            {/* Market Activity */}
            {marketplaceListings.length > 0 && (
              <div className="card">
                <div className="card-header">
                  <h2 className="text-xl font-semibold">Current Market Listings</h2>
                </div>
                <div className="card-body">
                  <div className="space-y-2 max-h-48 overflow-y-auto">
                    {marketplaceListings.slice(0, 5).map((listing, index) => (
                      <div key={index} className="flex justify-between items-center p-2 bg-gray-50 rounded">
                        <div>
                          <span className="text-sm font-medium">{listing.sharesForSale} shares</span>
                          <span className="text-xs text-gray-600 ml-2">
                            by {listing.seller.slice(0, 8)}...{listing.seller.slice(-6)}
                          </span>
                        </div>
                        <span className="text-sm font-medium">
                          {blockchainService.formatTokenAmount(listing.price)} ANDR
                        </span>
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            )}
          </div>

          {/* Listing Form */}
          <div className="card">
            <div className="card-header">
              <h2 className="text-xl font-semibold">Create Listing</h2>
            </div>
            <div className="card-body">
              <form onSubmit={handleSubmit} className="space-y-6">
                <div>
                  <label className="label">Number of shares to sell</label>
                  <div className="flex gap-2">
                    <input
                      type="number"
                      min="1"
                      max={token.sharesOwned}
                      value={sharesForSale}
                      onChange={(e) => setSharesForSale(Math.max(1, parseInt(e.target.value) || 1))}
                      className="input flex-1"
                      required
                    />
                    <button
                      type="button"
                      onClick={() => setSharesForSale(Math.min(10, token.sharesOwned))}
                      className="btn btn-outline text-sm px-3"
                    >
                      10
                    </button>
                    <button
                      type="button"
                      onClick={() => setSharesForSale(token.sharesOwned)}
                      className="btn btn-outline text-sm px-3"
                    >
                      All
                    </button>
                  </div>
                  <p className="text-xs text-gray-500 mt-1">
                    You own {token.sharesOwned} shares
                  </p>
                </div>

                <div>
                  <label className="label">Price per share (ANDR)</label>
                  <input
                    type="number"
                    step="0.000001"
                    min="0.000001"
                    value={pricePerShare}
                    onChange={(e) => setPricePerShare(e.target.value)}
                    className="input"
                    placeholder="0.000000"
                    required
                  />
                  <div className="flex justify-between text-xs text-gray-500 mt-1">
                    <span>Current market: {currentMarketPrice.toFixed(6)} ANDR</span>
                    <span>Your avg: {originalPricePerShare.toFixed(6)} ANDR</span>
                  </div>
                </div>

                {/* Quick Price Options */}
                <div>
                  <label className="label">Quick price options</label>
                  <div className="grid grid-cols-3 gap-2">
                    <button
                      type="button"
                      onClick={() => setPricePerShare(originalPricePerShare.toString())}
                      className="btn btn-outline text-sm"
                    >
                      Break Even
                    </button>
                    <button
                      type="button"
                      onClick={() => setPricePerShare(currentMarketPrice.toString())}
                      className="btn btn-outline text-sm"
                    >
                      Market Price
                    </button>
                    <button
                      type="button"
                      onClick={() => setPricePerShare((currentMarketPrice * 1.05).toString())}
                      className="btn btn-outline text-sm"
                    >
                      +5% Premium
                    </button>
                  </div>
                </div>

                {/* Summary */}
                <div className="border-t pt-4 space-y-3">
                  <div className="flex justify-between">
                    <span className="text-sm text-gray-600">Total sale value:</span>
                    <span className="font-medium">{totalSalePrice.toFixed(6)} ANDR</span>
                  </div>
                  
                  {pricePerShare && (
                    <div className="flex justify-between">
                      <span className="text-sm text-gray-600">Profit/Loss per share:</span>
                      <span className={`font-medium ${
                        profitLoss >= 0 ? 'text-success-600' : 'text-error-600'
                      }`}>
                        {profitLoss >= 0 ? '+' : ''}{profitLoss.toFixed(2)}%
                      </span>
                    </div>
                  )}

                  <div className="bg-blue-50 p-3 rounded-lg">
                    <p className="text-xs text-blue-700">
                      <span className="font-medium">Note:</span> Once listed, your shares will be 
                      available for purchase by other investors. You can cancel the listing at any time 
                      if it hasn't been purchased yet.
                    </p>
                  </div>
                </div>

                <button
                  type="submit"
                  disabled={!canCreateListing}
                  className="btn btn-primary w-full"
                >
                  {isSubmitting ? 'Creating Listing...' : 'Create Listing'}
                </button>
              </form>
            </div>
          </div>
        </div>
      </main>
    </div>
  )
}
