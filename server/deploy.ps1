# Deployment script for NearFlow backend to Fly.io
# This script helps deploy both the backend server and ingester

param(
    [switch]$Backend,
    [switch]$Ingester,
    [switch]$Both
)

Write-Host "NearFlow Backend Deployment Script" -ForegroundColor Cyan
Write-Host "===================================" -ForegroundColor Cyan
Write-Host ""

# Check if flyctl is installed
$flyctlInstalled = Get-Command flyctl -ErrorAction SilentlyContinue

if (-not $flyctlInstalled) {
    Write-Host "flyctl is not installed!" -ForegroundColor Red
    Write-Host ""
    Write-Host "To install flyctl on Windows:" -ForegroundColor Yellow
    Write-Host "  iwr https://fly.io/install.ps1 -useb | iex" -ForegroundColor White
    Write-Host ""
    Write-Host "Or download from: https://fly.io/docs/hands-on/install-flyctl/" -ForegroundColor White
    Write-Host ""
    Write-Host "After installing, run this script again." -ForegroundColor Yellow
    exit 1
}

Write-Host "✓ flyctl is installed" -ForegroundColor Green
Write-Host ""

# Check if logged in
Write-Host "Checking Fly.io authentication..." -ForegroundColor Yellow
$authCheck = flyctl auth whoami 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "Not logged in to Fly.io. Please run:" -ForegroundColor Yellow
    Write-Host "  flyctl auth login" -ForegroundColor White
    exit 1
}

Write-Host "✓ Authenticated to Fly.io" -ForegroundColor Green
Write-Host ""

# Determine what to deploy
if ($Both -or (-not $Backend -and -not $Ingester)) {
    $deployBackend = $true
    $deployIngester = $true
} else {
    $deployBackend = $Backend
    $deployIngester = $Ingester
}

# Deploy backend
if ($deployBackend) {
    Write-Host "Deploying backend server..." -ForegroundColor Cyan
    Write-Host "===========================" -ForegroundColor Cyan
    flyctl deploy --config fly.toml
    if ($LASTEXITCODE -eq 0) {
        Write-Host ""
        Write-Host "✓ Backend deployed successfully!" -ForegroundColor Green
        Write-Host "  URL: https://nearflow-backend.fly.dev" -ForegroundColor White
    } else {
        Write-Host ""
        Write-Host "✗ Backend deployment failed!" -ForegroundColor Red
        exit 1
    }
    Write-Host ""
}

# Deploy ingester
if ($deployIngester) {
    Write-Host "Deploying ingester..." -ForegroundColor Cyan
    Write-Host "=====================" -ForegroundColor Cyan
    flyctl deploy --config fly-ingester.toml
    if ($LASTEXITCODE -eq 0) {
        Write-Host ""
        Write-Host "✓ Ingester deployed successfully!" -ForegroundColor Green
    } else {
        Write-Host ""
        Write-Host "✗ Ingester deployment failed!" -ForegroundColor Red
        exit 1
    }
    Write-Host ""
}

Write-Host "Deployment Complete!" -ForegroundColor Green
Write-Host ""
Write-Host "Next Steps:" -ForegroundColor Yellow
Write-Host "1. Clear Redis data (see DEPLOY.md or run clear_redis.ps1)" -ForegroundColor White
Write-Host "2. Monitor logs: flyctl logs --app nearflow-backend" -ForegroundColor White
Write-Host "3. Check health: curl https://nearflow-backend.fly.dev/api/healthz" -ForegroundColor White
Write-Host "4. Monitor Redis usage in Upstash console" -ForegroundColor White

