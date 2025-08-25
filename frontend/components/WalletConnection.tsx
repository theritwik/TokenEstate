'use client'

import { useState, useEffect } from 'react'
import { blockchainService } from '@/lib/blockchain'
import { isDemoMode } from '@/lib/demo'

interface WalletConnectionProps {
  onConnect?: (address: string, isDemo: boolean) => void
}

export default function WalletConnection({ onConnect }: WalletConnectionProps) {
  const [isConnected, setIsConnected] = useState(false)
  const [address, setAddress] = useState('')
  const [isDemo, setIsDemo] = useState(false)
  const [isConnecting, setIsConnecting] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    // Check if we're in demo mode on component mount
    const demoMode = isDemoMode()
    setIsDemo(demoMode)
    
    if (demoMode) {
      // Auto-connect in demo mode
      const demoAddress = 'demo_address_' + Math.random().toString(36).substr(2, 9)
      setAddress(demoAddress)
      setIsConnected(true)
      onConnect?.(demoAddress, true)
    }
  }, [onConnect])

  const connectWallet = async () => {
    setIsConnecting(true)
    setError(null)

    try {
      if (isDemoMode()) {
        // Demo mode connection
        const demoAddress = 'demo_address_' + Math.random().toString(36).substr(2, 9)
        setAddress(demoAddress)
        setIsConnected(true)
        setIsDemo(true)
        onConnect?.(demoAddress, true)
        return
      }

      // Check if Keplr is available
      if (!window.keplr) {
        throw new Error('Keplr wallet not found. Please install the Keplr browser extension.')
      }

      // Try to get Keplr accounts
      const chainId = 'elgafar-1' // Andromeda testnet
      await window.keplr.enable(chainId)
      
      const offlineSigner = window.keplr.getOfflineSigner(chainId)
      const accounts = await offlineSigner.getAccounts()
      
      if (accounts.length === 0) {
        throw new Error('No accounts found in Keplr wallet')
      }

      const userAddress = accounts[0].address
      
      // Connect to blockchain service
      const result = await blockchainService.connect(userAddress)
      
      setAddress(userAddress)
      setIsConnected(true)
      setIsDemo(result.isDemo || false)
      onConnect?.(userAddress, result.isDemo || false)

    } catch (err: any) {
      console.error('Wallet connection error:', err)
      setError(err.message || 'Failed to connect wallet')
      
      // Fallback to demo mode on any error
      const demoAddress = 'demo_address_' + Math.random().toString(36).substr(2, 9)
      setAddress(demoAddress)
      setIsConnected(true)
      setIsDemo(true)
      onConnect?.(demoAddress, true)
    } finally {
      setIsConnecting(false)
    }
  }

  const disconnectWallet = () => {
    setIsConnected(false)
    setAddress('')
    setIsDemo(false)
    setError(null)
  }

  if (isConnected) {
    return (
      <div className="flex items-center space-x-4">
        <div className="flex items-center space-x-2">
          <div className={`w-3 h-3 rounded-full ${isDemo ? 'bg-blue-500' : 'bg-green-500'}`}></div>
          <span className="text-sm font-medium">
            {isDemo ? 'Demo Mode' : 'Connected'}
          </span>
          <span className="text-sm text-gray-500">
            {address.slice(0, 8)}...{address.slice(-4)}
          </span>
        </div>
        <button
          onClick={disconnectWallet}
          className="px-3 py-1 text-sm text-red-600 hover:text-red-800 border border-red-300 rounded hover:border-red-400 transition-colors"
        >
          Disconnect
        </button>
      </div>
    )
  }

  return (
    <div className="flex flex-col space-y-4">
      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-3">
          <p className="text-sm text-red-800">{error}</p>
        </div>
      )}
      
      <button
        onClick={connectWallet}
        disabled={isConnecting}
        className="px-6 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
      >
        {isConnecting ? (
          <span className="flex items-center space-x-2">
            <svg className="animate-spin h-4 w-4" viewBox="0 0 24 24">
              <circle cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" fill="none" strokeLinecap="round" strokeDasharray="32 32"></circle>
            </svg>
            <span>Connecting...</span>
          </span>
        ) : (
          'Connect Wallet'
        )}
      </button>
      
      {isDemoMode() && (
        <div className="text-sm text-gray-600">
          <p>
            💡 <strong>Keplr not detected</strong> - Running in demo mode with sample data.
          </p>
          <p className="mt-1">
            <a 
              href="https://chrome.google.com/webstore/detail/keplr/dmkamcknogkgcdfhhbddcghachkejeap"
              target="_blank"
              rel="noopener noreferrer"
              className="text-blue-600 hover:text-blue-800 underline"
            >
              Install Keplr
            </a> for full blockchain functionality.
          </p>
        </div>
      )}
    </div>
  )
}
