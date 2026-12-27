@echo off
setlocal
chcp 65001 >nul
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\build-windows.ps1"
set "LEHA_EC=%ERRORLEVEL%"
echo.
pause
exit /b %LEHA_EC%
