<#
  Genera gli asset animati incorporati nella DLL (assets/kirito/*.kanim) a partire dalle GIF originali.

  Formato .kanim (little endian):
    "KAN1"  u16 larghezza  u16 altezza  u16 fotogrammi  u16 riservato
    per ogni fotogramma: u16 durata_ms  u16 riservato  u32 lunghezza  <deflate raw>
  Ogni fotogramma e' BGRA (alfa non premoltiplicato) in XOR con il fotogramma precedente
  (il primo in XOR con zero), poi compresso deflate: le parti ferme diventano quasi gratis.

  Uso:  .\tools\make-kirito-assets.ps1 [-LogoDir E:\logo]
#>
param(
    [string]$LogoDir = 'E:\logo',
    [string]$OutDir = (Join-Path $PSScriptRoot '..\assets\kirito')
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.IO;
using System.IO.Compression;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class KiritoAnim {
    // srcRect: porzione della GIF da usare; step: tiene un fotogramma ogni `step`.
    // keyBg: se >= 0, rende trasparente lo sfondo scuro (distanza dal colore keyBg RGB).
    public static void Build(string gifPath, string outPath, Rectangle srcRect, int outW, int outH,
                             int step, int keyBg, string previewPath) {
        using (var gif = Image.FromFile(gifPath)) {
            var dim = new FrameDimension(gif.FrameDimensionsList[0]);
            int count = gif.GetFrameCount(dim);
            int[] delays = new int[count];
            try {
                var p = gif.GetPropertyItem(0x5100);
                for (int i = 0; i < count; i++) delays[i] = Math.Max(2, BitConverter.ToInt32(p.Value, i * 4)) * 10;
            } catch { for (int i = 0; i < count; i++) delays[i] = 40; }

            int kept = (count + step - 1) / step;
            byte[] prev = new byte[outW * outH * 4];
            byte[] cur = new byte[outW * outH * 4];
            byte[] delta = new byte[outW * outH * 4];
            using (var fs = File.Create(outPath))
            using (var bw = new BinaryWriter(fs)) {
                bw.Write(new byte[] { (byte)'K', (byte)'A', (byte)'N', (byte)'1' });
                bw.Write((ushort)outW); bw.Write((ushort)outH); bw.Write((ushort)kept); bw.Write((ushort)0);
                for (int f = 0; f < count; f += step) {
                    gif.SelectActiveFrame(dim, f);
                    using (var bmp = new Bitmap(outW, outH, PixelFormat.Format32bppArgb)) {
                        using (var g = Graphics.FromImage(bmp)) {
                            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                            g.CompositingQuality = CompositingQuality.HighQuality;
                            using (var ia = new ImageAttributes()) {
                                ia.SetWrapMode(WrapMode.TileFlipXY);
                                g.DrawImage(gif, new Rectangle(0, 0, outW, outH),
                                    srcRect.X, srcRect.Y, srcRect.Width, srcRect.Height, GraphicsUnit.Pixel, ia);
                            }
                        }
                        if (previewPath != null && f == 0) bmp.Save(previewPath, ImageFormat.Png);
                        var bd = bmp.LockBits(new Rectangle(0, 0, outW, outH), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
                        for (int y = 0; y < outH; y++)
                            Marshal.Copy(bd.Scan0 + y * bd.Stride, cur, y * outW * 4, outW * 4);
                        bmp.UnlockBits(bd);
                    }
                    if (keyBg >= 0) KeyOut(cur, keyBg);
                    for (int i = 0; i < cur.Length; i++) delta[i] = (byte)(cur[i] ^ prev[i]);
                    byte[] comp;
                    using (var ms = new MemoryStream()) {
                        using (var ds = new DeflateStream(ms, CompressionMode.Compress, true)) ds.Write(delta, 0, delta.Length);
                        comp = ms.ToArray();
                    }
                    int d = 0;
                    for (int k = f; k < Math.Min(count, f + step); k++) d += delays[k];
                    bw.Write((ushort)Math.Min(d, 60000)); bw.Write((ushort)0);
                    bw.Write((uint)comp.Length); bw.Write(comp);
                    var t = prev; prev = cur; cur = t;
                }
            }
        }
    }

    // Sfondo scuro -> trasparente, con bordo morbido. Il colore viene "de-mischiato" dallo sfondo.
    static void KeyOut(byte[] px, int bg) {
        int br = (bg >> 16) & 255, bgc = (bg >> 8) & 255, bb = bg & 255;
        for (int i = 0; i < px.Length; i += 4) {
            int b = px[i], g = px[i + 1], r = px[i + 2];
            int dist = Math.Max(Math.Abs(r - br), Math.Max(Math.Abs(g - bgc), Math.Abs(b - bb)));
            double a = Math.Min(1.0, Math.Max(0.0, (dist - 10) / 90.0));
            if (a <= 0.0) { px[i] = px[i + 1] = px[i + 2] = px[i + 3] = 0; continue; }
            px[i]     = Clamp((b - bb * (1 - a)) / a);
            px[i + 1] = Clamp((g - bgc * (1 - a)) / a);
            px[i + 2] = Clamp((r - br * (1 - a)) / a);
            px[i + 3] = (byte)Math.Round(a * 255);
        }
    }
    static byte Clamp(double v) { return (byte)Math.Max(0, Math.Min(255, Math.Round(v))); }
}
'@

New-Item -ItemType Directory -Force $OutDir | Out-Null
$OutDir = (Resolve-Path $OutDir).Path
$preview = Join-Path $env:TEMP 'kirito-assets-preview'
New-Item -ItemType Directory -Force $preview | Out-Null

# Banner: samurai 960x540 -> striscia 3.43:1 (stesso rapporto del banner del menu), 2x per schermi 4K.
[KiritoAnim]::Build((Join-Path $LogoDir 'kirito1337-discord-samurai.gif'), (Join-Path $OutDir 'banner.kanim'),
    [System.Drawing.Rectangle]::new(0, 150, 960, 280), 768, 224, 2, -1, (Join-Path $preview 'banner.png'))

# Logo animato (katana -> K): ritaglio centrale, sfondo #0B0B10 reso trasparente.
[KiritoAnim]::Build((Join-Path $LogoDir 'kirito1337-discord-animated logo.gif'), (Join-Path $OutDir 'logo.kanim'),
    [System.Drawing.Rectangle]::new(48, 48, 416, 416), 160, 160, 2, 0x0B0B10, (Join-Path $preview 'logo.png'))

Get-ChildItem $OutDir | ForEach-Object { '{0,-14} {1,10:N0} byte' -f $_.Name, $_.Length }
"Anteprime: $preview"
