@echo off
title TokenEstate Demo Platform
cls
echo ==========================================
echo    TokenEstate Platform - DEMO READY
echo ==========================================
echo.
echo STARTING SERVICES...
echo.
echo Frontend URL: http://localhost:3000
echo Backend URL:  http://localhost:8000
echo.
echo Please wait 10-15 seconds for startup...
echo.

REM Change to the correct directory
pushd "d:\Hackathons\TokenEstate"

REM Start the platform
npm run dev

REM Keep window open
echo.
echo Press any key to close...
pause > nul
popd
