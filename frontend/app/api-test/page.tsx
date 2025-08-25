'use client'

import { useState } from 'react'
import TokenEstateApiClient from '@/lib/api-test-client'

export default function ApiTestPage() {
  const [output, setOutput] = useState<string>('')
  const [isLoading, setIsLoading] = useState(false)
  
  const apiClient = new TokenEstateApiClient()

  const addToOutput = (message: string) => {
    setOutput(prev => prev + message + '\n')
  }

  const clearOutput = () => {
    setOutput('')
  }

  const runTest = async (testName: string, testFn: () => Promise<any>) => {
    setIsLoading(true)
    addToOutput(`\n=== ${testName} ===`)
    
    try {
      // Override console.log to capture output
      const originalLog = console.log
      console.log = (...args) => {
        addToOutput(args.join(' '))
        originalLog(...args)
      }

      const result = await testFn()
      
      // Restore console.log
      console.log = originalLog
      
      addToOutput(`Result: ${JSON.stringify(result, null, 2)}`)
    } catch (error) {
      addToOutput(`Error: ${error instanceof Error ? error.message : 'Unknown error'}`)
    } finally {
      setIsLoading(false)
    }
  }

  return (
    <div className="min-h-screen bg-gray-50 p-8">
      <div className="max-w-6xl mx-auto">
        <h1 className="text-3xl font-bold text-gray-900 mb-6">
          TokenEstate API Test Suite
        </h1>
        
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
          {/* Controls */}
          <div className="space-y-6">
            <div className="card">
              <div className="card-header">
                <h2 className="text-xl font-semibold">API Endpoints</h2>
                <p className="text-sm text-gray-600 mt-1">
                  Test the TokenEstate API endpoints with sample data
                </p>
              </div>
              <div className="card-body space-y-4">
                <button
                  onClick={() => runTest('Create Property', () => apiClient.testCreateProperty())}
                  disabled={isLoading}
                  className="btn btn-primary w-full"
                >
                  🏠 Test Create Property
                </button>
                
                <button
                  onClick={() => runTest('Mint Tokens', () => apiClient.testMintTokens())}
                  disabled={isLoading}
                  className="btn btn-primary w-full"
                >
                  🪙 Test Mint Tokens
                </button>
                
                <button
                  onClick={() => runTest('Create Listing', () => apiClient.testCreateListing())}
                  disabled={isLoading}
                  className="btn btn-primary w-full"
                >
                  📝 Test Create Listing
                </button>
                
                <button
                  onClick={() => runTest('Deposit Rent (Admin)', () => apiClient.testDepositRent())}
                  disabled={isLoading}
                  className="btn btn-secondary w-full"
                >
                  💰 Test Deposit Rent
                </button>
                
                <button
                  onClick={() => runTest('Validation Errors', () => apiClient.testValidationErrors())}
                  disabled={isLoading}
                  className="btn btn-outline w-full"
                >
                  ⚠️ Test Validation Errors
                </button>
                
                <div className="border-t pt-4">
                  <button
                    onClick={() => runTest('All Tests', () => apiClient.runAllTests())}
                    disabled={isLoading}
                    className="btn btn-success w-full"
                  >
                    🚀 Run All Tests
                  </button>
                </div>
              </div>
            </div>

            {/* API Documentation */}
            <div className="card">
              <div className="card-header">
                <h2 className="text-xl font-semibold">API Documentation</h2>
              </div>
              <div className="card-body space-y-4 text-sm">
                <div>
                  <h3 className="font-semibold text-primary-600">POST /api/create-property</h3>
                  <p className="text-gray-600">Create a new tokenized property</p>
                </div>
                
                <div>
                  <h3 className="font-semibold text-primary-600">POST /api/mint</h3>
                  <p className="text-gray-600">Mint tokens (buy shares) for a property</p>
                </div>
                
                <div>
                  <h3 className="font-semibold text-primary-600">POST /api/listing</h3>
                  <p className="text-gray-600">Create a marketplace listing</p>
                </div>
                
                <div>
                  <h3 className="font-semibold text-secondary-600">POST /api/deposit-rent</h3>
                  <p className="text-gray-600">Deposit rent for distribution (admin only)</p>
                </div>
              </div>
            </div>
          </div>

          {/* Output Console */}
          <div className="card h-fit">
            <div className="card-header flex justify-between items-center">
              <h2 className="text-xl font-semibold">Console Output</h2>
              <button
                onClick={clearOutput}
                className="btn btn-outline text-sm"
              >
                Clear
              </button>
            </div>
            <div className="bg-gray-900 text-green-400 p-4 rounded-b-xl">
              {isLoading && (
                <div className="flex items-center mb-2">
                  <svg className="animate-spin -ml-1 mr-3 h-4 w-4 text-green-400" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
                    <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
                    <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
                  </svg>
                  Running test...
                </div>
              )}
              <pre className="font-mono text-xs whitespace-pre-wrap overflow-auto max-h-96">
                {output || 'Console output will appear here...\n\nClick a test button to start.'}
              </pre>
            </div>
          </div>
        </div>

        {/* Environment Status */}
        <div className="mt-8">
          <div className="card">
            <div className="card-header">
              <h2 className="text-xl font-semibold">Environment Status</h2>
            </div>
            <div className="card-body">
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4 text-sm">
                <div>
                  <span className="text-gray-600">Chain ID:</span>
                  <span className="ml-2 font-mono">{process.env.NEXT_PUBLIC_CHAIN_ID || 'Not configured'}</span>
                </div>
                <div>
                  <span className="text-gray-600">RPC Endpoint:</span>
                  <span className="ml-2 font-mono text-xs">{process.env.NEXT_PUBLIC_RPC_ENDPOINT || 'Not configured'}</span>
                </div>
                <div>
                  <span className="text-gray-600">Hub Contract:</span>
                  <span className="ml-2 font-mono text-xs">{process.env.NEXT_PUBLIC_HUB_CONTRACT || 'Not configured'}</span>
                </div>
                <div>
                  <span className="text-gray-600">Admin Available:</span>
                  <span className={`ml-2 ${process.env.ADMIN_MNEMONIC ? 'text-success-600' : 'text-error-600'}`}>
                    {process.env.ADMIN_MNEMONIC ? 'Yes' : 'No'}
                  </span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}
