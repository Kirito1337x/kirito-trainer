<#
  KIRITO TRAINER: compila e aggiorna il menu nel gioco in un colpo solo.

  Uso:
    .\tools\aggiorna.ps1                  # compila (release) e copia version.dll + lingue nella cartella del gioco
    .\tools\aggiorna.ps1 -Asset           # prima rigenera banner/logo animati dalle GIF in E:\logo
    .\tools\aggiorna.ps1 -Anteprima       # compila e apre l'anteprima su desktop (niente gioco)
    .\tools\aggiorna.ps1                  # copia anche le anteprime veicoli di out\anteprime (vedi importa-anteprime.ps1)
  .\tools\aggiorna.ps1 -GameDir "D:\Games\VODKA"   # cambia cartella del gioco (viene ricordata)

  La cartella del gioco scelta viene salvata in tools\cartella-gioco.txt (non finisce su git).
  Chiudi il gioco prima di aggiornare: Windows blocca version.dll mentre e' in uso.
#>
param(
    [string]$GameDir = "",
    [switch]$Asset,
    [switch]$Anteprima
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$memo = Join-Path $PSScriptRoot 'cartella-gioco.txt'

if ($Asset) {
    Write-Host "== Rigenero gli asset animati" -ForegroundColor Magenta
    & (Join-Path $PSScriptRoot 'make-kirito-assets.ps1')
}

Write-Host "== Compilo (release, ~3 minuti)" -ForegroundColor Magenta
Push-Location $root
try {
    # cargo scrive i progressi su stderr: non e' un errore.
    $ErrorActionPreference = 'Continue'
    if ($Anteprima) { cargo build --release --bin kirito-preview }
    else { cargo build --release -p kirito-menu-proxy --no-default-features --features proxy-version --target-dir target\version }
    $ErrorActionPreference = 'Stop'
    if ($LASTEXITCODE -ne 0) { throw "Compilazione fallita: guarda gli errori sopra." }
} finally {
    Pop-Location
}

if ($Anteprima) {
    Write-Host "== Apro l'anteprima (F7 apre/chiude il menu)" -ForegroundColor Magenta
    Start-Process (Join-Path $root 'target\release\kirito-preview.exe')
    return
}

if (-not $GameDir -and (Test-Path $memo)) { $GameDir = (Get-Content $memo -Raw).Trim() }
if (-not $GameDir -or -not (Test-Path -LiteralPath $GameDir -PathType Container)) {
    Add-Type -AssemblyName System.Windows.Forms
    $dlg = New-Object System.Windows.Forms.FolderBrowserDialog
    $dlg.Description = "Scegli la cartella del gioco (quella con l'.exe e il version.dll di KIRITO)"
    if ($dlg.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK) { throw "Nessuna cartella scelta." }
    $GameDir = $dlg.SelectedPath
}
Set-Content -LiteralPath $memo -Value $GameDir -Encoding UTF8

$dst = Join-Path $GameDir 'version.dll'
if (Test-Path -LiteralPath $dst) {
    # Mai sovrascrivere un version.dll che non e' il nostro.
    $bytes = [System.IO.File]::ReadAllBytes($dst)
    $text = [System.Text.Encoding]::ASCII.GetString($bytes)
    if ($text -notmatch 'Kirito Trainer') {
        throw "In $GameDir c'e' un version.dll che non e' di KIRITO TRAINER: non lo tocco."
    }
}

Write-Host "== Copio in $GameDir" -ForegroundColor Magenta
try {
    Copy-Item (Join-Path $root 'target\version\release\dxgi.dll') $dst -Force
} catch {
    throw "Non riesco a sostituire version.dll: chiudi il gioco, poi rilancia."
}
$lang = Join-Path $GameDir 'kiritoStuff\languages'
if (Test-Path -LiteralPath $lang) {
    Copy-Item (Join-Path $root 'config\languages\*.json') $lang -Force
}
# Anteprime dei veicoli create con tools\importa-anteprime.ps1 (restano solo su questo PC).
$anteprime = Join-Path $root 'out\anteprime'
if (Test-Path -LiteralPath $anteprime) {
    foreach ($cat in Get-ChildItem -LiteralPath $anteprime -Directory) {
        $to = Join-Path $GameDir (Join-Path 'kiritoStuff\Previews' $cat.Name)
        New-Item -ItemType Directory -Force -Path $to | Out-Null
        Copy-Item (Join-Path $cat.FullName '*.png') $to -Force
        Write-Host ("   anteprime " + $cat.Name + ": " + (Get-ChildItem $to -Filter *.png).Count)
    }
}
Write-Host "Fatto. Avvia il gioco e premi F7." -ForegroundColor Green
