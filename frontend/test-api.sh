#!/bin/bash

# TokenEstate API Test Script
# Test all API endpoints with sample data

API_BASE="http://localhost:3000/api"

echo "🏠 TokenEstate API Test Suite"
echo "=============================="

# Test 1: Create Property
echo ""
echo "1. Testing POST /api/create-property"
echo "------------------------------------"

curl -X POST "${API_BASE}/create-property" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Sunset Villa Estate",
    "location": "123 Ocean View Drive, Malibu, CA 90265",
    "description": "Luxury beachfront property with stunning ocean views and private beach access.",
    "totalTokens": 1000,
    "pricePerToken": "1000000",
    "expectedYield": "8.5",
    "metadata": {
      "bedrooms": 4,
      "bathrooms": 3,
      "squareFeet": 2500,
      "yearBuilt": 2020,
      "propertyType": "Single Family Home",
      "legalDescription": "Lot 15, Block 3, Oceanview Estates Subdivision"
    },
    "images": [
      "https://gateway.pinata.cloud/ipfs/QmExample1",
      "https://gateway.pinata.cloud/ipfs/QmExample2"
    ],
    "documents": [
      "https://gateway.pinata.cloud/ipfs/QmLegalDoc1"
    ]
  }' | jq '.'

echo ""
echo ""

# Test 2: Mint Tokens
echo "2. Testing POST /api/mint"
echo "-------------------------"

curl -X POST "${API_BASE}/mint" \
  -H "Content-Type: application/json" \
  -d '{
    "propertyId": "property_001",
    "recipient": "andr1test123recipient456789",
    "quantity": 10,
    "maxPrice": "10500000"
  }' | jq '.'

echo ""
echo ""

# Test 3: Create Listing
echo "3. Testing POST /api/listing"
echo "-----------------------------"

curl -X POST "${API_BASE}/listing" \
  -H "Content-Type: application/json" \
  -d '{
    "tokenId": "token_001",
    "price": "1050000",
    "sharesForSale": 5
  }' | jq '.'

echo ""
echo ""

# Test 4: Deposit Rent (Admin)
echo "4. Testing POST /api/deposit-rent"
echo "----------------------------------"

curl -X POST "${API_BASE}/deposit-rent" \
  -H "Content-Type: application/json" \
  -d '{
    "propertyId": "property_001",
    "amount": "5000000",
    "distributionType": "rental"
  }' | jq '.'

echo ""
echo ""

# Test 5: Validation Errors
echo "5. Testing Validation Errors"
echo "-----------------------------"

echo "Invalid create property data:"
curl -X POST "${API_BASE}/create-property" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "",
    "totalTokens": -1,
    "pricePerToken": "invalid"
  }' | jq '.'

echo ""
echo ""

# Test 6: Method Not Allowed
echo "6. Testing GET requests (should fail)"
echo "--------------------------------------"

echo "GET /api/create-property:"
curl -X GET "${API_BASE}/create-property" | jq '.'

echo ""
echo ""

echo "✅ API Test Suite Completed!"
echo ""
echo "📝 Summary:"
echo "- All endpoints should return JSON responses"
echo "- Successful operations should have success: true"
echo "- Failed operations should have success: false with error details"
echo "- Transaction hashes should be logged to console"
echo ""
