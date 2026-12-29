@echo off
cd /d "%~dp0"
where npm >nul 2>&1 || (echo Install Node.js LTS first. & exit /b 1)
where cargo >nul 2>&1 || (echo Install Rust and MSVC Build Tools first. & exit /b 1)
call npm install --no-audit --no-fund || exit /b 1
call npm run tauri -- icon src-tauri/icons/source.svg || exit /b 1
call npm run build || exit /b 1
explorer "%~dp0src-tauri\target\release\bundle\nsis"
