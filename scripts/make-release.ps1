# Builds the Windows release files for a version:
#   target\release-files\Recipe-Journal-<version>-windows-x64.zip
#   target\release-files\SHA256SUMS-<version>-windows.txt
# usage: powershell -ExecutionPolicy Bypass -File scripts\make-release.ps1 0.5.0-alpha.2
param([Parameter(Mandatory = $true)][string]$Version)
$ErrorActionPreference = "Stop"
$Root = (Resolve-Path "$PSScriptRoot\..").Path
$Out = Join-Path $Root "target\release-files"
$Stage = Join-Path $Out "Recipe-Journal-$Version"
$Zip = Join-Path $Out "Recipe-Journal-$Version-windows-x64.zip"

Push-Location $Root
$env:RUSTFLAGS = "-C target-feature=+crt-static"   # runs without the VC++ runtime installed
cargo build --release
$code = $LASTEXITCODE
$env:RUSTFLAGS = $null
Pop-Location
if ($code -ne 0) { throw "cargo build failed ($code)" }

Remove-Item -Recurse -Force $Stage, $Zip -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $Stage | Out-Null
Copy-Item "$Root\target\release\rezeptbuch.exe" "$Stage\Recipe-Journal.exe"
Copy-Item "$Root\LICENSE" $Stage
Compress-Archive $Stage $Zip
Remove-Item -Recurse -Force $Stage

$hash = (Get-FileHash $Zip -Algorithm SHA256).Hash.ToLower()
"$hash  $(Split-Path $Zip -Leaf)" | Set-Content "$Out\SHA256SUMS-$Version-windows.txt" -Encoding ascii
Write-Host "done: $Zip"
