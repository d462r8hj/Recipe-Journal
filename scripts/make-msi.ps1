# Builds target\release-files\Recipe-Journal-<version>-windows-x64.msi (all-users installer, Program Files).
# Needs the WiX Toolset 5:  dotnet tool install --global wix --version 5.0.2
#                           wix extension add -g WixToolset.UI.wixext/5.0.2
# usage: powershell -ExecutionPolicy Bypass -File scripts\make-msi.ps1 0.5.0.2   (MSI versions are numeric: x.y.z[.w])
param([Parameter(Mandatory = $true)][string]$Version, [string]$Wix = "wix")
$ErrorActionPreference = "Stop"
$Root = (Resolve-Path "$PSScriptRoot\..").Path
$Out = Join-Path $Root "target\release-files"
$Stage = Join-Path $Out "msi-source"

# the native WinUI 3 app (self-contained: needs neither .NET nor the Windows App SDK installed)
& powershell -NoProfile -ExecutionPolicy Bypass -File "$Root\windows\build.ps1" -Publish
if ($LASTEXITCODE -ne 0) { throw "windows\build.ps1 failed ($LASTEXITCODE)" }
$Publish = Join-Path $Root "target\winui-publish\win-x64"

Remove-Item -Recurse -Force $Stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $Stage | Out-Null
Copy-Item "$Publish\*" $Stage -Recurse
Copy-Item "$Root\LICENSE" $Stage

# license text as RTF for the installer's license page
function ConvertTo-Rtf([string]$Text) {
    $sb = New-Object Text.StringBuilder '{\rtf1\ansi\deff0{\fonttbl{\f0 Segoe UI;}}\f0\fs20 '
    foreach ($ch in $Text.ToCharArray()) {
        if ($ch -eq "`n") { [void]$sb.Append('\par ') }
        elseif ($ch -eq "`r") { }
        elseif ($ch -eq '\' -or $ch -eq '{' -or $ch -eq '}') { [void]$sb.Append('\' + $ch) }
        elseif ([int]$ch -gt 127) { [void]$sb.Append('\u' + [int]$ch + '?') }
        else { [void]$sb.Append($ch) }
    }
    [void]$sb.Append('}')
    $sb.ToString()
}
$Rtf = Join-Path $Stage "license.rtf"
[IO.File]::WriteAllText($Rtf, (ConvertTo-Rtf ([IO.File]::ReadAllText("$Root\LICENSE"))), [Text.Encoding]::ASCII)

$Msi = Join-Path $Out "Recipe-Journal-$Version-windows-x64.msi"
Remove-Item $Msi -ErrorAction SilentlyContinue
& $Wix build "$Root\packaging\windows\Recipe-Journal.wxs" -arch x64 -ext WixToolset.UI.wixext -culture en-US `
    -d Version=$Version -d SourceDir=$Stage -d LicenseRtf=$Rtf -o $Msi
if ($LASTEXITCODE -ne 0) { throw "wix build failed ($LASTEXITCODE)" }
Remove-Item -Recurse -Force $Stage

$hash = (Get-FileHash $Msi -Algorithm SHA256).Hash.ToLower()
"$hash  $(Split-Path $Msi -Leaf)" | Set-Content "$Out\SHA256SUMS-$Version-msi.txt" -Encoding ascii
Write-Host "done: $Msi"
