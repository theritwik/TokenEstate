'use client'

import { useState, useEffect } from 'react'
import { blockchainService } from '@/lib/blockchain'
import { isDemoMode, mockPortfolio, mockDistributions } from '@/lib/demo'

interface PropertyToken {
  tokenId: string
  propertyId: string
  owner: string
  purchasePrice: string
  purchaseDate: string
  sharesOwned: number
}

interface Distribution {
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

export default function PortfolioPage() {
  const [tokens, setTokens] = useState<PropertyToken[]>([])
  const [distributions, setDistributions] = useState<Distribution[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [isDemo, setIsDemo] = useState(false)

  useEffect(() => {
    async function loadPortfolioData() {
      try {
        setIsDemo(isDemoMode())
        
        if (isDemoMode()) {
          // Use demo data
          setTokens(mockPortfolio)
          setDistributions(mockDistributions)
        } else {
          // Try to load real data from blockchain
          const userTokens = await blockchainService.getUserTokens()
          const userDistributions = await blockchainService.getUserDistributions()
          
          setTokens(userTokens)
          setDistributions(userDistributions)
        }
      } catch (err) {
        console.error('Error loading portfolio:', err)
        setError('Failed to load portfolio data')
        // Fallback to demo data on error
        setTokens(mockPortfolio)
        setDistributions(mockDistributions)
        setIsDemo(true)
      } finally {
        setLoading(false)
      }
    }

    loadPortfolioData()
  }, [])

  const totalInvested = tokens.reduce((sum, token) => sum + parseFloat(token.purchasePrice), 0)
  const totalDistributions = distributions.reduce((sum, dist) => {
    const userShare = dist.recipients.find(r => r.address === 'demo_user_address')
    return sum + (userShare ? parseFloat(userShare.amount) : 0)
  }, 0)

  if (loading) {
    return (
      <div className="container mx-auto px-4 py-8">
        <div className="animate-pulse">
          <div className="h-8 bg-gray-300 rounded w-1/4 mb-6"></div>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8">
            {[...Array(3)].map((_, i) => (
              <div key={i} className="h-32 bg-gray-300 rounded"></div>
            ))}
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="container mx-auto px-4 py-8">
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
                  Currently showing demo portfolio data for presentation purposes.
                </p>
              </div>
            </div>
          </div>
        </div>
      )}

      <div className="flex justify-between items-center mb-8">
        <h1 className="text-3xl font-bold text-gray-900">My Portfolio</h1>
        {!isDemo && (
          <button 
            onClick={() => window.location.reload()}
            className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors"
          >
            Refresh Data
          </button>
        )}
      </div>

      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
          <p className="text-red-800">{error}</p>
        </div>
      )}

      {/* Portfolio Summary */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8">
        <div className="bg-white rounded-lg shadow p-6">
          <h3 className="text-lg font-semibold text-gray-900 mb-2">Total Invested</h3>
          <p className="text-3xl font-bold text-green-600">
            ${totalInvested.toLocaleString()}
          </p>
        </div>
        
        <div className="bg-white rounded-lg shadow p-6">
          <h3 className="text-lg font-semibold text-gray-900 mb-2">Properties Owned</h3>
          <p className="text-3xl font-bold text-blue-600">
            {tokens.length}
          </p>
        </div>
        
        <div className="bg-white rounded-lg shadow p-6">
          <h3 className="text-lg font-semibold text-gray-900 mb-2">Total Distributions</h3>
          <p className="text-3xl font-bold text-purple-600">
            ${totalDistributions.toLocaleString()}
          </p>
        </div>
      </div>

      {/* Property Holdings */}
      <div className="bg-white rounded-lg shadow mb-8">
        <div className="px-6 py-4 border-b border-gray-200">
          <h2 className="text-xl font-semibold text-gray-900">Property Holdings</h2>
        </div>
        <div className="p-6">
          {tokens.length === 0 ? (
            <div className="text-center py-8">
              <p className="text-gray-500 mb-4">No property tokens found</p>
              <a 
                href="/"
                className="inline-block px-6 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors"
              >
                Browse Properties
              </a>
            </div>
          ) : (
            <div className="overflow-x-auto">
              <table className="min-w-full">
                <thead>
                  <tr className="border-b border-gray-200">
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Property ID</th>
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Shares Owned</th>
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Purchase Price</th>
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Purchase Date</th>
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Actions</th>
                  </tr>
                </thead>
                <tbody>
                  {tokens.map((token) => (
                    <tr key={token.tokenId} className="border-b border-gray-100">
                      <td className="py-3 px-4">
                        <a 
                          href={`/property/${token.propertyId}`}
                          className="text-blue-600 hover:text-blue-800 font-medium"
                        >
                          {token.propertyId}
                        </a>
                      </td>
                      <td className="py-3 px-4">{token.sharesOwned}</td>
                      <td className="py-3 px-4">${parseFloat(token.purchasePrice).toLocaleString()}</td>
                      <td className="py-3 px-4">
                        {new Date(token.purchaseDate).toLocaleDateString()}
                      </td>
                      <td className="py-3 px-4">
                        <a 
                          href={`/sell?tokenId=${token.tokenId}`}
                          className="text-red-600 hover:text-red-800 text-sm font-medium"
                        >
                          Sell
                        </a>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      </div>

      {/* Distribution History */}
      <div className="bg-white rounded-lg shadow">
        <div className="px-6 py-4 border-b border-gray-200">
          <h2 className="text-xl font-semibold text-gray-900">Distribution History</h2>
        </div>
        <div className="p-6">
          {distributions.length === 0 ? (
            <p className="text-gray-500 text-center py-8">No distributions received yet</p>
          ) : (
            <div className="overflow-x-auto">
              <table className="min-w-full">
                <thead>
                  <tr className="border-b border-gray-200">
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Date</th>
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Property</th>
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Type</th>
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Amount</th>
                    <th className="text-left py-3 px-4 font-medium text-gray-900">Shares</th>
                  </tr>
                </thead>
                <tbody>
                  {distributions.map((dist) => {
                    const userShare = dist.recipients.find(r => r.address === 'demo_user_address')
                    if (!userShare) return null
                    
                    return (
                      <tr key={dist.id} className="border-b border-gray-100">
                        <td className="py-3 px-4">
                          {new Date(dist.distributionDate).toLocaleDateString()}
                        </td>
                        <td className="py-3 px-4">
                          <a 
                            href={`/property/${dist.propertyId}`}
                            className="text-blue-600 hover:text-blue-800 font-medium"
                          >
                            Property {dist.propertyId}
                          </a>
                        </td>
                        <td className="py-3 px-4">
                          <span className={`inline-block px-2 py-1 text-xs font-medium rounded-full ${
                            dist.distributionType === 'rental' 
                              ? 'bg-green-100 text-green-800'
                              : dist.distributionType === 'capital'
                              ? 'bg-blue-100 text-blue-800'  
                              : 'bg-purple-100 text-purple-800'
                          }`}>
                            {dist.distributionType}
                          </span>
                        </td>
                        <td className="py-3 px-4 font-medium">
                          ${parseFloat(userShare.amount).toLocaleString()}
                        </td>
                        <td className="py-3 px-4">{userShare.shares}</td>
                      </tr>
                    )
                  })}
                </tbody>
              </table>
            </div>
          )}
        </div>
      </div>
    </div>
  )
}
