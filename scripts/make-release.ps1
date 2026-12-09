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

# the native WinUI 3 app (self-contained: needs neither .NET nor the Windows App SDK installed)
& powershell -NoProfile -ExecutionPolicy Bypass -File "$Root\windows\build.ps1" -Publish
if ($LASTEXITCODE -ne 0) { throw "windows\build.ps1 failed ($LASTEXITCODE)" }
$Publish = Join-Path $Root "target\winui-publish\win-x64"

Remove-Item -Recurse -Force $Stage, $Zip -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $Stage | Out-Null
Copy-Item "$Publish\*" $Stage -Recurse
Copy-Item "$Root\LICENSE" $Stage
Compress-Archive $Stage $Zip
Remove-Item -Recurse -Force $Stage

$hash = (Get-FileHash $Zip -Algorithm SHA256).Hash.ToLower()
"$hash  $(Split-Path $Zip -Leaf)" | Set-Content "$Out\SHA256SUMS-$Version-windows.txt" -Encoding ascii
Write-Host "done: $Zip"
