Write-Host "===========================================" -ForegroundColor Green
Write-Host "   🏠 TokenEstate Platform - Demo Startup" -ForegroundColor Green  
Write-Host "===========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Starting TokenEstate platform..." -ForegroundColor Yellow
Write-Host "Frontend will be available at: http://localhost:3000" -ForegroundColor Cyan
Write-Host "Backend API will be available at: http://localhost:8000" -ForegroundColor Cyan
Write-Host ""
Write-Host "Press Ctrl+C to stop all services" -ForegroundColor Red
Write-Host ""

Set-Location "d:\Hackathons\TokenEstate"
npm run dev

Write-Host ""
Write-Host "Press any key to exit..." -ForegroundColor Yellow
$null = $Host.UI.RawUI.ReadKey("NoEcho,IncludeKeyDown")
