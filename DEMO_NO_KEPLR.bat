@echo off
cls
echo.
echo ================================================
echo       TokenEstate - DEMO MODE (No Keplr)
echo ================================================
echo.
echo 🎬 STARTING DEMO SERVICES...
echo.
echo Stopping any existing processes...
taskkill /f /im node.exe >nul 2>&1
timeout /t 2 >nul

echo.
echo Starting TokenEstate platform...
echo.
echo ✅ Frontend: http://localhost:3000
echo ✅ Backend:  http://localhost:8000/health
echo.
echo 🏠 Features Available:
echo   • Property marketplace with 3 sample properties
echo   • Portfolio management with demo data
echo   • Analytics dashboard
echo   • Professional API backend
echo   • Responsive design
echo.
echo 🚀 No Keplr wallet required!
echo    Shows realistic demo data for presentation
echo.
echo Starting services... Please wait 10-15 seconds
echo.

cd /d "d:\Hackathons\TokenEstate"
start "TokenEstate Demo" cmd /k "npm run dev"

timeout /t 8 >nul
echo.
echo ================================================
echo   Demo is ready! Opening browser...
echo ================================================
echo.

start http://localhost:3000
