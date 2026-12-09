# Extracts the desktop-only translations (German -> English) from src\classic\i18n.rs (EXTRA table)
# into windows\RecipeJournal\Strings\desktop.json, so the WinUI app shows the same texts as the egui app.
# Run again when the table changes:  powershell -File windows\tools\gen-desktop-strings.ps1
$Root = (Resolve-Path "$PSScriptRoot\..\..").Path
$src = [IO.File]::ReadAllText("$Root\src\classic\i18n.rs")
$start = $src.IndexOf("const EXTRA")
$end = $src.IndexOf("];", $start)
$block = $src.Substring($start, $end - $start)
$map = [ordered]@{}
$str = '"((?:[^"\\]|\\.)*)"'
foreach ($m in [regex]::Matches($block, "\(\s*$str\s*,\s*$str\s*\)")) {
    $de = [regex]::Unescape($m.Groups[1].Value)
    $en = [regex]::Unescape($m.Groups[2].Value)
    $map[$de] = $en
}
New-Item -ItemType Directory -Force "$Root\windows\RecipeJournal\Strings" | Out-Null
$json = $map | ConvertTo-Json -Depth 3
[IO.File]::WriteAllText("$Root\windows\RecipeJournal\Strings\desktop.json", $json, (New-Object Text.UTF8Encoding $false))
Write-Host "$($map.Count) texts -> windows\RecipeJournal\Strings\desktop.json"
