@echo off
setlocal
cd /d "%~dp0"
python scripts\preview_desktop.py
if errorlevel 1 pause
