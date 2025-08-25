'use client'

import { useQuery } from '@tanstack/react-query'
import { blockchainService, Property } from '@/lib/blockchain'
import { useAppStore } from '@/lib/store'
import { useEffect, useState } from 'react'
import Image from 'next/image'
import Link from 'next/link'
import { isDemoMode } from '@/lib/demo'

interface PropertyCardProps {
  property: Property
  userTokens?: number
}

function PropertyCard({ property, userTokens = 0 }: PropertyCardProps) {
  const availabilityPercentage = ((property.totalTokens - property.availableTokens) / property.totalTokens) * 100

  return (
    <Link href={`/property/${property.id}`} className="block">
      <div className="card hover:shadow-premium transition-shadow duration-300 group">
        <div className="relative h-48 overflow-hidden">
          <Image
            src={property.images[0] || '/placeholder-property.svg'}
            alt={property.name}
            fill
            className="object-cover group-hover:scale-105 transition-transform duration-300"
          />
          <div className="absolute top-3 right-3">
            <span className={`badge ${property.isActive ? 'badge-success' : 'badge-gray'}`}>
              {property.isActive ? 'Active' : 'Inactive'}
            </span>
          </div>
          {userTokens > 0 && (
            <div className="absolute top-3 left-3">
              <span className="badge badge-primary">
                You own {userTokens} shares
              </span>
            </div>
          )}
        </div>
        
        <div className="card-body">
          <h3 className="text-lg font-semibold text-gray-900 mb-1 group-hover:text-primary-600 transition-colors">
            {property.name}
          </h3>
          <p className="text-sm text-gray-600 mb-3">{property.location}</p>
          
          <div className="space-y-3">
            <div className="flex justify-between items-center">
              <span className="text-sm text-gray-600">Price per share</span>
              <span className="font-semibold text-primary-600">
                {blockchainService.formatTokenAmount(property.pricePerToken)} ANDR
              </span>
            </div>
            
            <div className="flex justify-between items-center">
              <span className="text-sm text-gray-600">Expected yield</span>
              <span className="font-semibold text-success-600">{property.expectedYield}%</span>
            </div>
            
            <div>
              <div className="flex justify-between items-center mb-1">
                <span className="text-sm text-gray-600">Availability</span>
                <span className="text-sm font-medium">
                  {property.availableTokens} / {property.totalTokens} shares
                </span>
              </div>
              <div className="w-full bg-gray-200 rounded-full h-2">
                <div 
                  className="bg-primary-600 h-2 rounded-full transition-all duration-300"
                  style={{ width: `${availabilityPercentage}%` }}
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </Link>
  )
}

function WalletConnect() {
  const { wallet, connectWallet, disconnectWallet, isLoading, error } = useAppStore()
  const [isDemo, setIsDemo] = useState(false)

  useEffect(() => {
    setIsDemo(isDemoMode())
  }, [])

  const handleConnect = async () => {
    if (isDemoMode()) {
      // Auto-connect in demo mode
      const demoAddress = 'demo_address_' + Math.random().toString(36).substr(2, 9)
      // Simulate successful connection for demo
      console.log('Demo mode: simulating wallet connection')
      return
    }
    await connectWallet()
  }

  return (
    <div className="flex items-center gap-4">
      {isDemo && (
        <div className="bg-blue-50 border border-blue-200 rounded px-3 py-1">
          <span className="text-xs text-blue-800 font-medium">🎬 Demo Mode</span>
        </div>
      )}
      
      {error && !isDemo && (
        <div className="text-sm text-error-600 bg-error-50 px-3 py-1 rounded-md">
          {error}
        </div>
      )}
      
      {wallet.isConnected || isDemo ? (
        <div className="flex items-center gap-3">
          <div className="text-sm">
            <span className="text-gray-600">Connected: </span>
            <span className="font-mono text-xs">
              {isDemo ? 'demo_addr...' : `${wallet.address.slice(0, 8)}...${wallet.address.slice(-6)}`}
            </span>
          </div>
          <button
            onClick={disconnectWallet}
            className="btn btn-outline text-sm"
          >
            Disconnect
          </button>
        </div>
      ) : (
        <button
          onClick={handleConnect}
          disabled={isLoading}
          className="btn btn-primary"
        >
          {isLoading ? 'Connecting...' : 'Connect Keplr'}
        </button>
      )}
    </div>
  )
}

export default function PropertyCatalog() {
  const { wallet } = useAppStore()
  const [searchTerm, setSearchTerm] = useState('')
  const [filter, setFilter] = useState<'all' | 'available' | 'owned'>('all')
  const [isDemo, setIsDemo] = useState(false)

  useEffect(() => {
    setIsDemo(isDemoMode())
  }, [])

  // Initialize blockchain service when wallet connects or in demo mode
  useEffect(() => {
    if (wallet.isConnected && wallet.address) {
      blockchainService.connect(wallet.address).catch(console.error)
    }
  }, [wallet.isConnected, wallet.address])

  // Fetch properties (works in demo mode automatically)
  const { data: properties = [], isLoading: propertiesLoading, error: propertiesError } = useQuery({
    queryKey: ['properties'],
    queryFn: () => blockchainService.getProperties(),
    enabled: wallet.isConnected || isDemo,
  })

  // Fetch user tokens (works in demo mode automatically)
  const { data: userTokens = [] } = useQuery({
    queryKey: ['userTokens', wallet.address],
    queryFn: () => blockchainService.getUserTokens(),
    enabled: (wallet.isConnected && !!wallet.address) || isDemo,
  })

  // Create a map of property ID to user token count
  const userTokenMap = userTokens.reduce((acc, token) => {
    acc[token.propertyId] = (acc[token.propertyId] || 0) + token.sharesOwned
    return acc
  }, {} as Record<string, number>)

  // Filter properties
  const filteredProperties = properties.filter(property => {
    const matchesSearch = property.name.toLowerCase().includes(searchTerm.toLowerCase()) ||
                         property.location.toLowerCase().includes(searchTerm.toLowerCase())
    
    if (!matchesSearch) return false
    
    switch (filter) {
      case 'available':
        return property.availableTokens > 0 && property.isActive
      case 'owned':
        return userTokenMap[property.id] > 0
      default:
        return true
    }
  })

  return (
    <div className="min-h-screen bg-gray-50">
      {/* Header */}
      <header className="bg-white shadow-sm border-b border-gray-200">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between items-center h-16">
            <div className="flex items-center">
              <h1 className="text-2xl font-bold text-primary-600">TokenEstate</h1>
              <span className="ml-3 text-sm text-gray-500">Fractional Real Estate</span>
            </div>
            <nav className="hidden md:flex items-center space-x-6">
              <Link href="/" className="text-gray-900 hover:text-primary-600 font-medium">
                Properties
              </Link>
              <Link href="/receipts" className="text-gray-600 hover:text-primary-600">
                My Receipts
              </Link>
              <Link href="/portfolio" className="text-gray-600 hover:text-primary-600">
                Portfolio
              </Link>
            </nav>
            <WalletConnect />
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        {!wallet.isConnected && !isDemo ? (
          <div className="text-center py-12">
            <div className="max-w-md mx-auto">
              <h2 className="text-2xl font-bold text-gray-900 mb-4">
                Connect Your Wallet
              </h2>
              <p className="text-gray-600 mb-6">
                Connect your Keplr wallet to start investing in fractional real estate, or continue in demo mode
              </p>
              <WalletConnect />
            </div>
          </div>
        ) : (
          <>
            {isDemo && (
              <div className="bg-blue-50 border border-blue-200 rounded-lg p-4 mb-6">
                <div className="flex items-start">
                  <div className="ml-3">
                    <h3 className="text-sm font-medium text-blue-800">
                      🎬 Demo Mode Active
                    </h3>
                    <div className="mt-2 text-sm text-blue-700">
                      <p>
                        For full blockchain functionality, please{' '}
                        <a 
                          href="https://chrome.google.com/webstore/detail/keplr/dmkamcknogkgcdfhhbddcghachkejeap"
                          target="_blank"
                          rel="noopener noreferrer"
                          className="underline font-medium hover:text-blue-900"
                        >
                          install the Keplr wallet extension
                        </a>{' '}
                        and connect to the Andromeda testnet.
                      </p>
                      <p className="mt-1">
                        Currently showing demo data for presentation purposes.
                      </p>
                    </div>
                  </div>
                </div>
              </div>
            )}
            {/* Filters and Search */}
            <div className="flex flex-col sm:flex-row gap-4 mb-8">
              <div className="flex-1">
                <input
                  type="text"
                  placeholder="Search properties by name or location..."
                  value={searchTerm}
                  onChange={(e) => setSearchTerm(e.target.value)}
                  className="input w-full"
                />
              </div>
              <div className="flex gap-2">
                <button
                  onClick={() => setFilter('all')}
                  className={`btn ${filter === 'all' ? 'btn-primary' : 'btn-outline'}`}
                >
                  All Properties
                </button>
                <button
                  onClick={() => setFilter('available')}
                  className={`btn ${filter === 'available' ? 'btn-primary' : 'btn-outline'}`}
                >
                  Available
                </button>
                <button
                  onClick={() => setFilter('owned')}
                  className={`btn ${filter === 'owned' ? 'btn-primary' : 'btn-outline'}`}
                >
                  My Properties
                </button>
              </div>
            </div>

            {/* Properties Grid */}
            {propertiesLoading ? (
              <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                {[...Array(6)].map((_, i) => (
                  <div key={i} className="card animate-pulse">
                    <div className="h-48 bg-gray-200" />
                    <div className="card-body space-y-3">
                      <div className="h-4 bg-gray-200 rounded w-3/4" />
                      <div className="h-3 bg-gray-200 rounded w-1/2" />
                      <div className="space-y-2">
                        <div className="h-3 bg-gray-200 rounded" />
                        <div className="h-3 bg-gray-200 rounded" />
                        <div className="h-2 bg-gray-200 rounded" />
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            ) : propertiesError ? (
              <div className="text-center py-12">
                <div className="text-error-600 mb-4">
                  <svg className="w-12 h-12 mx-auto" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.876c1.114 0 2.276-.954 2.276-2.22 0-.394-.145-.766-.4-1.09L13.814 4.09C13.56 3.766 13.137 3.5 12.676 3.5s-.884.266-1.138.59L2.538 15.69c-.255.324-.4.696-.4 1.09 0 1.266 1.162 2.22 2.276 2.22z" />
                  </svg>
                </div>
                <h3 className="text-lg font-medium text-gray-900 mb-2">
                  Failed to load properties
                </h3>
                <p className="text-gray-600">
                  There was an error loading the property catalog. Please try again.
                </p>
              </div>
            ) : filteredProperties.length === 0 ? (
              <div className="text-center py-12">
                <div className="text-gray-400 mb-4">
                  <svg className="w-12 h-12 mx-auto" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 21V5a2 2 0 00-2-2H7a2 2 0 00-2 2v16m14 0h2m-2 0h-5m-9 0H3m2 0h5M9 7h1m-1 4h1m4-4h1m-1 4h1m-5 10v-5a1 1 0 011-1h2a1 1 0 011 1v5m-4 0h4" />
                  </svg>
                </div>
                <h3 className="text-lg font-medium text-gray-900 mb-2">
                  No properties found
                </h3>
                <p className="text-gray-600">
                  {searchTerm || filter !== 'all' 
                    ? 'Try adjusting your search or filters.' 
                    : 'Properties will appear here once they are available.'}
                </p>
              </div>
            ) : (
              <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                {filteredProperties.map(property => (
                  <PropertyCard
                    key={property.id}
                    property={property}
                    userTokens={userTokenMap[property.id]}
                  />
                ))}
              </div>
            )}
          </>
        )}
      </main>
    </div>
  )
}
