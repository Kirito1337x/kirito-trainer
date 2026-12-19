# Install Guide

## 1. Quick Install (Recommended)

1. Download **`KIRITO-TRAINER-v1.0.0.zip`** from [Releases](https://github.com/Kirito1337x/kirito-trainer/releases/latest) (NOT GitHub's "Code -> Download ZIP" — no Rust or `Cargo.toml` needed) and extract it.
2. Double-click **`Install-Kirito.cmd`** and pick your install mode:
   - **`[1]` Kirito Trainer** — Clean solo mod menu (zero Co-Op UI or networking).
   - **`[2]` Kirito Online Co-Op** — Pure 1:1 Shared World Co-Op (zero trainer cheats).
   - **`[3]` Both** — Full Kirito Trainer + Kirito Online Co-Op together.
   - *(Optional, OFF by default)* During `[1]` or `[3]` install, you can opt into the MIT **Chaos & Fun Pack** addon (`addons\kirito_chaos_pack.dll` -> `kiritoStuff\plugins\`) for novelty superpowers, chaos guns, car fly, and Rainbomizer, or skip it to keep the Core Trainer 100% clean.
3. Pick your launcher / runner folder containing your Windows DirectX 12 `.exe` — **NOT** your raw game files folder (`MicrosoftGame.Config` / `*.rpf`) and **NOT** a Cargo source build output (`sources\*\target\release\`). If you select a desktop GUI launcher root (e.g. a PyInstaller / WebView2 / Electron front-end with `engines\` or `mods\`), the installer warns you and installs safely into `mods\KiritoMenu.dll` + `mods\kiritoStuff\` or redirects to the actual `engines\*\bin\` engine folder instead of placing `dxgi.dll` beside the launcher. If your runner keeps its `.exe` inside `\bin\` or `\bins\`, the installer redirects there automatically.
4. Launch normally and press **`F7`** (or **`RB + D-Pad Down`** / **`R1 + D-Pad Down`** on controller).

If you prefer manual drag-and-drop extraction over an existing install, Release ZIPs intentionally bundle `kiritoStuff\kiritoConfig.example.ini` instead of `kiritoConfig.ini` so your custom keybinds and settings are never overwritten. On a fresh install, `Install-Kirito.cmd` seeds `kiritoConfig.ini` from `kiritoConfig.example.ini` (or Kirito creates `kiritoConfig.ini` automatically on first launch).

To update to a newer release anytime, double-click **`Update-Kirito.cmd`** (in either the extracted Release folder or directly inside your DirectX 12 runner folder beside `Uninstall-Kirito.cmd`) or choose **`[U] Check & Update`** inside `Install-Kirito.cmd`. It fetches the official GitHub Release over TLS 1.2, verifies `dxgi.dll` and `kiritoStuff\languages\en-US.json`, replaces locked/in-use `dxgi.dll` files cleanly via automatic NTFS hot-swap (even if a GUI launcher is still open — just restart your launcher/game afterward), preserves your selected install mode (`kiritoStuff\install_mode.txt`), and updates in place while preserving 100% of your `kiritoConfig.ini`, saved vehicles, outfits, weapon loadouts, spooner maps, plugins, scripts, custom language edits, and chained DLLs. You can switch modes anytime by re-running `Install-Kirito.cmd` and picking `[1]`, `[2]`, or `[3]`.

To uninstall, run **`Uninstall-Kirito.cmd`** (or `scripts\install.ps1 -Uninstall`). Before removing `kiritoStuff\`, it automatically backs up any user data (`Vehicles\`, `Outfits\`, `Loadouts\`, `Spooner\`, `Maps\`, custom `.ms` scripts, custom `Headers\` banners, `kiritoConfig.ini`, `Favourites.ini`, `teleports.json`, `saved_outfits.json`, `keybinds.ini`, `startup_preset.ini`) to a timestamped **`Kirito-Backup-YYYYMMDD-HHMMSS\`** folder beside your runner (skipping backup if no user data exists, and keeping `kiritoStuff\` intact if backup fails). It removes any marker-verified Kirito DLL copy (`dxgi.dll`, `version.dll`, `dxgi_chain.dll`, `dinput8.dll`, `winmm.dll`, `mods\*.dll`, `mods\*.asi`, `plugins\dxgi.dll` — leaving third-party mods untouched), scans parent/sibling runner folders for any other surviving Kirito DLL copies so nothing is left behind to recreate `kiritoStuff\`, removes `Update-Kirito.cmd`, `kiritoStuff\`, and the optional **`Kirito Trainer Co-Op UDP`** Windows Defender Firewall rule (when elevated), and restores any chained DLLs or launcher backups without touching game files or saves.

## 2. Multi-Launcher Compatibility

Kirito Trainer supports three install methods from the same universal binary so it works cleanly across any DirectX 12 game or third-party launcher:

- **`version.dll` Coexistence Mode (Recommended Alongside OptiScaler + Streamline FG / ReShade / DLSS 5):**
  - The same compiled Kirito binary exports all 17 Windows `System32\version.dll` APIs and automatically activates `mode=version-proxy` when installed as **`version.dll`** — leaving OptiScaler, Streamline Frame Generation, ReShade, or DLSS 5 completely untouched as **`dxgi.dll`**!
  - Whenever `Install-Kirito.cmd` detects an existing third-party `dxgi.dll`, it recommends installing Kirito as **`version.dll`** (or pass `-ProxyName version` on the CLI). `Update-Kirito.cmd` hot-swaps `version.dll` in place, and `Uninstall-Kirito.cmd` verifies Kirito's binary marker before removal so non-Kirito `version.dll` and coexisting `dxgi.dll` files are never touched.
- **Drop-In `dxgi.dll` (via `Install-Kirito.cmd`):**
  - Checks for prebuilt `dxgi.dll` immediately before scanning folders and auto-diagnoses 3 common setup issues: running directly inside an unextracted `.zip`, antivirus / Windows Defender quarantine (with exact 3-step Restore instructions), or downloading GitHub's `Code -> Download ZIP` source archive instead of the Release ZIP.
  - Uses pure generic PE `d3d12.dll`/`dxgi.dll` import and Agility SDK `D3D12Core.dll` scanning across all DirectX 12 runners: skips GUI wrapper launchers (`*launcher.exe`, `*setup.exe`), detects `\bin\` and `\bins\` (including nested runtime version folders) automatically, warns and offers 1-click redirect if you pick a Cargo source build directory (`sources\*\target\release\`), redirects out of `D3D12\` Agility SDK subfolders up to the parent runner folder, auto-discovers DirectX 12 engine builds across `Desktop`, `Downloads`, `Documents`, `Games`, `LAUNCHERS`, `%LOCALAPPDATA%` (including `%LOCALAPPDATA%\Programs\`), `%APPDATA%`, and running DX12 processes, and blocks accidental installs into raw game-data folders (`MicrosoftGame.Config` / `*.rpf`).
  - Automatically configures the Windows Defender Firewall inbound rule **`Kirito Trainer Co-Op UDP`** (UDP `7788,27016-27020`, `Private` & `Domain` profiles) when installing **`Online Co-Op`** or **`Both`** (strictly skipped in **`Trainer`** mode; gracefully no-ops with a friendly note if non-elevated and never triggers unexpected UAC popups; cleaned up on uninstall).
  - Installs the bundled **807 real Vehicle & Weapon InfoCards** (`kiritoStuff\Cards\`) automatically alongside `dxgi.dll` (enabled by default; toggleable under **Settings -> Show Item Preview PNGs**).
  - Preserves any existing `dxgi.dll` automatically:
    - **OptiScaler:** Renamed safely to **`OptiScaler.dll`** (never `dxgi_chain.dll` or `dxgi_optiscaler.dll`, which OptiScaler refuses!) so Kirito Trainer auto-loads `OptiScaler.dll` side by side on startup — and auto-heals any legacy misnamed `dxgi_chain.dll` / `dxgi_optiscaler.dll` OptiScaler file on upgrade! `Uninstall-Kirito.cmd` restores `OptiScaler.dll` back to `dxgi.dll`.
    - **ReShade / Camera / Ultrawide / Other Mods:** Preserved as **`dxgi_chain.dll`** and chained automatically on startup, while checking your monitor aspect ratio so dormant `ultrawide\dxgi.dll` subfolders are **never** recommended for chaining on standard `16:9` displays (`#23` — avoids map misalignment).
    - **All 4 Verified OptiScaler / ReShade / DLSS Coexistence Modes:** (1) *Recommended (zero `dxgi.dll` touch — best for OptiScaler + Streamline FG):* Keep OptiScaler/ReShade/DLSS as `dxgi.dll` and install Kirito as **`version.dll`** (offered automatically by `Install-Kirito.cmd` or via `-ProxyName version`); (2) *Side-by-side `OptiScaler.dll`:* Kirito `dxgi.dll` + **`OptiScaler.dll`** (or **`OptiScaler.asi`**); (3) *Alternative system proxy:* Kirito `dxgi.dll` + OptiScaler as `d3d12.dll`, `winmm.dll`, `dbghelp.dll`, `winhttp.dll`, or `wininet.dll`; (4) *Mods folder:* Keep `dxgi.dll` untouched and place Kirito as **`mods\KiritoMenu.dll`**, **`dxgi-original.dll`**, or **`plugins\dxgi.dll`**.
  - Guards launcher `.ps1` scripts in the target and parent folders that try to delete `dxgi.dll` on boot — preserving UTF-16 BOM or writing UTF-8 with BOM for Windows PowerShell 5.1 safety, auto-healing previously patched BOM-less scripts, running mandatory post-write AST verification with automatic `.kirito.bak` rollback on error — and warns if a `.bat`/`.cmd` script deletes `dxgi.dll`.
- **`mods\` Folder Mode (No `dxgi.dll` Needed — Great for ReShade / OptiScaler / DLSS 5):**
  - Copy and rename `dxgi.dll` to **`kirito.dll`** (or **`KiritoMenu.dll`**) inside your runner's `mods\` folder.
  - Place `kiritoStuff\` either inside `mods\` or in the parent runner folder.
  - When loaded under a name other than `dxgi.dll`, Kirito hooks DXGI automatically without touching `dxgi.dll` — including late-attach fallback if injected mid-game after the swapchain already exists.

### Changing the Open Hotkey

If your launcher or another overlay already uses `F7` or `F8`, rebind it in-game under **Settings -> Open / Close Hotkey**, or edit `kiritoStuff\kiritoConfig.ini` before launching:

```ini
[settings]
open_key = F4
```

Valid names include `F4`, `F5`, `F6`, `F7`, `F8`, `F9`, `F10`, `Insert`, or Windows VK codes.

## 3. Command-Line Install (Optional)

```powershell
# Install into a game or runner folder (-Mode: trainer | online | both; optional -ProxyName: dxgi | version | mods; optional -WithChaosPack)
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -Mode both -GameDir "C:\Path\To\YourGame"

# Install as version.dll alongside OptiScaler / Streamline FG / ReShade (leaves existing dxgi.dll untouched!)
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -Mode both -ProxyName version -GameDir "C:\Path\To\YourGame"

# Install Trainer with optional Chaos & Fun Pack addon
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -Mode trainer -WithChaosPack -GameDir "C:\Path\To\YourGame"

# Check & update to the latest official GitHub release (preserves install mode & all saves)
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -Update

# Uninstall cleanly
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -Uninstall -GameDir "C:\Path\To\YourGame"

# Desktop UI preview (no game needed)
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -LaunchPreview
```

## 4. Folder Layout

```text
<game-or-runner-exe-folder>/
├── dxgi.dll               # Drop-in proxy (or mods\KiritoMenu.dll in mods-folder mode)
├── dxgi_chain.dll         # Auto-created if another dxgi.dll mod was already present
├── Update-Kirito.cmd      # 1-click in-place auto-updater (preserves all user data)
├── Uninstall-Kirito.cmd   # 1-click uninstaller (auto-backs up user data to Kirito-Backup-*)
└── kiritoStuff/           # Also found in parent folder when loaded from mods\
    ├── version.txt        # Installed release version tag (used by Update-Kirito.cmd)
    ├── install_mode.txt   # Installed mode: trainer, online, or both (preserved on update)
    ├── kiritoConfig.ini          # Your theme, HUD, audio & hotkeys (auto-created on first launch or fresh install; never overwritten)
    ├── kiritoConfig.example.ini  # Bundled default config reference (safe for manual ZIP extracts)
    ├── keybinds.example.ini # Optional macro-pad / F1-F24 custom keybinds template (rename to keybinds.ini)
    ├── names.json         # Catalog names (also embedded inside Trainer/Both dxgi.dll)
    ├── rvas.json          # Optional local override (not needed for normal play)
    ├── languages/         # 9 language packs (de-DE, en-US, es-ES, fr-FR, it-IT, pt-BR, ru-RU, tr-TR, zh-CN)
    ├── scripts/           # .ms macro scripts
    ├── plugins/           # Native 64-bit .dll plugins (optional kirito_chaos_pack.dll if opted in)
    ├── Previews/          # Optional custom preview PNGs
    ├── Headers/           # Optional custom .png/.jpg menu header banners (~420x110 / 3.8:1)
    ├── Cards/             # Bundled 807 real vehicle & weapon InfoCards (enabled by default)
    ├── Fonts/             # Optional .ttf/.otf fonts
    ├── Sounds/            # Optional .wav overrides
    └── Captures/ Outfits/ Vehicles/ Loadouts/ Spooner/ Maps/
```

## 5. Rust Host Embedding (Advanced)

```toml
[dependencies]
kirito-menu = { git = "https://github.com/Kirito1337x/kirito-trainer.git" }
```

```rust
kirito_menu::note_present_frame();
kirito_menu::record_present_postfx(&device, &cmd_list, &backbuffer, format);
if kirito_menu::has_overlay_to_draw() {
    kirito_menu::record_present_overlay(&device, &cmd_list, &backbuffer, format, (w, h));
}
```

Set `KIRITO_MENU=1` (and `KIRITO_MENU_LIVE_HOOKS=1` for hooks). Both are enabled automatically in proxy, `version.dll`, and `mods\` modes; set `KIRITO_MENU=0` to disable temporarily, or `KIRITO_MENU_DISABLE_LATE_ATTACH=1` to bypass background late-attach probing on unusual setups.

After updating your DirectX 12 runner, re-run **`Install-Kirito.cmd`** (runner auto-updaters often replace or clear `dxgi.dll`), and verify third-party mods are enabled in your runner's settings if loading from a `mods\` folder. Want to browse or host persistent dedicated multiplayer servers with SQLite + Lua 5.4 scripting? See [Dedicated Servers Guide](DEDICATED_SERVERS.md) and [Lua Scripting Guide](LUA_SCRIPTING.md). Having trouble? Check **Session & Game Info -> Trainer Attach / RVA Trainer Map** in-game, inspect `kiritoStuff\kirito_proxy.log`, and see [Troubleshooting Guide](TROUBLESHOOTING.md) and [Known Issues](KNOWN_ISSUES.md).
