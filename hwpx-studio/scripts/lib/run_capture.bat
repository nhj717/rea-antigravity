@echo off
chcp 65001 >nul
set "SCRIPT_NAME=%~1"
shift
powershell -STA -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\%SCRIPT_NAME%" %*
echo.
pause
