# Checks Assert-RequiredThaiFonts on throwaway font folders; needs no real fonts.
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'require-thai-fonts.ps1')
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("thai-fonts-test-" + [guid]::NewGuid())
function New-FontDir([string[]] $omit) {
  $d = Join-Path $tmp ([guid]::NewGuid()); New-Item -ItemType Directory -Force (Join-Path $d 'fonts') | Out-Null
  $rows = @()
  foreach ($face in $script:RequiredThaiFaces) {
    if ($omit -contains "$($face[0])|$($face[1])") { continue }
    $rel = "fonts/$($face[0])/$($face[1]).ttf"
    New-Item -ItemType Directory -Force (Split-Path (Join-Path $d $rel)) | Out-Null
    Set-Content -LiteralPath (Join-Path $d $rel) -Value 'x'
    $rows += "$($face[0]) | $($face[1]) | $rel | Thai,Latn | OFL-1.1 | n/a | 00"
  }
  Set-Content -LiteralPath (Join-Path $d 'fonts/manifest.txt') -Value (@('# comment') + $rows)
  $d
}
function Expect-Throw([string] $what, [scriptblock] $block, [string] $pattern) {
  try { & $block } catch { if ($_.Exception.Message -notmatch $pattern) { throw "$what threw the wrong error: $($_.Exception.Message)" }; Write-Output "ok: $what"; return }
  throw "$what did not throw"
}
try {
  Assert-RequiredThaiFonts (New-FontDir @()); Write-Output 'ok: complete folder passes'
  Expect-Throw 'missing manifest row' { Assert-RequiredThaiFonts (New-FontDir @('THSarabun|Bold')) } 'THSarabun Bold: not listed'
  $d = New-FontDir @(); [IO.File]::WriteAllBytes((Join-Path $d 'fonts/Sarabun/Medium.ttf'), [byte[]]@())
  Expect-Throw 'empty font file' { Assert-RequiredThaiFonts $d } 'Sarabun Medium: file missing or empty'
  Expect-Throw 'no manifest' { Assert-RequiredThaiFonts (Join-Path $tmp 'nothing') } 'no fonts/manifest.txt'
} finally { Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue }
