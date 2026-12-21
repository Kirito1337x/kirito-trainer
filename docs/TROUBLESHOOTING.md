# Troubleshooting

## The menu does not open

1. **Check the folder.** `version.dll` and `kiritoStuff` must be next to the game `.exe`, not in a subfolder and not next to a separate launcher.
2. **Check that the ZIP was extracted.** Files opened from inside the ZIP do not work.
3. **Check your antivirus.** If `version.dll` has disappeared, look in its protection history. See the antivirus note in the README before you decide to restore it.
4. **Try the other way to open it.** Use **RB + D-Pad Down** (**R1 + D-Pad Down**) on a controller, or `Fn + F7` on some laptops.
5. **Look for `kiritoStuff\kirito_proxy.log`.**
   - The file is not there: the game did not load `version.dll`.
   - It says `SwapChain Present active`: KIRITO is loaded, so the problem is the key. Change `open_key` in `kiritoConfig.ini`.

## An old version still opens

You probably still have the KIRITO `dxgi.dll` from v1.0.0. See [Coming from v1.0.0](INSTALL.md#coming-from-v100).

## Controller problems

- To use keyboard and mouse only, set `controller_support = false` under `[controls]` in `kiritoStuff\kiritoConfig.ini` and restart the game.
- If the menu blocks the game controls, turn off **Block ALL Game Input** in the controller settings.

## A deleted vehicle or its icon comes back

Wait at least one minute near the spot, then send us `kiritoStuff\kirito_proxy.log` on [Discord](https://discord.gg/4sgq9Y5BuY). It records what was left there.

## Wine and Proton

Tell Wine to load the `version.dll` from the game folder first:

```bash
WINEDLLOVERRIDES="version=n,b" %command%
```

We have not tested this setup.
