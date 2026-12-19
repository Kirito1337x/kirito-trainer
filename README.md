<p align="center">
  <img src="screenshots/launcher-install.png" width="640" alt="KIRITO launcher">
</p>

<h1 align="center">KIRITO MENU</h1>

<p align="center">
  An offline story-mode trainer with a themed launcher.<br>
  <a href="https://kirito1337.org">Website</a> ·
  <a href="https://discord.gg/4sgq9Y5BuY">Discord</a> ·
  <a href="../../releases/latest">Download the latest release</a>
</p>

---

## Download

Go to **[Releases](../../releases/latest)** and download `KIRITO-MENU-v*.zip`.
Extract the whole ZIP, keep the `dati` folder next to the launcher, and open **KIRITO Installer.exe**.

## Install

1. Open **KIRITO Installer.exe**.
2. **BROWSE**: choose your port folder, the one with the game `.exe` (for example VODKA or LarpCity).
3. Press **INSTALL**.
4. Start the game and press **F7** (or **LB + B** on a controller) to open the menu.

Vehicle previews are installed together with the menu. No extra steps.

## The launcher

| Install | Theme |
| --- | --- |
| ![Install](screenshots/launcher-install.png) | ![Theme](screenshots/launcher-theme.png) |
| **Controls** | **News** |
| ![Controls](screenshots/launcher-controls.png) | ![News](screenshots/launcher-news.png) |

- **INSTALL**: choose the port folder, then install or uninstall.
- **THEME**: 11 animated themes.
- **CONTROLS**: menu key, Free Cam key, menu font, animations on or off.
- **NEWS**: what changed in each version.
- Press **SAVE SETTINGS** to send your theme and controls to the menu in game.
- The launcher follows your Windows language (English, Italian, Spanish, French, German, Portuguese).

## The trainer

| Main menu | Vehicle spawner |
| --- | --- |
| ![Main menu](screenshots/trainer-main.png) | ![Vehicle spawner](screenshots/trainer-vehicles.png) |

- Smooth 60 fps menu with 11 animated themes and 5 fonts.
- Player, vehicle, weapon, teleport, world and camera options.
- Vehicle spawner with a preview picture for each vehicle.
- Works with keyboard and controller.

### Keys in game

| Key | Action |
| --- | --- |
| F7 (or LB + B) | Open / close the menu |
| F8 | Spooner camera |
| F9 | Free Cam |

## Updates

When a new version is published here, the launcher shows it with an **UPDATE** button.
Updating is optional: **INSTALL** always installs the version inside your launcher, so you can stay on the version you like.

To update: press **UPDATE**, download the new ZIP, open the new launcher and press **INSTALL**. Your settings are kept.

## Other mods that use dxgi.dll

DLSS mods, OptiScaler, ReShade and other shader mods keep working.
If another mod already owns `dxgi.dll`, KIRITO installs as `version.dll`, or chain-loads the other mod, so both stay active.
Uninstalling KIRITO puts your original files back.

## Antivirus warnings

One or two antivirus engines on VirusTotal may flag the launcher or `dxgi.dll`. This is a false positive; the large engines (Microsoft Defender, BitDefender, Kaspersky, Avast, CrowdStrike and others) report it clean. It happens because:

- the launcher runs a PowerShell script in the background to copy the files;
- the files are new and not digitally signed;
- like every game mod loader, KIRITO puts `dxgi.dll` or `version.dll` in the game folder and hooks into the game.

The menu never connects to the internet. The launcher only checks this repository for a newer version.

## Building from source

The source is here to read. The game address table (`data/game/rvas.json`) is **not**
included on purpose — see `config/rvas.example.json` for its format. Without it the code
can be studied but will not build a working `dxgi.dll`.

## Rules

- Story mode only. No anti-cheat bypass, no online features.
- The menu works fully offline.

## License

All rights reserved. The source is public to read, but you may not copy, modify, redistribute or clone it (see `LICENSE`). The official build is free for personal, offline use. Fonts are under the SIL Open Font License.

<p align="center"><a href="https://kirito1337.org">kirito1337.org</a> · <a href="https://discord.gg/4sgq9Y5BuY">Discord</a></p>
