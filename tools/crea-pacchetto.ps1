<#
  KIRITO TRAINER: compila tutto e crea la cartella d'installazione pulita (piu' lo ZIP).

  Uso:
    .\tools\crea-pacchetto.ps1                          # crea out\Installazione e out\KIRITO-TRAINER-v<versione>.zip
    .\tools\crea-pacchetto.ps1 -Dest "D:\KIRITO\Installazione"   # cartella d'installazione altrove
    .\tools\crea-pacchetto.ps1 -Bump -Dest "E:\KIRITO TRAINER\Installazione" -NoZip   # nuova versione: l'installer offre AGGIORNA

  Contenuto della cartella:
    KIRITO Installer.exe   installer grafico a tema (Sfoglia -> Installa / Disinstalla)
    README.txt             istruzioni in inglese (con kirito1337.org)
    dati\                  dxgi.dll, script d'installazione, configurazione, lingue, anteprime veicoli, licenze

  Chi la riceve fa doppio clic su "KIRITO Installer.exe". Non serve Rust e non serve internet.
  Le anteprime dei veicoli (cartella anteprime\ del sorgente, git-ignorata) entrano in dati\anteprime
  e install.ps1 le copia in kiritoStuff\Previews durante l'installazione.
#>
param(
    [string]$Dest = "",
    [switch]$NoZip,
    # Alza la versione (1.0.0 -> 1.0.1) prima di compilare: l'installer mostrera' AGGIORNA a chi ha la vecchia.
    [switch]$Bump
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if ($Bump) {
    $toml = Join-Path $root 'Cargo.toml'
    $txt = [IO.File]::ReadAllText($toml)
    $m = [regex]::Match($txt, '(?m)^version = "(\d+)\.(\d+)\.(\d+)"')
    $new = "$($m.Groups[1].Value).$($m.Groups[2].Value).$([int]$m.Groups[3].Value + 1)"
    $txt = $txt.Remove($m.Index, $m.Length).Insert($m.Index, "version = `"$new`"")
    [IO.File]::WriteAllText($toml, $txt)
    $ps = Join-Path $root 'scripts\install.ps1'
    $pt = [IO.File]::ReadAllText($ps)
    $pt = [regex]::Replace($pt, '\$SCRIPT_VERSION = "v[^"]*"', "`$SCRIPT_VERSION = `"v$new`"")
    [IO.File]::WriteAllText($ps, $pt)
    Write-Host "Versione alzata a v$new" -ForegroundColor Cyan
}
$ver = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
if (-not $Dest) { $Dest = Join-Path $root 'out\Installazione' }
$zip = Join-Path (Split-Path -Parent $Dest) "KIRITO-TRAINER-v$ver.zip"

Write-Host "== Compilo (release: dxgi.dll e installer, qualche minuto)" -ForegroundColor Magenta
Push-Location $root
try {
    # cargo scrive i progressi su stderr: non e' un errore.
    $ErrorActionPreference = 'Continue'
    cargo build --release
    if ($LASTEXITCODE -eq 0) { cargo build --release --bin kirito-installer }
    $ErrorActionPreference = 'Stop'
    if ($LASTEXITCODE -ne 0) { throw "Compilazione fallita: guarda gli errori sopra." }
} finally {
    Pop-Location
}

Write-Host "== Preparo $Dest" -ForegroundColor Magenta
if (Test-Path -LiteralPath $Dest) {
    # svuota solo una cartella d'installazione creata da questo script
    if (-not (Test-Path -LiteralPath (Join-Path $Dest 'dati\scripts\install.ps1'))) {
        $left = @(Get-ChildItem -LiteralPath $Dest -Force)
        if ($left.Count -gt 0) { throw "$Dest esiste e non e' una cartella d'installazione KIRITO: scegline un'altra con -Dest." }
    }
    Remove-Item -LiteralPath $Dest -Recurse -Force
}
$dati = Join-Path $Dest 'dati'
New-Item -ItemType Directory -Path "$dati\scripts", "$dati\config" -Force | Out-Null

Copy-Item (Join-Path $root 'target\release\kirito-installer.exe') (Join-Path $Dest 'KIRITO Installer.exe')
Copy-Item (Join-Path $root 'target\release\dxgi.dll') $dati
Copy-Item (Join-Path $root 'scripts\install.ps1') "$dati\scripts"
$prev = Join-Path $root 'anteprime'
if (Test-Path -LiteralPath $prev) {
    Copy-Item $prev "$dati" -Recurse
    $n = (Get-ChildItem $prev -Recurse -Filter *.png).Count
    Write-Host "Anteprime incluse: $n" -ForegroundColor Cyan
} else {
    Write-Warning "Cartella anteprime\ assente: il pacchetto non avra' le anteprime dei veicoli."
}
foreach ($f in 'kiritoConfig.example.ini', 'keybinds.example.ini', 'names.example.json') {
    Copy-Item (Join-Path $root "config\$f") "$dati\config"
}
Copy-Item (Join-Path $root 'config\languages') "$dati\config" -Recurse
Copy-Item (Join-Path $root 'config\scripts') "$dati\config" -Recurse
foreach ($d in 'kiritoStuff\plugins', 'kiritoStuff\Headers') {
    $src = Join-Path $root "$d\README.txt"
    if (Test-Path -LiteralPath $src) {
        New-Item -ItemType Directory -Path "$dati\$d" -Force | Out-Null
        Copy-Item $src "$dati\$d"
    }
}
Copy-Item (Join-Path $root 'LICENSE') $dati
foreach ($f in Get-ChildItem (Join-Path $root 'assets\fonts') -Filter 'OFL-*.txt') {
    Copy-Item $f.FullName (Join-Path $dati ($f.Name -replace '^OFL-', 'LICENSE-FONT-'))
}
@"
KIRITO TRAINER v$ver - offline story-mode trainer
Website: https://kirito1337.org
Discord: https://discord.gg/4sgq9Y5BuY
GitHub:  https://github.com/Kirito1337x/kirito-trainer

INSTALL
  1. Double-click "KIRITO Installer.exe".
  2. BROWSE: choose your port folder, the one with the game .exe
     (for example VODKA or LarpCity).
  3. Press INSTALL. Start the game and press F7 (or LB + B on a controller)
     to open the menu. Vehicle previews are installed automatically.

UPDATE (OPTIONAL)
  When a new version is out, the launcher shows it with an UPDATE button.
  Updating is your choice: INSTALL always installs the version inside this
  launcher, so you can stay on the version you like.
  To update: press UPDATE, download the new ZIP, open the new launcher and
  press INSTALL. Your settings are kept.

THE LAUNCHER
  INSTALL   choose the port folder, install, update or uninstall.
  THEME     pick one of the 11 menu themes.
  CONTROLS  menu key, Free Cam key, menu font, animations on/off.
  NEWS      what changed in each version.
  Press SAVE SETTINGS to send THEME and CONTROLS to the menu in game.
  Discord, website and GitHub buttons are at the top right.

KEYS IN GAME
  F7 (or LB + B on a controller)  open / close the menu
  F8                              Spooner camera
  F9                              Free Cam

OTHER MODS THAT USE dxgi.dll (DLSS, OptiScaler, ReShade, shaders)
  They keep working. If another mod already owns dxgi.dll, KIRITO installs
  as version.dll, or chain-loads the other mod, so both stay active.

UNINSTALL
  Open "KIRITO Installer.exe", choose the same folder and press UNINSTALL
  (twice, to confirm). Your original files are restored.

ANTIVIRUS / VIRUSTOTAL WARNINGS
  One or two antivirus engines on VirusTotal may flag the installer or
  dxgi.dll. This is a false positive. The large engines (Microsoft Defender,
  BitDefender, Kaspersky, Avast, CrowdStrike and others) report it clean.
  Why it happens:
  - The installer runs a PowerShell script in the background to copy the
    files. Some malware does this too, so automatic checks get suspicious.
  - The files are new and not digitally signed (signing costs money),
    so antivirus programs have never seen them before.
  - Like every game mod loader, KIRITO puts dxgi.dll or version.dll in the
    game folder and hooks into the game. Antivirus programs can mistake this
    for "DLL hijacking", even though it only runs the menu.
  The menu never connects to the internet. The installer only reads the
  latest version number from kirito1337.org. Nothing collects data, and
  nothing is changed outside the port folder. The source code is open,
  so anyone can check it.

NOTES
  - The menu works offline only: no co-op, no servers. Story mode only.
  - The installer checks kirito1337.org for a newer version when it opens
    (it only reads the version number). If there is one, press DOWNLOAD,
    then run the new installer and press UPDATE.
  - Keep the "dati" folder next to the installer.
  - Settings: kiritoStuff\kiritoConfig.ini inside the port folder.
  - The installer follows your Windows language (EN, IT, ES, FR, DE, PT).

License: MIT open source (see dati\LICENSE). Free to use, study, modify and share.
Fonts: SIL OFL (dati\LICENSE-FONT-*).
https://kirito1337.org
"@ | Set-Content -LiteralPath "$Dest\README.txt" -Encoding UTF8

if (-not $NoZip) {
    if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
    Compress-Archive -Path "$Dest\*" -DestinationPath $zip
    $mb = [math]::Round((Get-Item $zip).Length / 1MB, 1)
    Write-Host "ZIP: $zip ($mb MB)" -ForegroundColor Green
}
Write-Host "Fatto: $Dest" -ForegroundColor Green
