<p align="center">
  <img src="screenshots/trainer-main.png" width="380" alt="KIRITO TRAINER main menu">
</p>

<h1 align="center">KIRITO TRAINER</h1>

<p align="center">
  An offline story-mode trainer. Copy two items into your game folder and play.<br>
  <a href="../../releases/latest">Download the latest version</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://discord.gg/4sgq9Y5BuY">Discord</a> ·
  <a href="https://kirito1337.org">Website</a>
</p>

---

## Install

1. Download `KIRITO-TRAINER-v*.zip` from **[Releases](../../releases/latest)**.
2. Close the game and extract the whole ZIP.
3. Open **COPY INSIDE PORT FOLDER**.
4. Copy `version.dll` and the `kiritoStuff` folder next to the game `.exe`, for example inside your VODKA or LarpCity folder.
5. Start the game and press **F7**, or <img src="icons/rb.svg" height="20" align="top" alt="RB"> + <img src="icons/dpad-down.svg" height="20" align="top" alt="D-Pad Down"> (**RB + D-Pad Down**) on a controller. On PlayStation it is **R1 + D-Pad Down**.

**Do you have v1.0.0?** It used `dxgi.dll`. Remove that KIRITO file first, or the old version may load instead: [how to do it](docs/INSTALL.md#coming-from-v100).

**Update:** copy the new files over the old ones. Your settings are kept.
**Uninstall:** delete `version.dll` and the `kiritoStuff` folder.

If something does not work, see [Troubleshooting](docs/TROUBLESHOOTING.md) or ask on [Discord](https://discord.gg/4sgq9Y5BuY).

## The trainer

| Main menu | Vehicle spawner |
| --- | --- |
| ![Main menu](screenshots/trainer-main.png) | ![Vehicle spawner](screenshots/trainer-vehicles.png) |

| Characters | Story characters | Clothes |
| --- | --- | --- |
| ![Characters](screenshots/trainer-characters.png) | ![Story characters](screenshots/trainer-story.png) | ![Clothes](screenshots/trainer-clothes.png) |

- Player, vehicle, weapon, teleport, world and camera options.
- Pictures in the menu for about 620 vehicles, 1,455 characters and animals and 2,760 clothing items.
- Vehicle spawner with an option to spawn already inside the vehicle.
- A list of the vehicles you spawned, to delete one or all of them.
- 11 animated themes, 5 fonts and 9 languages.
- Smooth 60 fps menu, for keyboard and controller.
- Fully offline: it never connects to the internet.

### Themes

11 animated themes, each with its own colours and effects. Pick one in **Settings > Themes**.

![All themes](screenshots/themes.png)

### Keys

| Action | Keyboard | Controller |
| --- | --- | --- |
| Open / close the menu | F7 | <img src="icons/rb.svg" height="20" align="top" alt="RB"> + <img src="icons/dpad-down.svg" height="20" align="top" alt="D-Pad Down"> |
| Spooner camera | F8 | |
| Free Cam | F9 | |

You can change the menu key and the controller buttons in the menu settings.

## Why there is no launcher any more

v1.0.0 came with a graphical launcher, `KIRITO Installer.exe`. We removed it in v1.0.8:

- **Antivirus programs blocked it.** Microsoft Defender flagged it as `Trojan:Win32/Wacatac.C!ml` and deleted it right after the download. We believe this is a false positive, but we do not want to ask you to trust an `.exe` that your antivirus blocks.
- **You could not see what it did.** It ran a PowerShell script in the background to copy the files, which is also the kind of behaviour antivirus programs look for.
- **It was not needed.** It only had to copy one `.dll` and one folder. Doing it yourself takes a few seconds, and you see exactly what goes into your game.

You do not lose any trainer option. Theme, font and keys are in the menu settings, and new versions are listed under [Releases](../../releases).

## Other mods

KIRITO loads as `version.dll`, so mods that use `dxgi.dll`, such as ReShade, OptiScaler and DLSS tools, can stay where they are.
If another mod already uses `version.dll`, do not replace it: ask us on Discord.

## Antivirus

There is no `.exe` in the download, but an antivirus may still flag `version.dll`. It is new, it is not digitally signed, and it hooks into the game like every mod loader.
Do not take our word for it: read the source and scan the files yourself before using them.

## Building from source

The game address table (`data/game/rvas.json`) is **not** included on purpose. See `config/rvas.example.json` for its format. Without it you can read and study the code, but it will not build a working `version.dll`.

## Rules

- Story mode only. No anti-cheat bypass and no online features.
- Made for one game version (Xbox 1.0.2.1).

## License

Open source under the [MIT License](LICENSE): free to use, study, modify and share. The bundled fonts are under the SIL Open Font License.
