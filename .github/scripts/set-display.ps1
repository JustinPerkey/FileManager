# Sets the primary display to at least -MinWidth x -MinHeight, or exits 1.
# Does nothing if the display is already that large. The screenshot harness
# and its capture tests need a screen larger than the biggest scenario
# (1366x800 client area; the frame adds about 40x16 px and the harness parks
# the mouse cursor outside the window). Display scale is not touched.
param([int]$MinWidth = 1600, [int]$MinHeight = 900)

Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class Display {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Ansi)]
  public struct DEVMODE {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmDeviceName;
    public short dmSpecVersion; public short dmDriverVersion; public short dmSize; public short dmDriverExtra;
    public int dmFields;
    public int dmPositionX; public int dmPositionY; public int dmDisplayOrientation; public int dmDisplayFixedOutput;
    public short dmColor; public short dmDuplex; public short dmYResolution; public short dmTTOption; public short dmCollate;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmFormName;
    public short dmLogPixels; public int dmBitsPerPel; public int dmPelsWidth; public int dmPelsHeight;
    public int dmDisplayFlags; public int dmDisplayFrequency;
    public int dmICMMethod; public int dmICMIntent; public int dmMediaType; public int dmDitherType;
    public int dmReserved1; public int dmReserved2; public int dmPanningWidth; public int dmPanningHeight;
  }
  [DllImport("user32.dll", CharSet = CharSet.Ansi)]
  static extern bool EnumDisplaySettings(string device, int mode, ref DEVMODE dm);
  [DllImport("user32.dll", CharSet = CharSet.Ansi)]
  static extern int ChangeDisplaySettingsEx(string device, ref DEVMODE dm, IntPtr hwnd, int flags, IntPtr param);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int index);
  const int DM_PELSWIDTH = 0x80000, DM_PELSHEIGHT = 0x100000, CDS_UPDATEREGISTRY = 1;
  static DEVMODE New() { var dm = new DEVMODE(); dm.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE)); return dm; }
  public static string[] Modes() {
    var seen = new SortedSet<string>(); var dm = New();
    for (int i = 0; EnumDisplaySettings(null, i, ref dm); i++) seen.Add(dm.dmPelsWidth.ToString("D5") + "x" + dm.dmPelsHeight.ToString("D5"));
    return new List<string>(seen).ToArray();
  }
  public static int Set(int width, int height) {
    var dm = New();
    if (!EnumDisplaySettings(null, -1, ref dm)) return -100;
    dm.dmPelsWidth = width; dm.dmPelsHeight = height; dm.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT;
    return ChangeDisplaySettingsEx(null, ref dm, IntPtr.Zero, CDS_UPDATEREGISTRY, IntPtr.Zero);
  }
}
"@
function Get-Size { "$([Display]::GetSystemMetrics(0))x$([Display]::GetSystemMetrics(1))" }
function Big-Enough { [Display]::GetSystemMetrics(0) -ge $MinWidth -and [Display]::GetSystemMetrics(1) -ge $MinHeight }
$before = Get-Size
if (Big-Enough) { Write-Host "display: $before (already at least ${MinWidth}x${MinHeight}; unchanged)"; exit 0 }
$modes = [Display]::Modes() | ForEach-Object { $w, $h = $_ -split 'x'; [pscustomobject]@{ W = [int]$w; H = [int]$h } }
Write-Host "modes the adapter lists: $(($modes | ForEach-Object { "$($_.W)x$($_.H)" } | Select-Object -Unique) -join ' ')"
$candidates = @(@(1920, 1080), @(1600, 900))
$largest = $modes | Where-Object { $_.W -ge $MinWidth -and $_.H -ge $MinHeight } | Sort-Object { $_.W * $_.H } -Descending | Select-Object -First 1
if ($largest) { $candidates += , @($largest.W, $largest.H) }
foreach ($c in $candidates) {
  if (Big-Enough) { break }
  $rc = [Display]::Set($c[0], $c[1])
  Write-Host "ChangeDisplaySettingsEx $($c[0])x$($c[1]) returned $rc (0 = DISP_CHANGE_SUCCESSFUL)"
  Start-Sleep -Seconds 2
}
if (-not (Big-Enough)) {
  Write-Host "falling back to Set-DisplayResolution"
  foreach ($c in $candidates) {
    if (Big-Enough) { break }
    try {
      Set-DisplayResolution -Width $c[0] -Height $c[1] -Force
      Write-Host "Set-DisplayResolution $($c[0])x$($c[1]) succeeded"
    } catch {
      Write-Host "Set-DisplayResolution $($c[0])x$($c[1]) failed: $_"
    }
    Start-Sleep -Seconds 2
  }
}
$after = Get-Size
Write-Host "display: $after (before: $before)"
if (-not (Big-Enough)) { Write-Error "the display is $after; at least ${MinWidth}x${MinHeight} is needed"; exit 1 }
