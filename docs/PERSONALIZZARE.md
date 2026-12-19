# Personalizzare KIRITO TRAINER

Il ciclo è sempre lo stesso:

1. Modifichi un file (quasi sempre `src/kirito_style.rs`).
2. Chiudi il gioco.
3. Lanci `.\tools\aggiorna.ps1`: compila e copia il nuovo `dxgi.dll` nella cartella del gioco. La prima volta ti chiede la cartella, poi se la ricorda.
4. Avvii il gioco e premi F7.

Per provare il look senza aprire il gioco: `.\tools\aggiorna.ps1 -Anteprima`.

## Colori, font e testi: `src/kirito_style.rs`

Tutto il look è in questo file, con un commento in italiano su ogni valore.

| Vuoi cambiare | Costante |
| --- | --- |
| Titolo "KIRITO TRAINER" | `BRAND_TITLE` |
| Scritta piccola "KIRITO1337.ORG" | `BRAND_EYEBROW` |
| Colore della voce selezionata | `THEME_SELECTION` |
| Bordo del pannello, alone del logo, riga sotto il banner | `THEME_ACCENT` |
| Sfondo del pannello | `THEME_BG` |
| Colore del testo delle voci | `THEME_OPTION_TEXT` |
| Separatori e contatore "5 / 7" | `THEME_BREAKS`, `THEME_COUNTER` |
| Font del titolo e delle voci | `THEME_FONT_*` |
| Altezza del banner | `BANNER_HEIGHT` |
| Velocità dell'animazione | `ANIM_FRAME_MS` (40 = 25 fps) |
| Quanto è scuro il velo dietro al titolo | `VEIL_ALPHA`, `VEIL_WIDTH` |
| Alone del logo | `LOGO_GLOW_*` |
| Dimensione di titolo e scritta piccola | `TITLE_PX`, `EYEBROW_PX` |
| Riflesso che scorre sotto il banner | `SHIMMER_SPEED`, `SHIMMER_COLOR` |

I colori si scrivono `Rgba::new(rosso, verde, blu, opacità)`, con valori da 0 a 255. Per esempio un viola è `Rgba::new(139, 92, 246, 240)`.

Se nel gioco avevi scelto un altro tema, dopo l'aggiornamento riselezionalo da **Settings → Themes → KIRITO Violet**.

## Banner e logo animati

Le animazioni nascono dalle GIF (cartella scelta con `-LogoDir`):

- `kirito1337-discord-samurai.gif` → banner
- `kirito1337-discord-animated logo.gif` → logo

Per cambiarle, sostituisci le GIF tenendo lo stesso nome e lancia `.\tools\aggiorna.ps1 -Asset`.

Il ritaglio del banner si regola in `tools\make-kirito-assets.ps1`, alla riga `Rectangle]::new(0, 150, 960, 280)`. Il secondo numero è da dove parte il ritaglio dall'alto: alzalo per mostrare più in basso, abbassalo per mostrare più cielo.

Per spegnere l'animazione nel gioco: `animated_banner = false` in `kiritoStuff\kiritoConfig.ini`.

Per usare un'immagine fissa al posto del banner animato: mettila in `kiritoStuff\Headers\` e sceglila dal menu Settings. Un banner personalizzato ha sempre la precedenza su quello animato.

## Suoni

**Senza compilare:** metti dei file `.wav` in `kiritoStuff\Sounds\` con questi nomi. Sostituiscono il suono corrispondente.

| File | Quando suona |
| --- | --- |
| `focus_in.wav` | apertura del menu |
| `nav_up_down.wav` | scorrimento su/giù |
| `nav_left_right.wav` | slider sinistra/destra |
| `select.wav` | conferma |
| `back.wav` | indietro/chiusura |
| `text_arrive.wav` | notifica |
| `error.wav` | errore |

**Suoni sintetizzati:** sono le funzioni `synth_*` in `src/sound.rs`. Ogni funzione ha un commento che spiega il suono. I numeri come `659.25` sono note in Hz, mentre `mix_into(..., gain, pan)` regola volume e posizione destra/sinistra. Per ascoltarli senza gioco:

```powershell
$env:KIRITO_SOUND_DIR = "target\kirito-sounds"; cargo test --lib kirito_soundset_export -- --ignored --nocapture
```

## Voci dei menu

Le voci sono in `src/menu/*.rs` (`main.rs` per la pagina principale, `player.rs`, `vehicle.rs` e così via). Il testo inglese nel codice è anche la chiave delle traduzioni in `config/languages/*.json`. Se lo cambi, aggiorna la stessa chiave nei file di lingua.

## Le pagine del trainer (Player, Vehicle, Weapons...)

Usano gli indirizzi del gioco in `data\game\rvas.json` e il catalogo dei nomi in `data\game\names.json`, incorporati nel `dxgi.dll` quando compili. Valgono solo per GTA VI Xbox 1.0.2.1 (`game_scarlett_master.exe`, data PE 0x6AF783D4). Per provare un indirizzo al volo senza ricompilare: mettilo in `kiritoStuff\rvas.json` nella cartella del gioco e premi Ctrl+F7 nel gioco.

## Controllo prima di installare

```powershell
cargo test --lib                                            # i test del menu
$env:KIRITO_SNAPSHOT_DIR = "$env:TEMP"; cargo test --lib kirito_menu_snapshot -- --ignored   # PNG del menu
```
