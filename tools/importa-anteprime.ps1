<#
  KIRITO TRAINER: trasforma una cartella di foto dei veicoli nelle anteprime del Vehicle Spawner.

  Uso:
    .\tools\importa-anteprime.ps1 -Foto "C:\percorso\cartella foto"

  Ogni foto (.jpg / .jpeg / .png / .bmp) deve chiamarsi come il veicolo, ad esempio "Akane.jpg"
  o "Dinka Double-T.jpg": la marca davanti e' facoltativa, il menu le abbina in tutti e due i casi.
  Le foto vengono ritagliate a 16:9 e ridotte a 320x180 PNG in out\anteprime\vehicles.
  .\tools\aggiorna.ps1 poi le copia in kiritoStuff\Previews\vehicles del gioco.

  Le anteprime restano sul tuo PC: non entrano nel dll ne' nello ZIP del pacchetto.
#>
param(
    [Parameter(Mandatory = $true)][string]$Foto,
    # cartella di destinazione (predefinita: out\anteprime\vehicles del progetto)
    [string]$Out = ""
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path -Parent $PSScriptRoot
$out = if ($Out) { $Out } else { Join-Path $root 'out\anteprime\vehicles' }
New-Item -ItemType Directory -Force -Path $out | Out-Null

# Stesso nome file che usa il menu (previews::slugify): lettere/cifre minuscole, il resto diventa "_".
function ConvertTo-KiritoSlug([string]$s) {
    $sb = New-Object System.Text.StringBuilder
    $prevUs = $true
    foreach ($ch in $s.ToCharArray()) {
        if (($ch -ge 'a' -and $ch -le 'z') -or ($ch -ge 'A' -and $ch -le 'Z') -or ($ch -ge '0' -and $ch -le '9')) {
            [void]$sb.Append([char]::ToLowerInvariant($ch)); $prevUs = $false
        } elseif (-not $prevUs) {
            [void]$sb.Append('_'); $prevUs = $true
        }
    }
    return $sb.ToString().TrimEnd('_')
}

$W = 320; $H = 180
$files = Get-ChildItem -LiteralPath $Foto -File | Where-Object { $_.Extension -match '^\.(jpe?g|png|bmp)$' }
$n = 0
foreach ($f in $files) {
    $slug = ConvertTo-KiritoSlug $f.BaseName
    if ($slug.Length -lt 2) { Write-Warning "Nome non valido, salto: $($f.Name)"; continue }
    $src = [System.Drawing.Image]::FromFile($f.FullName)
    try {
        # ritaglio centrale a 16:9 (riempie tutta l'anteprima senza bande)
        $sw = $src.Width; $sh = $src.Height
        if ($sw / $sh -gt $W / $H) { $cw = [int]($sh * $W / $H); $ch = $sh } else { $cw = $sw; $ch = [int]($sw * $H / $W) }
        $cx = [int](($sw - $cw) / 2); $cy = [int](($sh - $ch) / 2)
        $bmp = New-Object System.Drawing.Bitmap $W, $H, ([System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
        $g = [System.Drawing.Graphics]::FromImage($bmp)
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
        $attr = New-Object System.Drawing.Imaging.ImageAttributes
        $attr.SetWrapMode([System.Drawing.Drawing2D.WrapMode]::TileFlipXY)
        $g.DrawImage($src, (New-Object System.Drawing.Rectangle 0, 0, $W, $H), $cx, $cy, $cw, $ch, [System.Drawing.GraphicsUnit]::Pixel, $attr)
        $g.Dispose()
        $bmp.Save((Join-Path $out "$slug.png"), [System.Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
        $n++
    } finally {
        $src.Dispose()
    }
}
Write-Host "Fatto: $n anteprime in $out" -ForegroundColor Green
