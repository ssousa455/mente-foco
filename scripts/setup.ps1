# Mente Foco - Setup do ambiente de desenvolvimento (Windows 11)
# Instala toolchain isolada em D:\dev\mente-foco-toolchain (ou C: se D: não existir)

$ErrorActionPreference = 'Stop'

Write-Host "============================================================" -ForegroundColor Cyan
Write-Host " Mente Foco - Setup do ambiente de desenvolvimento" -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Cyan

# Escolhe drive (D: se existir, senão C:)
$drive = if (Test-Path 'D:\') { 'D:' } else { 'C:' }
$toolchainDir = "$drive\dev\mente-foco-toolchain"
Write-Host "`nToolchain será instalada em: $toolchainDir`n" -ForegroundColor Yellow

if (-not (Test-Path $toolchainDir)) {
    New-Item -ItemType Directory -Path $toolchainDir -Force | Out-Null
}

# ===== 1. Visual Studio Build Tools =====
Write-Host "[1/4] Verificando Visual Studio Build Tools..." -ForegroundColor Green
$vsWhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vsInstalled = $false
if (Test-Path $vsWhere) {
    $vsResult = & $vsWhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($vsResult) { $vsInstalled = $true }
}
if (-not $vsInstalled) {
    Write-Host "  ! Visual Studio Build Tools NÃO encontrado." -ForegroundColor Red
    Write-Host "  Baixe e instale: https://visualstudio.microsoft.com/visual-cpp-build-tools/" -ForegroundColor Yellow
    Write-Host "  Marque a opção 'Desktop development with C++'." -ForegroundColor Yellow
    Write-Host "`n  Após instalar, rode este script novamente." -ForegroundColor Yellow
    $resp = Read-Host "`n  Já instalou e quer continuar mesmo assim? (s/N)"
    if ($resp -ne 's') { exit 1 }
} else {
    Write-Host "  ✓ Visual Studio Build Tools detectado" -ForegroundColor Green
}

# ===== 2. Rust (rustup + toolchain MSVC) =====
Write-Host "`n[2/4] Instalando Rust (MSVC) na toolchain isolada..." -ForegroundColor Green
$env:RUSTUP_HOME = "$toolchainDir\rust\rustup"
$env:CARGO_HOME  = "$toolchainDir\rust\cargo"
New-Item -ItemType Directory -Force -Path $env:RUSTUP_HOME, $env:CARGO_HOME | Out-Null

$rustupExe = "$env:CARGO_HOME\bin\rustup.exe"
if (-not (Test-Path $rustupExe)) {
    $rustupInit = "$env:TEMP\rustup-init.exe"
    Invoke-WebRequest -Uri 'https://win.rustup.rs/x86_64' -OutFile $rustupInit
    & $rustupInit -y --default-toolchain stable --default-host x86_64-pc-windows-msvc --no-modify-path
    Remove-Item $rustupInit
} else {
    Write-Host "  ✓ Rust já instalado" -ForegroundColor Green
}

# ===== 3. Node.js portable =====
Write-Host "`n[3/4] Instalando Node.js portable na toolchain isolada..." -ForegroundColor Green
$nodeDir = "$toolchainDir\node"
$nodeVersion = "v20.18.0"
$nodeZip = "$env:TEMP\node-portable.zip"
$nodeExe = "$nodeDir\node.exe"
if (-not (Test-Path $nodeExe)) {
    Invoke-WebRequest -Uri "https://nodejs.org/dist/$nodeVersion/node-$nodeVersion-win-x64.zip" -OutFile $nodeZip
    Expand-Archive -Path $nodeZip -DestinationPath "$toolchainDir\_node_tmp" -Force
    $extractedDir = Get-ChildItem "$toolchainDir\_node_tmp" -Directory | Select-Object -First 1
    if (Test-Path $nodeDir) { Remove-Item $nodeDir -Recurse -Force }
    Move-Item $extractedDir.FullName $nodeDir
    Remove-Item "$toolchainDir\_node_tmp" -Recurse -Force
    Remove-Item $nodeZip
} else {
    Write-Host "  ✓ Node já instalado" -ForegroundColor Green
}

# ===== 4. pnpm + tauri-cli =====
Write-Host "`n[4/4] Instalando pnpm e Tauri CLI..." -ForegroundColor Green
$env:Path = "$env:CARGO_HOME\bin;$nodeDir;$env:Path"
& "$nodeDir\npm.cmd" install -g pnpm 2>&1 | Out-Null
Write-Host "  ✓ pnpm instalado" -ForegroundColor Green
& "$env:CARGO_HOME\bin\cargo.exe" install tauri-cli --version "^2.0" --locked 2>&1 | Tee-Object -Variable cargoOut
Write-Host "  ✓ tauri-cli instalado" -ForegroundColor Green

# ===== activate-env.ps1 =====
Write-Host "`nCriando activate-env.ps1..." -ForegroundColor Green
$activateContent = @"
# Ativa toolchain isolada na SESSÃO ATUAL do PowerShell
`$env:RUSTUP_HOME = "$toolchainDir\rust\rustup"
`$env:CARGO_HOME  = "$toolchainDir\rust\cargo"
`$env:Path = "`$env:CARGO_HOME\bin;$toolchainDir\node;`$env:Path"
Write-Host "Ambiente Mente Foco ativado." -ForegroundColor Green
"@
$activateContent | Out-File -Encoding utf8 "$PSScriptRoot\activate-env.ps1"

Write-Host "`n============================================================" -ForegroundColor Cyan
Write-Host " ✓ SETUP CONCLUÍDO" -ForegroundColor Green
Write-Host "============================================================" -ForegroundColor Cyan
Write-Host "Próximos passos:" -ForegroundColor Yellow
Write-Host "  1. Instale dependências:    .\scripts\activate-env.ps1; pnpm install" -ForegroundColor White
Write-Host "  2. Modo desenvolvimento:    .\scripts\dev.ps1" -ForegroundColor White
Write-Host "  3. Gerar instalador (.msi): .\scripts\build.ps1" -ForegroundColor White
