# PowerShell script to clear Redis blocks stream
# Usage: .\clear_redis.ps1 -RedisUrl "your-redis-url"

param(
    [Parameter(Mandatory=$true)]
    [string]$RedisUrl
)

Write-Host "Connecting to Redis..." -ForegroundColor Yellow

# Install redis-cli if not available, or use a simple HTTP approach
# For Upstash, we can use their REST API

$redisHost = $RedisUrl -replace "redis://", "" -replace ":6379", ""
$parts = $redisHost -split "@"
if ($parts.Length -eq 2) {
    $auth = $parts[0]
    $host = $parts[1]
} else {
    $host = $parts[0]
    $auth = ""
}

Write-Host "Note: This script requires redis-cli or Upstash REST API access" -ForegroundColor Yellow
Write-Host "To clear Redis data:" -ForegroundColor Cyan
Write-Host "1. Go to https://console.upstash.com/" -ForegroundColor White
Write-Host "2. Select your Redis database" -ForegroundColor White
Write-Host "3. Open Redis CLI" -ForegroundColor White
Write-Host "4. Run: DEL blocks" -ForegroundColor White
Write-Host ""
Write-Host "Or use redis-cli:" -ForegroundColor Cyan
Write-Host "redis-cli -u `"$RedisUrl`" DEL blocks" -ForegroundColor White

