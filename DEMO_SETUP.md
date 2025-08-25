# 🎬 TokenEstate Demo Setup Guide

## 📋 Prerequisites for Full Demo

### Option 1: Complete Blockchain Demo (Recommended)
1. **Install Keplr Wallet Extension**
   - Chrome: https://chrome.google.com/webstore/detail/keplr/dmkamcknogkgcdfhhbddcghachkejeap
   - Firefox: https://addons.mozilla.org/en-US/firefox/addon/keplr/
   - Edge: Available in Chrome Web Store (compatible)

2. **Configure Keplr for Andromeda Testnet**
   - Network: Andromeda Testnet (elgafar-1)
   - RPC: https://rpc.elgafar-1.andromeda.aviaone.com
   - Rest: https://rest.elgafar-1.andromeda.aviaone.com

### Option 2: UI Demo Only (No Wallet)
- Skip wallet integration
- Show frontend interface only
- Demonstrate API endpoints via browser/Postman

## 🚀 Demo URLs

### Frontend Application
```
http://localhost:3000
```

### Backend API Endpoints
```
http://localhost:8000/health              # Health check
http://localhost:8000/api/properties      # Properties API
http://localhost:8000/api/users           # Users API  
http://localhost:8000/api/portfolio       # Portfolio API
http://localhost:8000/api/analytics       # Analytics API
http://localhost:8000/api/contracts       # Smart Contracts API
```

## 🎯 Demo Flow Options

### Quick Demo (No Wallet Setup)
1. Show frontend interface at `localhost:3000`
2. Navigate through property listings
3. Demonstrate responsive design
4. Show backend API responses
5. Highlight professional architecture

### Full Demo (With Keplr)
1. Install Keplr extension
2. Connect wallet to Andromeda testnet
3. Show full blockchain integration
4. Demonstrate property tokenization
5. Show portfolio management

## 🔧 Troubleshooting

### "Keplr not found" Error
- **Expected behavior** - app requires Keplr for blockchain features
- **Solution 1**: Install Keplr extension (recommended)
- **Solution 2**: Show UI-only demo without wallet connection

### Services Not Starting
- Double-click `START.bat`
- Wait 15 seconds for both services
- Keep command window open during demo

## 📱 Demo Script

1. **Introduction** (30 seconds)
   - "TokenEstate - Fractional Real Estate Investment Platform"
   - Built on Andromeda blockchain protocol

2. **Frontend Demo** (2 minutes)
   - Navigate property marketplace
   - Show property details
   - Demonstrate user interface

3. **Backend Demo** (1 minute)
   - Show API health check
   - Test various endpoints
   - Highlight professional architecture

4. **Technical Overview** (1 minute)
   - Next.js frontend
   - Express/TypeScript backend
   - Smart contracts ready
   - Production-grade security

Total Demo Time: ~4.5 minutes
