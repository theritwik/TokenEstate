/** @type {import('next').NextConfig} */
const nextConfig = {
  images: {
    domains: ['ipfs.io', 'gateway.pinata.cloud', 'cloudflare-ipfs.com'],
  },
  env: {
    NEXT_PUBLIC_CHAIN_ID: 'elgafar-1',
    NEXT_PUBLIC_CHAIN_NAME: 'Andromeda Testnet',
    NEXT_PUBLIC_RPC_URL: 'https://rpc.elgafar-1.andromeda.protocol.one',
    NEXT_PUBLIC_REST_URL: 'https://rest.elgafar-1.andromeda.protocol.one',
    NEXT_PUBLIC_STAKING_URL: 'https://staking.elgafar-1.andromeda.protocol.one',
    NEXT_PUBLIC_FAUCET_URL: 'https://faucet.elgafar-1.andromeda.protocol.one',
  },
}

module.exports = nextConfig
