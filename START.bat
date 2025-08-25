@echo off
cls
echo.
echo ================================================
echo           TokenEstate Demo Platform
echo ================================================
echo.
echo Stopping any existing services...
taskkill /f /im node.exe >nul 2>&1
timeout /t 3 >nul
echo.
echo Starting both Frontend and Backend...
echo.
echo  Frontend: http://localhost:3000
echo  Backend:  http://localhost:8000/health
echo.
echo Please wait 10-15 seconds for services to start
echo Then open your browser to the URLs above
echo.
echo *** DO NOT CLOSE THIS WINDOW ***
echo Press Ctrl+C to stop all services when done
echo.

cd /d "d:\Hackathons\TokenEstate"
npm run dev

echo.
echo Services have stopped.
pause
