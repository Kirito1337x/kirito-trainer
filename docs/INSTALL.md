# Install Guide

## Install

1. Download `KIRITO-TRAINER-v*.zip` from [Releases](https://github.com/Kirito1337x/kirito-trainer/releases/latest). Do not use GitHub's "Code > Download ZIP": that is the source code.
2. Close the game and extract the whole ZIP.
3. Open **COPY INSIDE PORT FOLDER**.
4. Copy `version.dll` and the `kiritoStuff` folder next to the game `.exe`, for example inside your VODKA or LarpCity folder.
5. Start the game and press **F7**, or **RB + D-Pad Down** on a controller (**R1 + D-Pad Down** on PlayStation).

```text
<folder with the game .exe>/
├── version.dll
└── kiritoStuff/
    ├── languages/     menu translations
    ├── Previews/      vehicle pictures
    ├── scripts/       example scripts
    └── kiritoConfig.ini   your settings, created by the menu
```

## Other mods

- **The other mod uses `dxgi.dll`** (ReShade, OptiScaler, DLSS tools): leave it where it is. KIRITO uses a different file.
- **The other mod already uses `version.dll`:** do not replace it. Ask us on [Discord](https://discord.gg/4sgq9Y5BuY).

## Coming from v1.0.0

v1.0.0 installed KIRITO as `dxgi.dll`. If both files are present, the old version may load instead of the new one.

1. Close the game.
2. Right-click `dxgi.dll` in the game folder, then **Properties > Details**. If it says Kirito, delete it. If it does not, it belongs to another mod: leave it.
3. Copy the new files as described above. Your settings in `kiritoStuff` are kept.

**Did you have another `dxgi.dll` mod when you used the launcher?** The launcher may have renamed it to `dxgi_chain.dll` or `OptiScaler.dll`. After deleting the KIRITO `dxgi.dll`, rename that file back to `dxgi.dll`.

## Update

Copy the new files over the old ones. Your settings are kept.

## Uninstall

Delete `version.dll` and the `kiritoStuff` folder. Your menu settings are inside `kiritoStuff`.

## Change the menu key

Change it in the menu settings, or in `kiritoStuff\kiritoConfig.ini` with the game closed:

```ini
[settings]
open_key = F10
```

`F8` and `F9` are already used by the Spooner camera and the Free Cam.
