'use client'

import { useQuery } from '@tanstack/react-query'
import { blockchainService, Distribution } from '@/lib/blockchain'
import { useAppStore } from '@/lib/store'
import { useEffect } from 'react'
import Link from 'next/link'

interface DistributionRowProps {
  distribution: Distribution
}

function DistributionRow({ distribution }: DistributionRowProps) {
  const getDistributionTypeColor = (type: string) => {
    switch (type) {
      case 'rental':
        return 'badge-success'
      case 'capital':
        return 'badge-primary'
      case 'bonus':
        return 'badge-warning'
      default:
        return 'badge-gray'
    }
  }

  const getDistributionTypeLabel = (type: string) => {
    switch (type) {
      case 'rental':
        return 'Rental Income'
      case 'capital':
        return 'Capital Gains'
      case 'bonus':
        return 'Bonus Distribution'
      default:
        return type
    }
  }

  const userRecipient = distribution.recipients.find(r => r.address === useAppStore.getState().wallet.address)
  const userAmount = userRecipient ? parseFloat(blockchainService.formatTokenAmount(userRecipient.amount)) : 0
  const userShares = userRecipient?.shares || 0

  return (
    <tr className="hover:bg-gray-50">
      <td className="px-6 py-4 whitespace-nowrap">
        <div className="text-sm font-medium text-gray-900">
          {new Date(distribution.distributionDate).toLocaleDateString()}
        </div>
        <div className="text-xs text-gray-500">
          {new Date(distribution.distributionDate).toLocaleTimeString()}
        </div>
      </td>
      <td className="px-6 py-4 whitespace-nowrap">
        <span className={`badge ${getDistributionTypeColor(distribution.distributionType)}`}>
          {getDistributionTypeLabel(distribution.distributionType)}
        </span>
      </td>
      <td className="px-6 py-4 whitespace-nowrap">
        <div className="text-sm text-gray-900">{distribution.propertyId}</div>
      </td>
      <td className="px-6 py-4 whitespace-nowrap text-right">
        <div className="text-sm font-medium text-gray-900">
          {userShares.toLocaleString()}
        </div>
      </td>
      <td className="px-6 py-4 whitespace-nowrap text-right">
        <div className="text-sm font-medium text-success-600">
          {userAmount.toFixed(6)} ANDR
        </div>
      </td>
      <td className="px-6 py-4 whitespace-nowrap text-right">
        <div className="text-sm font-medium text-gray-900">
          {parseFloat(blockchainService.formatTokenAmount(distribution.amount)).toFixed(6)} ANDR
        </div>
        <div className="text-xs text-gray-500">
          {distribution.recipients.length} recipients
        </div>
      </td>
      <td className="px-6 py-4 whitespace-nowrap text-right text-sm font-medium">
        <a
          href={`${process.env.NEXT_PUBLIC_EXPLORER_URL}/tx/${distribution.txHash}`}
          target="_blank"
          rel="noopener noreferrer"
          className="text-primary-600 hover:text-primary-900 flex items-center justify-end"
        >
          <span className="mr-1">View</span>
          <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14" />
          </svg>
        </a>
      </td>
    </tr>
  )
}

export default function Receipts() {
  const { wallet } = useAppStore()

  // Initialize blockchain service
  useEffect(() => {
    if (wallet.isConnected && wallet.address) {
      blockchainService.connect(wallet.address).catch(console.error)
    }
  }, [wallet.isConnected, wallet.address])

  // Fetch user distributions
  const { data: distributions = [], isLoading, error } = useQuery({
    queryKey: ['userDistributions', wallet.address],
    queryFn: () => blockchainService.getUserDistributions(),
    enabled: wallet.isConnected && !!wallet.address,
  })

  // Calculate totals
  const totalReceived = distributions.reduce((sum, dist) => {
    const userRecipient = dist.recipients.find(r => r.address === wallet.address)
    if (userRecipient) {
      return sum + parseFloat(blockchainService.formatTokenAmount(userRecipient.amount))
    }
    return sum
  }, 0)

  const distributionsByType = distributions.reduce((acc, dist) => {
    const userRecipient = dist.recipients.find(r => r.address === wallet.address)
    if (userRecipient) {
      const amount = parseFloat(blockchainService.formatTokenAmount(userRecipient.amount))
      acc[dist.distributionType] = (acc[dist.distributionType] || 0) + amount
    }
    return acc
  }, {} as Record<string, number>)

  if (!wallet.isConnected) {
    return (
      <div className="min-h-screen bg-gray-50">
        {/* Header */}
        <header className="bg-white shadow-sm border-b border-gray-200">
          <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
            <div className="flex justify-between items-center h-16">
              <div className="flex items-center">
                <h1 className="text-2xl font-bold text-primary-600">TokenEstate</h1>
                <span className="ml-3 text-sm text-gray-500">Distribution Receipts</span>
              </div>
              <nav className="hidden md:flex items-center space-x-6">
                <Link href="/" className="text-gray-600 hover:text-primary-600">
                  Properties
                </Link>
                <Link href="/receipts" className="text-gray-900 hover:text-primary-600 font-medium">
                  My Receipts
                </Link>
                <Link href="/portfolio" className="text-gray-600 hover:text-primary-600">
                  Portfolio
                </Link>
              </nav>
            </div>
          </div>
        </header>

        <div className="flex items-center justify-center min-h-[calc(100vh-4rem)]">
          <div className="text-center">
            <h2 className="text-2xl font-bold text-gray-900 mb-4">
              Connect Your Wallet
            </h2>
            <p className="text-gray-600 mb-6">
              Connect your wallet to view your distribution receipts
            </p>
            <Link href="/" className="btn btn-primary">
              Back to Properties
            </Link>
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="min-h-screen bg-gray-50">
      {/* Header */}
      <header className="bg-white shadow-sm border-b border-gray-200">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex justify-between items-center h-16">
            <div className="flex items-center">
              <h1 className="text-2xl font-bold text-primary-600">TokenEstate</h1>
              <span className="ml-3 text-sm text-gray-500">Distribution Receipts</span>
            </div>
            <nav className="hidden md:flex items-center space-x-6">
              <Link href="/" className="text-gray-600 hover:text-primary-600">
                Properties
              </Link>
              <Link href="/receipts" className="text-gray-900 hover:text-primary-600 font-medium">
                My Receipts
              </Link>
              <Link href="/portfolio" className="text-gray-600 hover:text-primary-600">
                Portfolio
              </Link>
            </nav>
            <div className="text-sm">
              <span className="text-gray-600">Connected: </span>
              <span className="font-mono text-xs">
                {wallet.address.slice(0, 8)}...{wallet.address.slice(-6)}
              </span>
            </div>
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        {/* Summary Cards */}
        <div className="grid grid-cols-1 md:grid-cols-4 gap-6 mb-8">
          <div className="card">
            <div className="card-body text-center">
              <div className="text-2xl font-bold text-primary-600 mb-1">
                {totalReceived.toFixed(6)}
              </div>
              <div className="text-sm text-gray-600">Total Received (ANDR)</div>
            </div>
          </div>
          
          <div className="card">
            <div className="card-body text-center">
              <div className="text-2xl font-bold text-success-600 mb-1">
                {(distributionsByType.rental || 0).toFixed(6)}
              </div>
              <div className="text-sm text-gray-600">Rental Income (ANDR)</div>
            </div>
          </div>
          
          <div className="card">
            <div className="card-body text-center">
              <div className="text-2xl font-bold text-primary-600 mb-1">
                {(distributionsByType.capital || 0).toFixed(6)}
              </div>
              <div className="text-sm text-gray-600">Capital Gains (ANDR)</div>
            </div>
          </div>
          
          <div className="card">
            <div className="card-body text-center">
              <div className="text-2xl font-bold text-warning-600 mb-1">
                {(distributionsByType.bonus || 0).toFixed(6)}
              </div>
              <div className="text-sm text-gray-600">Bonus Distributions (ANDR)</div>
            </div>
          </div>
        </div>

        {/* Distributions Table */}
        <div className="card">
          <div className="card-header">
            <h2 className="text-xl font-semibold">Distribution History</h2>
            <p className="text-sm text-gray-600 mt-1">
              Complete record of all distributions received from your property investments
            </p>
          </div>
          <div className="overflow-hidden">
            {isLoading ? (
              <div className="p-12 text-center">
                <div className="inline-flex items-center">
                  <svg className="animate-spin -ml-1 mr-3 h-5 w-5 text-primary-600" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
                    <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
                    <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
                  </svg>
                  Loading distributions...
                </div>
              </div>
            ) : error ? (
              <div className="p-12 text-center">
                <div className="text-error-600 mb-4">
                  <svg className="w-12 h-12 mx-auto" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.876c1.114 0 2.276-.954 2.276-2.22 0-.394-.145-.766-.4-1.09L13.814 4.09C13.56 3.766 13.137 3.5 12.676 3.5s-.884.266-1.138.59L2.538 15.69c-.255.324-.4.696-.4 1.09 0 1.266 1.162 2.22 2.276 2.22z" />
                  </svg>
                </div>
                <h3 className="text-lg font-medium text-gray-900 mb-2">
                  Failed to load distributions
                </h3>
                <p className="text-gray-600">
                  There was an error loading your distribution history. Please try again.
                </p>
              </div>
            ) : distributions.length === 0 ? (
              <div className="p-12 text-center">
                <div className="text-gray-400 mb-4">
                  <svg className="w-12 h-12 mx-auto" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                  </svg>
                </div>
                <h3 className="text-lg font-medium text-gray-900 mb-2">
                  No distributions yet
                </h3>
                <p className="text-gray-600 mb-4">
                  You haven't received any distributions from your property investments yet. 
                  Distributions are typically made monthly based on rental income and property performance.
                </p>
                <Link href="/" className="btn btn-primary">
                  Browse Properties
                </Link>
              </div>
            ) : (
              <div className="overflow-x-auto">
                <table className="min-w-full divide-y divide-gray-200">
                  <thead className="bg-gray-50">
                    <tr>
                      <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">
                        Date
                      </th>
                      <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">
                        Type
                      </th>
                      <th className="px-6 py-3 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">
                        Property
                      </th>
                      <th className="px-6 py-3 text-right text-xs font-medium text-gray-500 uppercase tracking-wider">
                        Your Shares
                      </th>
                      <th className="px-6 py-3 text-right text-xs font-medium text-gray-500 uppercase tracking-wider">
                        Amount Received
                      </th>
                      <th className="px-6 py-3 text-right text-xs font-medium text-gray-500 uppercase tracking-wider">
                        Total Distributed
                      </th>
                      <th className="px-6 py-3 text-right text-xs font-medium text-gray-500 uppercase tracking-wider">
                        Transaction
                      </th>
                    </tr>
                  </thead>
                  <tbody className="bg-white divide-y divide-gray-200">
                    {distributions.map((distribution) => (
                      <DistributionRow
                        key={distribution.id}
                        distribution={distribution}
                      />
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </div>
        </div>
      </main>
    </div>
  )
}
