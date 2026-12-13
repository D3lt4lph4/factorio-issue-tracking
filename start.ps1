# Starts the whole app on this PC: the database in Docker, the back end and the front end directly
# (no image build, so it works where `docker compose up` cannot download packages).
# Settings come from .env when it exists; without one the floor is filled with sample data.
# Stop everything with Ctrl+C. The database container keeps running; `docker compose stop database` stops it.

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot

function Stop-Tree($process) {
    if ($process -and -not $process.HasExited) {
        & taskkill /T /F /PID $process.Id 2>$null | Out-Null
    }
}

# Settings: .env first, then defaults for what it leaves out.
$envFile = Join-Path $root '.env'
if (Test-Path $envFile) {
    foreach ($line in Get-Content $envFile) {
        if ($line -match '^\s*([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(.*?)\s*$') {
            Set-Item -Path "env:$($Matches[1])" -Value $Matches[2]
        }
    }
} else {
    Write-Host 'No .env file: starting on sample data. Copy .env.example to .env to use GitLab.'
    $env:FACTORY_SAMPLE_DATA = '1'
}
if (-not $env:DATABASE_URL) { $env:DATABASE_URL = 'postgres://factory:factory@localhost:5433/factory' }
$env:FACTORY_CONFIG = Join-Path $root 'factory.yaml'
$env:BACKEND_URL = 'http://127.0.0.1:8700'

# The GNU Rust toolchain needs its own linker tools on PATH (see CLAUDE.md, Windows toolchain note).
$sysroot = (& rustc --print sysroot).Trim()
$selfContained = Join-Path $sysroot 'lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained'
if (Test-Path $selfContained) { $env:PATH = "$selfContained;$env:PATH" }

Write-Host 'Database...'
& docker compose --project-directory $root up -d --wait database
if ($LASTEXITCODE -ne 0) { throw 'The database did not start. Is Docker Desktop running?' }

if (-not (Test-Path (Join-Path $root 'frontend\node_modules'))) {
    Write-Host 'Front end packages...'
    Push-Location (Join-Path $root 'frontend')
    try { & npm.cmd install; if ($LASTEXITCODE -ne 0) { throw 'npm install failed.' } } finally { Pop-Location }
}

$backend = $null
$frontend = $null
try {
    Write-Host 'Back end (the first build takes a few minutes)...'
    $backend = Start-Process cargo -ArgumentList 'run', '-p', 'factory-api' `
        -WorkingDirectory (Join-Path $root 'backend') -NoNewWindow -PassThru

    $ready = $false
    while (-not $ready) {
        if ($backend.HasExited) { throw 'The back end stopped; its message is above.' }
        try {
            Invoke-WebRequest 'http://127.0.0.1:8700/api/health' -UseBasicParsing -TimeoutSec 2 | Out-Null
            $ready = $true
        } catch { Start-Sleep -Seconds 1 }
    }

    $frontend = Start-Process npm.cmd -ArgumentList 'run', 'dev' `
        -WorkingDirectory (Join-Path $root 'frontend') -NoNewWindow -PassThru

    Write-Host ''
    Write-Host 'Issue factory is running: http://localhost:5174   (Ctrl+C to stop)'
    Write-Host ''

    while (-not $backend.HasExited -and -not $frontend.HasExited) { Start-Sleep -Seconds 1 }
    Write-Host 'One part stopped; stopping the other.'
} finally {
    Stop-Tree $frontend
    Stop-Tree $backend
}
