# PowerShell script to start all services for Windows

Write-Host "🚀 Starting Code Explainer services..." -ForegroundColor Green

# Start Rust service
Write-Host "Starting Rust AST service on port 3001..." -ForegroundColor Yellow
Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd rust; cargo run" -WindowStyle Normal

Start-Sleep -Seconds 3

# Start Python service
Write-Host "Starting Python prompt service on port 3002..." -ForegroundColor Yellow
Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd python; python main.py" -WindowStyle Normal

Start-Sleep -Seconds 3

# Start web UI
Write-Host "Starting web UI on port 3000..." -ForegroundColor Yellow
Start-Process powershell -ArgumentList "-NoExit", "-Command", "cd web; npm run dev" -WindowStyle Normal

Write-Host ""
Write-Host "✅ All services started in separate windows!" -ForegroundColor Green
Write-Host "   - Rust AST service: http://localhost:3001" -ForegroundColor Cyan
Write-Host "   - Python service: http://localhost:3002" -ForegroundColor Cyan
Write-Host "   - Web UI: http://localhost:3000" -ForegroundColor Cyan
Write-Host ""
Write-Host "Close the windows to stop the services" -ForegroundColor Yellow
