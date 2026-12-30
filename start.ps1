# Starts the whole app in Docker: `docker compose up`, which rebuilds the images first. Nothing runs directly on the PC.
# Settings come from .env when it exists; without one the floor is filled with sample data.
# With -Simulated the back end reads a GitLab simulator instead, in a compose project of its own (docker-compose.simulated.yml)
# with a throwaway database; nothing of .env reaches it.
# Stop everything with Ctrl+C.

param([switch]$Simulated)

$root = $PSScriptRoot

if ($Simulated) {
    Write-Host 'Issue factory on a simulated GitLab: http://localhost:5184   (Ctrl+C to stop)'
    # The project is named here too: a COMPOSE_PROJECT_NAME of .env or of the shell would win over the name in the file.
    & docker compose --project-directory $root --file (Join-Path $root 'docker-compose.simulated.yml') --project-name issue-factory-simulated up --build
} else {
    if (-not (Test-Path (Join-Path $root '.env'))) {
        Write-Host 'No .env file: starting on sample data. Copy .env.example to .env to use GitLab.'
        $env:FACTORY_SAMPLE_DATA = '1'
    }
    Write-Host 'Issue factory: http://localhost:5174   (Ctrl+C to stop)'
    & docker compose --project-directory $root --file (Join-Path $root 'docker-compose.yml') up --build
}
exit $LASTEXITCODE
