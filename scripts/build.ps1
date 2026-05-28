# Mente Foco - Build de produção (gera .msi e .exe)
$ErrorActionPreference = 'Stop'
& "$PSScriptRoot\activate-env.ps1"
Set-Location (Split-Path $PSScriptRoot -Parent)
if (-not (Test-Path 'node_modules')) {
    Write-Host "Instalando dependências..." -ForegroundColor Yellow
    pnpm install
}
Write-Host "Compilando Mente Foco para produção (pode demorar 5-15 min na primeira vez)..." -ForegroundColor Green
pnpm tauri build
Write-Host "`n============================================================" -ForegroundColor Cyan
Write-Host " ✓ BUILD CONCLUÍDO" -ForegroundColor Green
Write-Host "============================================================" -ForegroundColor Cyan
Write-Host "Instaladores em:" -ForegroundColor Yellow
Write-Host "  .\src-tauri\target\release\bundle\msi\" -ForegroundColor White
Write-Host "  .\src-tauri\target\release\bundle\nsis\" -ForegroundColor White
