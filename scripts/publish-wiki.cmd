@echo off
REM Publishes glyph-rndr-ngn-wiki to GitHub (bypasses default PowerShell execution policy).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0publish-wiki.ps1"
exit /b %ERRORLEVEL%