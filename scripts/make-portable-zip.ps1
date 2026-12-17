# Builds FileSprint and writes dist\FileSprint-portable.zip: a folder that runs from anywhere (a USB stick, a network share)
# with nothing installed. Start FileSprint.exe in it; settings are kept in its own data\ folder, not in AppData.
# -NoBuild packs what is already built.
#
# The layout is the one crates\rf-win\src\portable.rs looks for:
#   FileSprint.exe   the small launcher (filesprint-launcher.exe), starts current\filesprint.exe
#   .portable        marks the folder as a portable copy
#   current\         the programs
#   data\            made at the first start: settings, layouts, sessions
param([switch]$NoBuild)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$rel = Join-Path $root "target\release"
if (-not $NoBuild) {
    Push-Location $root
    cargo build --release -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher
    if ($LASTEXITCODE -ne 0) { Pop-Location; throw "The build failed." }
    Pop-Location
}
$stage = Join-Path $root "dist\FileSprint-portable"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
$current = Join-Path $stage "current"
New-Item -ItemType Directory $current -Force | Out-Null
foreach ($f in 'filesprint.exe', 'directlook.exe', 'filesprint_dialog.dll', 'filesprint-shellguard.exe', 'filesprint-elevated.exe') {
    $p = Join-Path $rel $f
    if (-not (Test-Path $p)) { throw "Not found: $p" }
    Copy-Item $p $current
}
$launcher = Join-Path $rel "filesprint-launcher.exe"
if (-not (Test-Path $launcher)) { throw "Not found: $launcher" }
Copy-Item $launcher (Join-Path $stage "FileSprint.exe")
Set-Content -Path (Join-Path $stage ".portable") -Value "" -NoNewline
Copy-Item (Join-Path $root "LICENSE"), (Join-Path $root "NOTICE.md") $stage
$zip = Join-Path $root "dist\FileSprint-portable.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
# (the folder itself, so the zip unpacks into one FileSprint-portable folder)
Compress-Archive -Path $stage -DestinationPath $zip
Write-Host "Written: $zip"
