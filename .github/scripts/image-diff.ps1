# Compares two PNGs: prints both sizes and, when the sizes match, the count and
# bounding box of the differing pixels, then one machine-readable last line:
#   RESULT size=same|different pixels=<n> box=<x0>,<y0>-<x1>,<y1>|none
# It fails loudly: a compile, load or decode error propagates (and the script
# exits non-zero). The caller (compare-runs.ps1) decides what a failure means.
#   image-diff.ps1 -A <png> -B <png>
#   image-diff.ps1 -SelfTest        # draws its own PNGs; prints "image-diff self-test: ok" or throws
[CmdletBinding(DefaultParameterSetName = 'Diff')]
param(
  [Parameter(Mandatory, ParameterSetName = 'Diff')][string]$A,
  [Parameter(Mandatory, ParameterSetName = 'Diff')][string]$B,
  [Parameter(ParameterSetName = 'SelfTest')][switch]$SelfTest
)
$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName System.Drawing
# Touch the type so its assembly is loaded before the list below is built.
$null = [System.Drawing.Bitmap]
# On current PowerShell, System.Drawing is a facade and the GDI+ types live in
# System.Private.Windows.GdiPlus and System.Private.Windows.Core. The C# needs
# every assembly that holds a type it uses, directly or as a base or interface.
$bitmapAssembly = [System.Drawing.Bitmap].Assembly
$refs = @($bitmapAssembly.Location, [System.Drawing.Rectangle].Assembly.Location)
$refs += [AppDomain]::CurrentDomain.GetAssemblies() |
  Where-Object {
    -not $_.IsDynamic -and
    ($_.GetName().Name -like 'System.Drawing*' -or $_.GetName().Name -like 'System.Private.Windows*')
  } |
  ForEach-Object { $_.Location }
# They may not be loaded yet when Add-Type compiles; look next to System.Drawing.Common.
$folder = Split-Path -Parent $bitmapAssembly.Location
foreach ($name in 'System.Private.Windows.GdiPlus.dll', 'System.Private.Windows.Core.dll') {
  $candidate = Join-Path $folder $name
  if (Test-Path -LiteralPath $candidate) { $refs += $candidate }
}
$refs = @($refs | Where-Object { $_ } | Select-Object -Unique)

# compare-runs.ps1 calls this script once per differing pair, in one process:
# compile only once.
if (-not ('ImageDiff' -as [type])) {
  Add-Type -ReferencedAssemblies $refs -TypeDefinition @"
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
public static class ImageDiff {
  static int[] Pixels(Bitmap bmp) {
    var r = new Rectangle(0, 0, bmp.Width, bmp.Height);
    var data = bmp.LockBits(r, ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
    try {
      var buf = new int[bmp.Width * bmp.Height];
      for (int y = 0; y < bmp.Height; y++)
        Marshal.Copy(IntPtr.Add(data.Scan0, y * data.Stride), buf, y * bmp.Width, bmp.Width);
      return buf;
    } finally { bmp.UnlockBits(data); }
  }
  public static string[] Compare(string a, string b) {
    using (var x = new Bitmap(a))
    using (var y = new Bitmap(b)) {
      var sizes = "  sizes: run1 " + x.Width + "x" + x.Height + ", run2 " + y.Width + "x" + y.Height;
      if (x.Width != y.Width || x.Height != y.Height)
        return new[] { sizes, "  sizes differ; no pixel comparison", "RESULT size=different pixels=0 box=none" };
      var px = Pixels(x); var py = Pixels(y);
      int n = 0, x0 = x.Width, y0 = x.Height, x1 = -1, y1 = -1;
      for (int i = 0; i < px.Length; i++) {
        if (px[i] == py[i]) continue;
        n++;
        int cx = i % x.Width, cy = i / x.Width;
        if (cx < x0) x0 = cx; if (cx > x1) x1 = cx;
        if (cy < y0) y0 = cy; if (cy > y1) y1 = cy;
      }
      var box = n == 0 ? "none" : x0 + "," + y0 + "-" + x1 + "," + y1;
      return new[] {
        sizes,
        "  differing pixels: " + n + ", box " + (n == 0 ? "none" : x0 + "," + y0 + " - " + x1 + "," + y1),
        "RESULT size=same pixels=" + n + " box=" + box
      };
    }
  }
}
"@
}

if (-not $SelfTest) {
  [ImageDiff]::Compare($A, $B)
  return
}

# --- self-test -----------------------------------------------------------
function New-TestPng([string]$Path, [int]$Width, [int]$Height, [int[][]]$Dots) {
  $bmp = New-Object System.Drawing.Bitmap $Width, $Height, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  try {
    for ($yy = 0; $yy -lt $Height; $yy++) {
      for ($xx = 0; $xx -lt $Width; $xx++) { $bmp.SetPixel($xx, $yy, [System.Drawing.Color]::White) }
    }
    foreach ($d in $Dots) { $bmp.SetPixel($d[0], $d[1], [System.Drawing.Color]::Black) }
    $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
  } finally { $bmp.Dispose() }
}
function Assert-Result([string[]]$Lines, [string]$Expected) {
  $last = $Lines | Select-Object -Last 1
  if ($last -ne $Expected) { throw "image-diff self-test: expected '$Expected', got '$last'" }
}

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("image-diff-selftest-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force $tmp | Out-Null
try {
  $white = Join-Path $tmp 'white.png'
  $dots = Join-Path $tmp 'dots.png'
  $tall = Join-Path $tmp 'tall.png'
  New-TestPng $white 8 6 @()
  # Two pixels changed: (1,1) and (6,4).
  $two = [int[][]]@(@(1, 1), @(6, 4))
  New-TestPng $dots 8 6 $two
  New-TestPng $tall 8 7 @()
  Assert-Result ([ImageDiff]::Compare($white, $white)) 'RESULT size=same pixels=0 box=none'
  Assert-Result ([ImageDiff]::Compare($white, $dots)) 'RESULT size=same pixels=2 box=1,1-6,4'
  Assert-Result ([ImageDiff]::Compare($white, $tall)) 'RESULT size=different pixels=0 box=none'
} finally {
  Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
Write-Host 'image-diff self-test: ok'
