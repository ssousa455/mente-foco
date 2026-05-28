# Mente Foco - Remove toolchain isolada (NÃO remove o app instalado)
$ErrorActionPreference = 'Stop'
$drive = if (Test-Path 'D:\') { 'D:' } else { 'C:' }
$toolchainDir = "$drive\dev\mente-foco-toolchain"
Write-Host "Isso vai apagar a pasta:" -ForegroundColor Yellow
Write-Host "  $toolchainDir" -ForegroundColor White
Write-Host "(Visual Studio Build Tools permanecem - remova pelo Painel de Controle se quiser)" -ForegroundColor DarkGray
$ok = Read-Host "Continuar? (s/N)"
if ($ok -ne 's') { exit 0 }
if (Test-Path $toolchainDir) {
    Remove-Item $toolchainDir -Recurse -Force
    Write-Host "✓ Toolchain removida." -ForegroundColor Green
}
