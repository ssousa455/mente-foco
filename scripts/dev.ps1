# Mente Foco - Modo desenvolvimento (hot reload)
$ErrorActionPreference = 'Stop'
& "$PSScriptRoot\activate-env.ps1"
Set-Location (Split-Path $PSScriptRoot -Parent)
if (-not (Test-Path 'node_modules')) {
    Write-Host "Instalando dependências..." -ForegroundColor Yellow
    pnpm install
}
Write-Host "Iniciando Mente Foco em modo dev (hot reload)..." -ForegroundColor Green
pnpm tauri dev
