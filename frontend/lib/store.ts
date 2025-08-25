import { create } from 'zustand'
import { persist } from 'zustand/middleware'

export interface ContractAddresses {
  hub: string
  rentDistributor: string
  marketplace: string
  allowlist: string
  kyc: string
  propertyContracts: Record<string, string>
}

export interface WalletState {
  isConnected: boolean
  address: string
  chainId: string
}

export interface AppState {
  // Wallet state
  wallet: WalletState
  setWallet: (wallet: Partial<WalletState>) => void
  connectWallet: () => Promise<void>
  disconnectWallet: () => void
  
  // Contract addresses
  contracts: ContractAddresses
  setContracts: (contracts: Partial<ContractAddresses>) => void
  
  // Loading states
  isLoading: boolean
  setIsLoading: (loading: boolean) => void
  
  // Error handling
  error: string | null
  setError: (error: string | null) => void
  clearError: () => void
}

const initialState = {
  wallet: {
    isConnected: false,
    address: '',
    chainId: '',
  },
  contracts: {
    hub: process.env.NEXT_PUBLIC_HUB_CONTRACT || '',
    rentDistributor: process.env.NEXT_PUBLIC_RENT_DISTRIBUTOR_CONTRACT || '',
    marketplace: process.env.NEXT_PUBLIC_MARKETPLACE_CONTRACT || '',
    allowlist: process.env.NEXT_PUBLIC_ALLOWLIST_CONTRACT || '',
    kyc: process.env.NEXT_PUBLIC_KYC_CONTRACT || '',
    propertyContracts: {},
  },
  isLoading: false,
  error: null,
}

export const useAppStore = create<AppState>()(
  persist(
    (set, get) => ({
      ...initialState,
      
      setWallet: (wallet) => 
        set((state) => ({ 
          wallet: { ...state.wallet, ...wallet } 
        })),
      
      connectWallet: async () => {
        try {
          set({ isLoading: true, error: null })
          
          if (!window.keplr) {
            throw new Error('Keplr wallet not found. Please install Keplr extension.')
          }
          
          const chainId = process.env.NEXT_PUBLIC_CHAIN_ID || 'elgafar-1'
          
          // Enable the chain
          await window.keplr.enable(chainId)
          
          // Get the offline signer
          const offlineSigner = window.keplr.getOfflineSigner(chainId)
          const accounts = await offlineSigner.getAccounts()
          
          if (accounts.length === 0) {
            throw new Error('No accounts found')
          }
          
          set({
            wallet: {
              isConnected: true,
              address: accounts[0].address,
              chainId,
            },
            isLoading: false,
          })
        } catch (error) {
          set({ 
            error: error instanceof Error ? error.message : 'Failed to connect wallet',
            isLoading: false,
          })
        }
      },
      
      disconnectWallet: () => 
        set({ 
          wallet: initialState.wallet,
          error: null,
        }),
      
      setContracts: (contracts) =>
        set((state) => ({
          contracts: { ...state.contracts, ...contracts }
        })),
      
      setIsLoading: (isLoading) => set({ isLoading }),
      
      setError: (error) => set({ error }),
      
      clearError: () => set({ error: null }),
    }),
    {
      name: 'tokenestate-store',
      partialize: (state) => ({
        wallet: state.wallet,
        contracts: state.contracts,
      }),
    }
  )
)

// Type declarations for Keplr
declare global {
  interface Window {
    keplr?: {
      enable: (chainId: string) => Promise<void>
      getOfflineSigner: (chainId: string) => {
        getAccounts: () => Promise<Array<{ address: string; algo: string; pubkey: Uint8Array }>>
      }
      getKey: (chainId: string) => Promise<{
        name: string
        algo: string
        pubKey: Uint8Array
        address: Uint8Array
        bech32Address: string
      }>
    }
  }
}
