# Diagnostics for two PNGs that differ: prints their sizes and, when the sizes
# match, the count and bounding box of the differing pixels. Never fails.
param([Parameter(Mandatory)][string]$A, [Parameter(Mandatory)][string]$B)

Add-Type -AssemblyName System.Drawing
# On PowerShell 7 System.Drawing is a facade; reference the assemblies that hold the types.
$refs = @([System.Drawing.Bitmap].Assembly.Location, [System.Drawing.Rectangle].Assembly.Location) | Select-Object -Unique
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
        return new[] { sizes, "  sizes differ; no pixel comparison" };
      var px = Pixels(x); var py = Pixels(y);
      int n = 0, x0 = x.Width, y0 = x.Height, x1 = -1, y1 = -1;
      for (int i = 0; i < px.Length; i++) {
        if (px[i] == py[i]) continue;
        n++;
        int cx = i % x.Width, cy = i / x.Width;
        if (cx < x0) x0 = cx; if (cx > x1) x1 = cx;
        if (cy < y0) y0 = cy; if (cy > y1) y1 = cy;
      }
      return new[] { sizes, "  differing pixels: " + n + ", box " + x0 + "," + y0 + " - " + x1 + "," + y1 };
    }
  }
}
"@
[ImageDiff]::Compare($A, $B)
