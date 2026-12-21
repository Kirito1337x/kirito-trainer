<#
  KIRITO TRAINER: crea il pacchetto da pubblicare (si copiano i file a mano, nessun exe).

  Uso:
    .\tools\crea-pacchetto.ps1 -Dest "E:\KIRITO MENU"            # compila e crea cartella + ZIP
    .\tools\crea-pacchetto.ps1 -Dest "E:\KIRITO MENU" -NoBuild   # usa la dll gia' compilata

  In -Dest crea:
    Installazione manuale\
      COPY INSIDE PORT FOLDER\   version.dll + kiritoStuff\ : il contenuto va accanto all'exe del gioco
      LICENSES\              licenza del progetto e dei font
      README.txt
    KIRITO-TRAINER-v<versione>.zip   la stessa cartella, compressa
#>
param(
    [string]$Dest = "",
    [switch]$NoBuild
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$ver = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
if (-not $Dest) { $Dest = Join-Path $root 'out' }
# La dll compilata si chiama comunque dxgi.dll: ha gli export di version.dll grazie a proxy-version.
$dll = Join-Path $root 'target\version\release\dxgi.dll'

if (-not $NoBuild) {
    # Il compilatore scrive nella dll i percorsi dei sorgenti: niente cartelle di questo PC.
    $flagsPrima = $env:CARGO_ENCODED_RUSTFLAGS
    $env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$env:USERPROFILE\.cargo=cargo", "--remap-path-prefix=$env:USERPROFILE\.rustup=rustup", "--remap-path-prefix=$root=kirito") -join [char]0x1f
    try {
        $p = Start-Process cargo -ArgumentList 'build --release -p kirito-menu-proxy --no-default-features --features proxy-version --target-dir target\version' -WorkingDirectory $root -NoNewWindow -PassThru
        $null = $p.Handle   # serve per leggere ExitCode
        $p.WaitForExit()
        if ($p.ExitCode -ne 0) { throw "Compilazione fallita: guarda gli errori sopra." }
    } finally { $env:CARGO_ENCODED_RUSTFLAGS = $flagsPrima }
}
if (-not (Test-Path -LiteralPath $dll)) { throw "Manca $dll : rilancia senza -NoBuild." }

$dir = Join-Path $Dest 'Installazione manuale'
$zip = Join-Path $Dest "KIRITO-TRAINER-v$ver.zip"
if (Test-Path -LiteralPath $dir) {
    # svuota solo una cartella creata da questo script
    if (-not (Test-Path -LiteralPath (Join-Path $dir 'COPY INSIDE PORT FOLDER')) -and @(Get-ChildItem -LiteralPath $dir -Force).Count -gt 0) {
        throw "$dir esiste e non e' un pacchetto KIRITO: scegli un'altra cartella con -Dest."
    }
    Remove-Item -LiteralPath $dir -Recurse -Force
}
$game = Join-Path $dir 'COPY INSIDE PORT FOLDER'
$stuff = Join-Path $game 'kiritoStuff'
$lic = Join-Path $dir 'LICENSES'
New-Item -ItemType Directory -Path "$stuff\Previews", $lic -Force | Out-Null

Copy-Item $dll (Join-Path $game 'version.dll')
Copy-Item (Join-Path $root 'config\languages') $stuff -Recurse
Copy-Item (Join-Path $root 'config\scripts') $stuff -Recurse
# Niente kiritoConfig.ini: lo crea il menu, cosi' ricopiare i file non cancella le impostazioni.
foreach ($f in 'kiritoConfig.example.ini', 'keybinds.example.ini', 'names.example.json') {
    Copy-Item (Join-Path $root "config\$f") $stuff
}
$prev = Join-Path $root 'anteprime'
if (Test-Path -LiteralPath $prev) { Copy-Item "$prev\*" "$stuff\Previews" -Recurse }
else { Write-Warning "Cartella anteprime\ assente: pacchetto senza anteprime dei veicoli." }
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $lic 'LICENSE.txt')
foreach ($f in Get-ChildItem (Join-Path $root 'assets\fonts') -Filter 'OFL-*.txt') {
    Copy-Item $f.FullName (Join-Path $lic ($f.Name -replace '^OFL-', 'FONT-'))
}

$giu = [char]0x2193   # freccia in basso, scritta cosi' perche' questo file resta ASCII
$testo = @"
KIRITO TRAINER v$ver - offline story-mode trainer
Website: https://kirito1337.org
Discord: https://discord.gg/4sgq9Y5BuY
GitHub:  https://github.com/Kirito1337x/kirito-trainer

INSTALL
  1. Close the game and extract the whole zip.
  2. Open the folder "COPY INSIDE PORT FOLDER".
  3. Copy version.dll and the kiritoStuff folder next to the game .exe
     (for example inside your VODKA or LarpCity folder).
  4. Start the game and press F7 on the keyboard,
     or RB + D-Pad Down ($giu) on the controller (R1 + D-Pad Down on PlayStation).

  If the game folder already has a version.dll from ANOTHER mod, do not
  replace it: ask us on Discord.
  Mods that use dxgi.dll (ReShade, OptiScaler, DLSS...) can stay where they are.

COMING FROM v1.0.0 (dxgi.dll)
  Remove the old KIRITO dxgi.dll before you copy the new files. To check whose
  it is: right-click dxgi.dll > Properties > Details. If it is not KIRITO's,
  leave it there.

UPDATE
  Copy the new files over the old ones. Your settings are kept.

UNINSTALL
  Delete version.dll and the kiritoStuff folder
  (your menu settings are inside kiritoStuff).

KEYS IN GAME
  F7, or RB + D-Pad Down ($giu)   open / close the menu
  F8                          Spooner camera
  F9                          Free Cam
  Keys, controller buttons, theme and font can be changed in the menu settings.

ANTIVIRUS
  This package has no .exe. version.dll is not digitally signed and hooks into
  the game like every mod loader, so an antivirus may still flag it.
  Do not take our word for it: the source is on GitHub, and you can scan the
  files before using them.

Offline, story mode only.
License: MIT. Fonts: SIL OFL. Full texts in the LICENSES folder.
"@
[IO.File]::WriteAllText((Join-Path $dir 'README.txt'), ($testo -replace "`r?`n", "`r`n"), (New-Object Text.UTF8Encoding $true))

if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
Compress-Archive -Path "$dir\*" -DestinationPath $zip
$n = @(Get-ChildItem "$stuff\Previews" -Recurse -Include *.png, *.jpg).Count
Write-Host "$zip ($([math]::Round((Get-Item $zip).Length / 1MB, 1)) MB, $n anteprime)" -ForegroundColor Green
