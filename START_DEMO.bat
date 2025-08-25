@echo off
title TokenEstate Demo Platform
echo ===========================================
echo    TokenEstate Platform - Demo Startup
echo ===========================================
echo.
echo Starting TokenEstate platform...
echo Frontend will be available at: http://localhost:3000
echo Backend API will be available at: http://localhost:8000
echo.
echo Press Ctrl+C to stop all services
echo.

cd /d "d:\Hackathons\TokenEstate"
call npm run dev

echo.
echo Services stopped. Press any key to exit...
pause > nul
