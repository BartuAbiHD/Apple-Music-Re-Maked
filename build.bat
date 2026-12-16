@echo off
rem Release build. The signed release package is built by packaging\windows\build-windows.ps1.
setlocal
cd /d "%~dp0"

cargo build --release
if errorlevel 1 (
    echo.
    echo Build failed. If you see "Access is denied", close the running app and try again.
    pause
    exit /b 1
)

echo.
echo Built: %~dp0target\release\apple-music-re-maked.exe
pause
