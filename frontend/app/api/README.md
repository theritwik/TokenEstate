# TokenEstate API Endpoints

## Overview

This directory contains Next.js API routes that serve as server actions calling TypeScript script functions. Each endpoint validates inputs and returns transaction hashes and emitted events.

## API Endpoints

### 1. POST `/api/create-property`

Creates a new tokenized property on the blockchain.

**Request Body:**
```json
{
  "name": "Sunset Villa Estate",
  "location": "123 Ocean View Drive, Malibu, CA 90265",
  "description": "Luxury beachfront property with stunning ocean views...",
  "totalTokens": 1000,
  "pricePerToken": "1000000",
  "expectedYield": "8.5",
  "metadata": {
    "bedrooms": 4,
    "bathrooms": 3,
    "squareFeet": 2500,
    "yearBuilt": 2020,
    "propertyType": "Single Family Home",
    "legalDescription": "Legal description of the property"
  },
  "images": [
    "https://gateway.pinata.cloud/ipfs/QmExample1"
  ],
  "documents": [
    "https://gateway.pinata.cloud/ipfs/QmLegalDoc1"
  ]
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "transactionHash": "0x123abc...",
    "propertyId": "property_001",
    "contractAddress": "andr1...",
    "events": [...]
  },
  "message": "Property created successfully"
}
```

### 2. POST `/api/mint`

Mints tokens (buys shares) for a property.

**Request Body:**
```json
{
  "propertyId": "property_001",
  "recipient": "andr1test123recipient456789",
  "quantity": 10,
  "maxPrice": "10500000"
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "transactionHash": "0x456def...",
    "tokenId": "token_001",
    "events": [...]
  },
  "message": "Tokens minted successfully"
}
```

### 3. POST `/api/listing`

Creates a marketplace listing for property shares.

**Request Body:**
```json
{
  "tokenId": "token_001",
  "price": "1050000",
  "sharesForSale": 5
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "transactionHash": "0x789ghi...",
    "listingId": "listing_001",
    "events": [...]
  },
  "message": "Marketplace listing created successfully"
}
```

### 4. POST `/api/deposit-rent` (Admin Only)

Deposits rent for distribution to property token holders.

**Requirements:**
- `ADMIN_MNEMONIC` environment variable must be set
- Admin privileges required

**Request Body:**
```json
{
  "propertyId": "property_001",
  "amount": "5000000",
  "distributionType": "rental"
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "transactionHash": "0xabcdef...",
    "distributionId": "dist_001",
    "events": [...]
  },
  "message": "rental distribution deposited successfully"
}
```

## Validation

All endpoints include comprehensive input validation using Zod schemas:

- **String lengths** are validated (min/max)
- **Number ranges** are enforced
- **Required fields** are checked
- **Data types** are validated
- **URL formats** are verified for images and documents

## Error Handling

### Validation Errors (400)
```json
{
  "success": false,
  "error": "Validation failed",
  "details": [
    {
      "field": "name",
      "message": "Property name is required"
    }
  ]
}
```

### Server Errors (500)
```json
{
  "success": false,
  "error": "Property creation failed",
  "message": "Script execution failed: Connection timeout"
}
```

### Admin Access Denied (403)
```json
{
  "success": false,
  "error": "Admin access denied",
  "message": "ADMIN_MNEMONIC not configured"
}
```

### Method Not Allowed (405)
```json
{
  "success": false,
  "error": "Method not allowed",
  "message": "This endpoint only accepts POST requests"
}
```

## Testing

### Web Interface
Visit `http://localhost:3000/api-test` for an interactive test interface.

### PowerShell Script
```powershell
.\test-api.ps1
```

### Bash Script
```bash
./test-api.sh
```

### Manual cURL Examples
```bash
# Test create property
curl -X POST http://localhost:3000/api/create-property \
  -H "Content-Type: application/json" \
  -d '{"name":"Test Property","location":"Test Location",...}'

# Test method not allowed
curl -X GET http://localhost:3000/api/create-property
```

## Environment Configuration

Required environment variables:

```env
# Blockchain Configuration
NEXT_PUBLIC_CHAIN_ID=elgafar-1
NEXT_PUBLIC_RPC_ENDPOINT=https://rpc.elgafar-1.andromeda.aviaone.com
NEXT_PUBLIC_HUB_CONTRACT=andr1...

# Admin Configuration (for deposit-rent endpoint)
ADMIN_MNEMONIC=word1 word2 word3...
```

## Implementation Details

- **Scripts Integration**: Each endpoint calls corresponding TypeScript scripts in `../scripts/`
- **Error Logging**: All operations log transaction hashes and errors to console
- **Timeout Protection**: Script execution has 60-second timeout
- **Type Safety**: Full TypeScript typing for all request/response objects
- **Admin Security**: Admin operations require separate mnemonic for security

## Acceptance Criteria ✅

- ✅ **Endpoints respond with JSON**: All endpoints return structured JSON responses
- ✅ **Transaction hashes logged**: Successful operations log tx hashes to console  
- ✅ **Clear error messages**: Failed operations include detailed error descriptions
- ✅ **Input validation**: Comprehensive validation with field-level error details
- ✅ **Admin security**: deposit-rent endpoint requires ADMIN_MNEMONIC
- ✅ **Method restrictions**: All endpoints reject non-POST requests with clear messages

All endpoints are operational and ready for integration with deployed smart contracts!
