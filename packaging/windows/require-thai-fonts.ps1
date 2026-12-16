# The Thai faces a oPDF release must embed. A build made without them still runs (the app falls
# back to other fonts), so a missing face would otherwise go unnoticed until a user sees it.
$script:RequiredThaiFaces = @(
  @('Sarabun', 'Regular'), @('Sarabun', 'Medium'), @('Sarabun', 'SemiBold'),
  @('THSarabun', 'Regular'), @('THSarabun', 'Bold'), @('THSarabun', 'Italic'), @('THSarabun', 'BoldItalic')
)

# Throws unless the craft-fonts checkout at $dir lists every required Thai face in
# fonts/manifest.txt and each listed file exists and is not empty.
function Assert-RequiredThaiFonts([string] $dir) {
  $manifest = Join-Path $dir 'fonts/manifest.txt'
  if (-not (Test-Path -LiteralPath $manifest -PathType Leaf)) { throw "Thai font check: no fonts/manifest.txt in $dir" }
  $rows = @{}
  foreach ($line in Get-Content -LiteralPath $manifest) {
    if ($line.Trim() -eq '' -or $line.TrimStart().StartsWith('#')) { continue }
    $f = @($line -split ' \| ' | ForEach-Object { $_.Trim() })
    if ($f.Count -ge 3) { $rows["$($f[0])|$($f[1])"] = $f[2].Replace('\', '/') }
  }
  $missing = @()
  foreach ($face in $script:RequiredThaiFaces) {
    $path = $rows["$($face[0])|$($face[1])"]
    if (-not $path) { $missing += "$($face[0]) $($face[1]): not listed in the manifest"; continue }
    $file = Join-Path $dir $path
    if (-not (Test-Path -LiteralPath $file -PathType Leaf) -or (Get-Item -LiteralPath $file).Length -eq 0) {
      $missing += "$($face[0]) $($face[1]): file missing or empty ($path)"
    }
  }
  if ($missing.Count -gt 0) {
    throw ("Thai font check failed for ${dir}:`n  " + ($missing -join "`n  ") +
      "`nA build without these would silently drop the Thai fonts. Fix the craft-fonts folder, or pass -AllowMissingThaiFonts to build anyway.")
  }
}
