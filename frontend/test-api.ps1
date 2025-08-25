# TokenEstate API Test Script (PowerShell)
# Test all API endpoints with sample data

$ApiBase = "http://localhost:3000/api"

Write-Host "🏠 TokenEstate API Test Suite" -ForegroundColor Green
Write-Host "==============================" -ForegroundColor Green

# Test 1: Create Property
Write-Host ""
Write-Host "1. Testing POST /api/create-property" -ForegroundColor Yellow
Write-Host "------------------------------------"

$createPropertyData = @{
    name = "Sunset Villa Estate"
    location = "123 Ocean View Drive, Malibu, CA 90265"
    description = "Luxury beachfront property with stunning ocean views and private beach access."
    totalTokens = 1000
    pricePerToken = "1000000"
    expectedYield = "8.5"
    metadata = @{
        bedrooms = 4
        bathrooms = 3
        squareFeet = 2500
        yearBuilt = 2020
        propertyType = "Single Family Home"
        legalDescription = "Lot 15, Block 3, Oceanview Estates Subdivision"
    }
    images = @(
        "https://gateway.pinata.cloud/ipfs/QmExample1",
        "https://gateway.pinata.cloud/ipfs/QmExample2"
    )
    documents = @(
        "https://gateway.pinata.cloud/ipfs/QmLegalDoc1"
    )
} | ConvertTo-Json -Depth 10

try {
    $response = Invoke-RestMethod -Uri "$ApiBase/create-property" -Method POST -Body $createPropertyData -ContentType "application/json"
    Write-Host ($response | ConvertTo-Json -Depth 10) -ForegroundColor Cyan
} catch {
    Write-Host "Error: $($_.Exception.Message)" -ForegroundColor Red
    if ($_.Exception.Response) {
        $errorResponse = $_.Exception.Response.GetResponseStream()
        $reader = New-Object System.IO.StreamReader($errorResponse)
        Write-Host $reader.ReadToEnd() -ForegroundColor Red
    }
}

Write-Host ""

# Test 2: Mint Tokens
Write-Host "2. Testing POST /api/mint" -ForegroundColor Yellow
Write-Host "-------------------------"

$mintData = @{
    propertyId = "property_001"
    recipient = "andr1test123recipient456789"
    quantity = 10
    maxPrice = "10500000"
} | ConvertTo-Json

try {
    $response = Invoke-RestMethod -Uri "$ApiBase/mint" -Method POST -Body $mintData -ContentType "application/json"
    Write-Host ($response | ConvertTo-Json -Depth 10) -ForegroundColor Cyan
} catch {
    Write-Host "Error: $($_.Exception.Message)" -ForegroundColor Red
}

Write-Host ""

# Test 3: Create Listing
Write-Host "3. Testing POST /api/listing" -ForegroundColor Yellow
Write-Host "-----------------------------"

$listingData = @{
    tokenId = "token_001"
    price = "1050000"
    sharesForSale = 5
} | ConvertTo-Json

try {
    $response = Invoke-RestMethod -Uri "$ApiBase/listing" -Method POST -Body $listingData -ContentType "application/json"
    Write-Host ($response | ConvertTo-Json -Depth 10) -ForegroundColor Cyan
} catch {
    Write-Host "Error: $($_.Exception.Message)" -ForegroundColor Red
}

Write-Host ""

# Test 4: Deposit Rent (Admin)
Write-Host "4. Testing POST /api/deposit-rent" -ForegroundColor Yellow
Write-Host "----------------------------------"

$rentData = @{
    propertyId = "property_001"
    amount = "5000000"
    distributionType = "rental"
} | ConvertTo-Json

try {
    $response = Invoke-RestMethod -Uri "$ApiBase/deposit-rent" -Method POST -Body $rentData -ContentType "application/json"
    Write-Host ($response | ConvertTo-Json -Depth 10) -ForegroundColor Cyan
} catch {
    Write-Host "Error: $($_.Exception.Message)" -ForegroundColor Red
}

Write-Host ""

# Test 5: Validation Errors
Write-Host "5. Testing Validation Errors" -ForegroundColor Yellow
Write-Host "-----------------------------"

$invalidData = @{
    name = ""
    totalTokens = -1
    pricePerToken = "invalid"
} | ConvertTo-Json

try {
    $response = Invoke-RestMethod -Uri "$ApiBase/create-property" -Method POST -Body $invalidData -ContentType "application/json"
    Write-Host ($response | ConvertTo-Json -Depth 10) -ForegroundColor Cyan
} catch {
    Write-Host "Validation error (expected): $($_.Exception.Message)" -ForegroundColor Yellow
}

Write-Host ""

# Test 6: Method Not Allowed
Write-Host "6. Testing GET requests (should fail)" -ForegroundColor Yellow
Write-Host "--------------------------------------"

try {
    $response = Invoke-RestMethod -Uri "$ApiBase/create-property" -Method GET
    Write-Host ($response | ConvertTo-Json -Depth 10) -ForegroundColor Cyan
} catch {
    Write-Host "Method not allowed (expected): $($_.Exception.Message)" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "✅ API Test Suite Completed!" -ForegroundColor Green
Write-Host ""
Write-Host "📝 Summary:" -ForegroundColor White
Write-Host "- All endpoints should return JSON responses"
Write-Host "- Successful operations should have success: true"
Write-Host "- Failed operations should have success: false with error details"
Write-Host "- Transaction hashes should be logged to console"
Write-Host ""
