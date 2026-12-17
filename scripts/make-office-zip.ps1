# Builds FileSprint and writes dist\FileSprint-win-x64.zip: the programs, install.ps1 and Install-FileSprint.cmd.
# On another PC: unzip, double-click Install-FileSprint.cmd (no Rust needed there). -NoBuild packs what is already built.
param([switch]$NoBuild)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$rel = Join-Path $root "target\release"
if (-not $NoBuild) {
    Push-Location $root
    cargo build --release -p rf-app -p rf-dialog -p rf-shellguard
    if ($LASTEXITCODE -ne 0) { Pop-Location; throw "The build failed." }
    Pop-Location
}
$stage = Join-Path $root "dist\FileSprint"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory $stage -Force | Out-Null
foreach ($f in 'filesprint.exe', 'directlook.exe', 'filesprint_dialog.dll', 'filesprint-shellguard.exe') {
    $p = Join-Path $rel $f
    if (-not (Test-Path $p)) { throw "Not found: $p" }
    Copy-Item $p $stage
}
Copy-Item (Join-Path $PSScriptRoot "install.ps1"), (Join-Path $root "Install-FileSprint.cmd"), (Join-Path $root "LICENSE"), (Join-Path $root "NOTICE.md") $stage
$zip = Join-Path $root "dist\FileSprint-win-x64.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip
Write-Host "Written: $zip"
