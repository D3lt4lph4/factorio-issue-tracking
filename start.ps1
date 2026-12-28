# Starts the whole app on this PC: the database in Docker, the back end and the front end directly
# (no image build, so it works where `docker compose up` cannot download packages).
# Settings come from .env when it exists; without one the floor is filled with sample data.
# With -Simulated the back end reads a GitLab simulator (started here, port 8710) instead of GitLab or sample data,
# into its own database `factory_simulated`, so simulated data never mixes with real data. The .env GitLab values are ignored.
# Stop everything with Ctrl+C. The database container keeps running; `docker compose stop database` stops it.

param([switch]$Simulated)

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
} elseif (-not $Simulated) {
    Write-Host 'No .env file: starting on sample data. Copy .env.example to .env to use GitLab.'
    $env:FACTORY_SAMPLE_DATA = '1'
}
if (-not $env:DATABASE_URL) { $env:DATABASE_URL = 'postgres://factory:factory@localhost:5433/factory' }
$env:FACTORY_CONFIG = Join-Path $root 'factory.yaml'
$env:BACKEND_URL = 'http://127.0.0.1:8700'

$simulatorPort = 8710
$simulatedDatabase = 'factory_simulated'
if ($Simulated) {
    # The back end reads the simulator: whatever .env says about GitLab or sample data is ignored (and never printed).
    $env:GITLAB_URL = "http://127.0.0.1:$simulatorPort"
    $env:GITLAB_TOKEN = 'simulator'
    Remove-Item env:FACTORY_SAMPLE_DATA -ErrorAction SilentlyContinue
    $env:DATABASE_URL = $env:DATABASE_URL -replace '/[^/?]+(\?.*)?$', "/$simulatedDatabase`$1"
}

# The GNU Rust toolchain needs its own linker tools on PATH (see CLAUDE.md, Windows toolchain note).
$sysroot = (& rustc --print sysroot).Trim()
$selfContained = Join-Path $sysroot 'lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained'
if (Test-Path $selfContained) { $env:PATH = "$selfContained;$env:PATH" }

Write-Host 'Database...'
& docker compose --project-directory $root up -d --wait database
if ($LASTEXITCODE -ne 0) { throw 'The database did not start. Is Docker Desktop running?' }

if ($Simulated) {
    $databaseUser = if ($env:POSTGRES_USER) { $env:POSTGRES_USER } else { 'factory' }
    $exists = (& docker compose --project-directory $root exec -T database psql -U $databaseUser -d postgres -tAc "SELECT 1 FROM pg_database WHERE datname = '$simulatedDatabase'") -join ''
    if ($exists.Trim() -ne '1') {
        Write-Host "Creating the database $simulatedDatabase..."
        & docker compose --project-directory $root exec -T database psql -U $databaseUser -d postgres -c "CREATE DATABASE $simulatedDatabase"
        if ($LASTEXITCODE -ne 0) { throw "Could not create the database $simulatedDatabase." }
    }
}

if (-not (Test-Path (Join-Path $root 'frontend\node_modules'))) {
    Write-Host 'Front end packages...'
    Push-Location (Join-Path $root 'frontend')
    try { & npm.cmd install; if ($LASTEXITCODE -ne 0) { throw 'npm install failed.' } } finally { Pop-Location }
}

$simulator = $null
$backend = $null
$frontend = $null
try {
    if ($Simulated) {
        Write-Host 'GitLab simulator (the first build takes a few minutes)...'
        $env:SIMULATOR_PORT = "$simulatorPort"
        $simulator = Start-Process cargo -ArgumentList 'run', '-p', 'factory-simulator' `
            -WorkingDirectory (Join-Path $root 'backend') -NoNewWindow -PassThru
        $ready = $false
        while (-not $ready) {
            if ($simulator.HasExited) { throw 'The simulator stopped; its message is above.' }
            try {
                Invoke-WebRequest "http://127.0.0.1:$simulatorPort/simulator" -UseBasicParsing -TimeoutSec 2 | Out-Null
                $ready = $true
            } catch { Start-Sleep -Seconds 1 }
        }
        Write-Host "Simulator ready: http://127.0.0.1:$simulatorPort/simulator (POST /simulator/advance moves it on)"
    }

    Write-Host 'Back end (the first build takes a few minutes)...'
    $backend = Start-Process cargo -ArgumentList 'run', '-p', 'factory-back-end' `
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

    while (-not $backend.HasExited -and -not $frontend.HasExited -and -not ($simulator -and $simulator.HasExited)) { Start-Sleep -Seconds 1 }
    Write-Host 'One part stopped; stopping the other.'
} finally {
    Stop-Tree $frontend
    Stop-Tree $backend
    Stop-Tree $simulator
}
