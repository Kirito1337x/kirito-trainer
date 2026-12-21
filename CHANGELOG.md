# Changelog

Every change to KIRITO TRAINER, newest first.

Versions 1.0.1 to 1.0.7 were development steps and were never released on their own. **1.0.8 is the first download after 1.0.0 and contains all of them.**

## 1.0.8 (21 December 2026)

One simple package, no launcher.

### Added
- Pictures for 11 more vehicles in the spawner: AmLoco AML C2, DZY 80, DZY 200, Inflatable Flamingo, Inflatable Tow Ring, Jack Sheepe Mucker, Jack Sheepe Sprayer, Obey Wheelchair, Voyager, Western Pulsebike and XTRX TR5000.
- Pictures for 19 trailers: Air Cargo ULD #1 and #2, Bale, BBQ Smoker, Boat #3, #4 and #5, Box Cargo, Car Hauler, Dump Tipper, Food, Fuel Tanker, Generator, Gooseneck Flatbed, Jet Fuel Tanker, Livestock, Motorcycle, Quad and Small Utility.
- A new picture for the Vigero ZX Convertible.
- Pictures for clothes in the wardrobe: 2,760 items (T-shirts, shirts, jackets, pants, shoes, hats, glasses and more) now show the piece worn by Jason or Lucia. Colors of the same piece share one picture.
- Pictures for 1,455 characters and animals (story characters, police, workers, passers-by, dogs, birds, fish, alligators and more), in the ped spawner, "Become" pages, playable animals and the spooner. Most people are shown without hair, main story characters with real in-game shots. Pictures are now bigger and sharper, and take much less space.

### Changed
- **The trainer now loads as `version.dll`** instead of `dxgi.dll`. The menu, the options and the settings are the same. Mods such as ReShade, OptiScaler and DLSS tools normally use `dxgi.dll`, so that file name is now left free for them.
- **There is one download with one folder to copy:** `COPY INSIDE PORT FOLDER`. No choices to make and no second folder for "other mods".
- All licence texts are now in a single `LICENSES` folder.

### Removed
- **The graphical launcher (`KIRITO Installer.exe`)**, for these reasons:
  - Microsoft Defender flagged it as `Trojan:Win32/Wacatac.C!ml` and deleted it right after the download. We believe it is a false positive, but we cannot ask people to trust an `.exe` that their antivirus blocks.
  - It ran a PowerShell script in the background to copy the files. That is the kind of behaviour antivirus programs look for, and you could not see what it was doing.
  - All it had to do was copy one `.dll` and one folder. Copying them yourself takes a few seconds, and you see exactly what goes into your game.
  - Theme, font and keys, which the launcher could also set, can be changed in the menu settings.
- The launcher's update check. Nothing in KIRITO connects to the internet any more: new versions are listed on GitHub.
- The old install scripts, and leftover online-server documentation and examples.

### Fixed
- **Vehicle pictures missing when the game is not in English.** The menu looked for the picture using the translated name, so for example the Vigero ZX Convertible showed an empty box in Italian. It now uses the English name as well. This fixes it in every language.
- Vehicles that have no picture yet now say so instead of showing an empty box.
- **Wrong controller buttons in the instructions and pictures.** They showed `LB + B`. The buttons that open the menu are **`RB + D-Pad Down`** (`R1 + D-Pad Down` on PlayStation).
- The install, troubleshooting and known-issues guides described files and online features that do not exist. They have been rewritten.

### Upgrading from 1.0.0
Remove the old KIRITO `dxgi.dll` before copying the new files, otherwise the old version may load instead of the new one. The steps are in the [install guide](docs/INSTALL.md#coming-from-v100).

## 1.0.7 (21 December 2026)

### Fixed
- **A deleted vehicle could leave its icon on the map and in the world.** The game remembers the last vehicle you drove, and it kept showing that icon after the vehicle was gone. Deleting a vehicle now clears that memory as well.
- The leftover icon is now also recognised by where the vehicle was, not only by its ID.
- The menu keeps checking the spot for about 2 minutes, because the icon can appear late.
- The clean-up also covers vehicles taken from the street. Cars you own in the story keep their icon.

### Added
- `kiritoStuff\kirito_proxy.log` now records each deletion and the icons left near it, to make problem reports useful.

## 1.0.6 (21 December 2026)

### Added
- **Delete Vehicle is now a page of its own**, with:
  - **Delete Current Vehicle:** the one you are driving, or the last one you spawned.
  - **Delete All Spawned Vehicles:** removes all of them at once.
  - **A numbered list of spawned vehicles**, newest first. Select one to delete it. The list updates by itself.
- The new page is translated into all 9 menu languages.

### Fixed
- **A deleted vehicle could come back after a few seconds.** The menu registers a spawned vehicle as yours, and that registration stayed after deletion, so the game brought it back. It is now removed first.
- If the game still recreates the vehicle in the first 30 seconds, the copy is deleted too.
- The same clean-up runs when a new spawn replaces the previous vehicle.
- Cars you own in the story stay registered as yours.

## 1.0.5 (21 December 2026)

### Changed
- **Spawn Inside Vehicle is easier to find.** It was at the bottom of the spawner. It is now at the top, inside every vehicle class and in the search results.
- The setting is saved and stays on after a restart.

### Fixed
- Your character could be left outside when the seats were not ready the moment the vehicle appeared. The menu now keeps trying for about a second.
- Spawning inside a new vehicle while already sitting in another one is handled.

## 1.0.4 (21 December 2026)

### Changed
- **Player > Play as Animal:** the options to go back to your character are now called **Restore Jason** and **Restore Lucia** instead of "M" and "F", in all 9 languages.
- Favourites saved with the old names keep working.

## 1.0.3 (21 December 2026)

### Changed
- **Block ALL Game Input is now off by default.** With it on, opening the menu blocked all game controls. You can still turn it on in the controller settings.
- If you already have a settings file, your saved choice is kept.

## 1.0.2 (21 December 2026)

### Fixed
- **KIRITO next to another mod.** 1.0.0 did not include a real `version.dll`, and a renamed `dxgi.dll` does not work in its place. There is now a proper `version.dll` build.

## 1.0.1 (21 December 2026)

### Added
- A package to install by copying files, with no `.exe`.

### Changed
- The `.dll` files no longer contain folder names from the computer they were built on.

### Fixed
- The antivirus note was wrong: it said the big antivirus engines reported the files as clean, while Microsoft Defender flagged the launcher.

## 1.0.0 (19 December 2026)

First public release.

### Menu
- Animated KIRITO header, with a samurai banner and logo.
- 11 animated themes. KIRITO Violet is the default.
- 5 fonts to choose from.
- Smooth 60 fps menu, with opening and start-up animations.
- Descriptions inside the panel, and keyboard and controller hints at the bottom.
- KIRITO sound set.
- Settings can be saved and fully reset from the menu.
- 9 languages.

### Trainer
- Player, vehicle, weapon, teleport, world and camera options.
- Vehicle spawner with 590 preview pictures.
- `F8` opens the Spooner camera and `F9` opens the Free Cam.
- Offline only: no co-op, no servers.

### Launcher
- Graphical installer with Install, Theme, Controls and News tabs. Removed in 1.0.8.
