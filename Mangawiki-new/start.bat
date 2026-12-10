@echo off
setlocal
cd /d "%~dp0"

where cargo >nul 2>&1
if errorlevel 1 (
  echo Error: Rust/Cargo is required but was not found in PATH.
  pause
  exit /b 1
)

where npm >nul 2>&1
if errorlevel 1 (
  echo Error: Node.js/npm is required but was not found in PATH.
  pause
  exit /b 1
)

if not exist "backend\.env" (
  echo Error: backend\.env is missing. Create it from backend\.env.example and set DATABASE_URL.
  pause
  exit /b 1
)

if not exist "frontend\node_modules" (
  echo Error: frontend dependencies are missing. Run npm install in the frontend folder first.
  pause
  exit /b 1
)

start "MangaWiki Backend" cmd /k "cd /d ""%CD%\backend"" && cargo run"
start "MangaWiki Frontend" cmd /k "cd /d ""%CD%\frontend"" && npm run dev -- --host 127.0.0.1"

echo Backend:  http://127.0.0.1:3000
echo Frontend: http://127.0.0.1:5173
