# The screenshot determinism gate: compares the PNGs of the harness's two runs.
#   compare-runs.ps1 -Run1 shots\run1 -Run2 shots\run2 -Out shots\determinism.txt [-MaxPixels 16]
#   compare-runs.ps1 -SelfTest      # prints "compare-runs self-test: ok" or exits 1
#
# Compares the union of PNG names in both folders. Per image:
#   missing from a folder          -> failure ("MISSING in runN: <name>")
#   byte-identical                 -> "identical: <name>"
#   otherwise image-diff.ps1 runs, and "DIFFERENT: <name>" and its lines follow:
#     sizes differ                 -> failure
#     more than -MaxPixels pixels  -> failure
#     1..-MaxPixels pixels         -> reported, passes ("within tolerance")
# Fail closed: if the diff helper throws or prints no parsable RESULT line, that
# is a failure too (the check could not run). No PNGs at all is a failure.
# determinism.txt is always written and printed first; other plans read it by
# the "identical:" and "DIFFERENT:" line prefixes. The threshold's one home is
# the -MaxPixels default below.
[CmdletBinding(DefaultParameterSetName = 'Compare')]
param(
  [Parameter(Mandatory, ParameterSetName = 'Compare')][string]$Run1,
  [Parameter(Mandatory, ParameterSetName = 'Compare')][string]$Run2,
  [Parameter(Mandatory, ParameterSetName = 'Compare')][string]$Out,
  [Parameter(ParameterSetName = 'Compare')][int]$MaxPixels = 16,
  [Parameter(ParameterSetName = 'SelfTest')][switch]$SelfTest
)
$ErrorActionPreference = 'Stop'
$imageDiff = Join-Path $PSScriptRoot 'image-diff.ps1'
$leq = [string][char]0x2264

# Returns @{ Lines; Failures }: the determinism.txt lines and one message per failing image.
function Invoke-RunComparison([string]$Dir1, [string]$Dir2, [int]$Max) {
  $lines = New-Object System.Collections.Generic.List[string]
  $failures = New-Object System.Collections.Generic.List[string]
  $names1 = @(Get-ChildItem -LiteralPath $Dir1 -Filter *.png -File -ErrorAction SilentlyContinue | ForEach-Object { $_.Name })
  $names2 = @(Get-ChildItem -LiteralPath $Dir2 -Filter *.png -File -ErrorAction SilentlyContinue | ForEach-Object { $_.Name })
  $names = @(@($names1) + @($names2) | Sort-Object -Unique)
  if ($names.Count -eq 0) {
    $lines.Add('no screenshots were written')
    $failures.Add('no screenshots were written')
  }
  foreach ($name in $names) {
    if ($names1 -notcontains $name) { $lines.Add("MISSING in run1: $name"); $failures.Add("$name is missing in run1"); continue }
    if ($names2 -notcontains $name) { $lines.Add("MISSING in run2: $name"); $failures.Add("$name is missing in run2"); continue }
    try {
      $p1 = (Resolve-Path -LiteralPath (Join-Path $Dir1 $name)).Path
      $p2 = (Resolve-Path -LiteralPath (Join-Path $Dir2 $name)).Path
      if ((Get-FileHash -LiteralPath $p1).Hash -eq (Get-FileHash -LiteralPath $p2).Hash) { $lines.Add("identical: $name"); continue }
      $lines.Add("DIFFERENT: $name")
      $helper = @(& $imageDiff -A $p1 -B $p2 | ForEach-Object { [string]$_ })
      foreach ($l in $helper) { $lines.Add($l) }
      $result = $helper | Where-Object { $_ -match '^RESULT ' } | Select-Object -Last 1
      if (-not $result) { throw 'the helper printed no RESULT line' }
      if ($result -notmatch '^RESULT size=(same|different) pixels=(\d+) box=(\S+)$') { throw "unparsable RESULT line: $result" }
      $size = $Matches[1]
      $pixels = [int]$Matches[2]
      if ($size -eq 'different') {
        $lines.Add('  FAIL: the image size differs between the runs')
        $failures.Add("$name changed size between the runs")
      } elseif ($pixels -gt $Max) {
        $lines.Add("  FAIL: $pixels differing pixels (more than $Max)")
        $failures.Add("$name has $pixels differing pixels (more than $Max)")
      } else {
        $lines.Add("  (within tolerance: $pixels $leq $Max)")
      }
    } catch {
      $lines.Add("  diff failed: $_")
      $failures.Add("image diff failed for $name; the determinism check cannot run")
    }
  }
  [pscustomobject]@{ Lines = $lines; Failures = $failures }
}

if (-not $SelfTest) {
  $r = Invoke-RunComparison $Run1 $Run2 $MaxPixels
  $dir = Split-Path -Parent $Out
  if ($dir) { New-Item -ItemType Directory -Force $dir | Out-Null }
  $r.Lines | Set-Content -LiteralPath $Out
  $r.Lines | ForEach-Object { Write-Host $_ }
  if ($r.Failures.Count -gt 0) {
    Write-Host 'determinism check FAILED:'
    foreach ($f in $r.Failures) { Write-Host "  - $f" }
    exit 1
  }
  Write-Host "determinism check passed (threshold: $MaxPixels pixels per image)"
  exit 0
}

# --- self-test -----------------------------------------------------------
Add-Type -AssemblyName System.Drawing
function New-SelfTestPng([string]$Path, [int]$Width, [int]$Height, [int]$DotCount) {
  $bmp = New-Object System.Drawing.Bitmap $Width, $Height, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  try {
    for ($yy = 0; $yy -lt $Height; $yy++) {
      for ($xx = 0; $xx -lt $Width; $xx++) { $bmp.SetPixel($xx, $yy, [System.Drawing.Color]::White) }
    }
    # DotCount black pixels along the top row.
    for ($i = 0; $i -lt $DotCount; $i++) { $bmp.SetPixel($i, 0, [System.Drawing.Color]::Black) }
    $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
  } finally { $bmp.Dispose() }
}

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("compare-runs-selftest-" + [guid]::NewGuid().ToString('N'))
$bad = New-Object System.Collections.Generic.List[string]
try {
  $cases = @(
    @{ Name = 'identical pair passes'; W2 = 20; H2 = 4; Dots = 0; OnlyIn1 = $false; Fail = $false; Expect = 'identical: a.png' },
    @{ Name = '2 differing pixels pass, reported'; W2 = 20; H2 = 4; Dots = 2; OnlyIn1 = $false; Fail = $false; Expect = 'DIFFERENT: a.png' },
    @{ Name = '16 differing pixels pass (the threshold itself)'; W2 = 20; H2 = 4; Dots = 16; OnlyIn1 = $false; Fail = $false; Expect = 'DIFFERENT: a.png' },
    @{ Name = '17 differing pixels fail'; W2 = 20; H2 = 4; Dots = 17; OnlyIn1 = $false; Fail = $true; Expect = 'DIFFERENT: a.png' },
    @{ Name = 'different sizes fail'; W2 = 20; H2 = 5; Dots = 0; OnlyIn1 = $false; Fail = $true; Expect = 'DIFFERENT: a.png' },
    @{ Name = 'a name missing from one folder fails'; W2 = 20; H2 = 4; Dots = 0; OnlyIn1 = $true; Fail = $true; Expect = 'MISSING in run2: a.png' }
  )
  $i = 0
  foreach ($c in $cases) {
    $i++
    $d1 = Join-Path $tmp "c$i\run1"
    $d2 = Join-Path $tmp "c$i\run2"
    New-Item -ItemType Directory -Force $d1, $d2 | Out-Null
    New-SelfTestPng (Join-Path $d1 'a.png') 20 4 0
    if (-not $c.OnlyIn1) { New-SelfTestPng (Join-Path $d2 'a.png') $c.W2 $c.H2 $c.Dots }
    $r = Invoke-RunComparison $d1 $d2 16
    $failed = $r.Failures.Count -gt 0
    if ($failed -ne $c.Fail) { $bad.Add("$($c.Name): expected fail=$($c.Fail), got fail=$failed; lines: $($r.Lines -join ' | ')") }
    elseif ($r.Lines -notcontains $c.Expect) { $bad.Add("$($c.Name): expected the line '$($c.Expect)'; lines: $($r.Lines -join ' | ')") }
  }
  # The helper throws (a .png that is not a PNG, different bytes): fail closed.
  $b1 = Join-Path $tmp 'bad\run1'
  $b2 = Join-Path $tmp 'bad\run2'
  New-Item -ItemType Directory -Force $b1, $b2 | Out-Null
  Set-Content -LiteralPath (Join-Path $b1 'a.png') -Value 'not a png, one'
  Set-Content -LiteralPath (Join-Path $b2 'a.png') -Value 'not a png, two'
  $r = Invoke-RunComparison $b1 $b2 16
  if ($r.Failures.Count -eq 0) { $bad.Add('a helper that throws: expected a failure') }
  elseif (-not ($r.Lines | Where-Object { $_ -like '  diff failed:*' })) { $bad.Add("a helper that throws: expected a 'diff failed' line; lines: $($r.Lines -join ' | ')") }
  # No PNGs at all fails.
  $e1 = Join-Path $tmp 'empty\run1'
  $e2 = Join-Path $tmp 'empty\run2'
  New-Item -ItemType Directory -Force $e1, $e2 | Out-Null
  $r = Invoke-RunComparison $e1 $e2 16
  if ($r.Failures.Count -eq 0) { $bad.Add('no screenshots at all: expected a failure') }
} finally {
  Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
if ($bad.Count -gt 0) {
  $bad | ForEach-Object { Write-Host "compare-runs self-test: $_" }
  exit 1
}
Write-Host 'compare-runs self-test: ok'
exit 0
