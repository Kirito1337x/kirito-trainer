//! ===========================================================================
//!  KIRITO STYLE: tutte le manopole del look in un solo posto.
//! ===========================================================================
//!
//! Cambia un valore qui, poi esegui `.\tools\aggiorna.ps1` (compila e copia nel gioco).
//! Guida completa: `docs/PERSONALIZZARE.md`.
//!
//! Colori: `Rgba::new(rosso, verde, blu, opacita)`, ogni valore 0-255.
//! I temi sono in fondo al file (`THEMES`): il primo e' quello predefinito.
//! Se nel gioco hai gia' scelto un tema, riselezionalo dal menu per vedere i cambi.

use crate::config::{KiritoTheme, MenuFont, Rgba};
use crate::kirito_fx::ThemeFx;

// --- Testi del marchio -------------------------------------------------------

/// Titolo della pagina principale (usato anche nelle notifiche e nella ricerca).
pub const BRAND_TITLE: &str = "KIRITO";
pub const BRAND_TITLE_ONLINE: &str = "KIRITO";
pub const BRAND_TITLE_TRAINER: &str = "KIRITO";
/// Riga piccola in basso nel banner della pagina principale (nei sottomenu c'e' il percorso).
pub const BRAND_EYEBROW: &str = "KIRITO1337.ORG";

// --- Tema predefinito "KIRITO Violet" -----------------------------------------

/// Sfondo dell'header quando il banner non c'e' (quasi nero).
pub const THEME_TITLEBOX: Rgba = Rgba::new(11, 11, 16, 250);
/// Corpo del pannello (vetro scuro).
pub const THEME_BG: Rgba = Rgba::new(11, 9, 18, 222);
/// Testo del titolo.
pub const THEME_TITLE_TEXT: Rgba = Rgba::new(250, 247, 255, 255);
/// Testo delle voci.
pub const THEME_OPTION_TEXT: Rgba = Rgba::new(236, 232, 246, 255);
/// Testo della voce selezionata.
pub const THEME_SELECTED_TEXT: Rgba = Rgba::new(255, 255, 255, 255);
/// Separatori di sezione ("VEHICLE CLASSES").
pub const THEME_BREAKS: Rgba = Rgba::new(196, 166, 255, 240);
/// Contatore in basso ("5 / 7") e testo del footer.
pub const THEME_COUNTER: Rgba = Rgba::new(196, 166, 255, 255);
/// Pillola della voce selezionata.
pub const THEME_SELECTION: Rgba = Rgba::new(139, 92, 246, 240);
/// Colore d'accento: bordo del pannello, alone del logo, riga sotto il banner.
pub const THEME_ACCENT: Rgba = Rgba::new(167, 123, 255, 255);
/// Font: Caps (Bahnschrift), Arial (Segoe-like), Impact, Italic, Pricedown (stile GTA).
pub const THEME_FONT_TITLE: MenuFont = MenuFont::Caps;
pub const THEME_FONT_OPTIONS: MenuFont = MenuFont::Arial;
pub const THEME_FONT_SELECTION: MenuFont = MenuFont::Arial;
pub const THEME_FONT_BREAKS: MenuFont = MenuFont::Caps;

// --- Header animato -------------------------------------------------------------

/// Altezza del banner in pixel logici (1080p). Range accettato 78-146.
pub const BANNER_HEIGHT: i32 = 112;
/// Ogni quanti millisecondi avanza l'animazione (40 = 25 fps). Piu' alto = meno CPU.
pub const ANIM_FRAME_MS: u64 = 40;
/// Velo scuro sul banner per far risaltare il logo: opacita' (0-255).
pub const VEIL_ALPHA: f32 = 120.0;
pub const VEIL_COLOR: Rgba = Rgba::new(6, 4, 12, 255);
/// Sfumatura in basso che fonde il banner con la lista: opacita' massima (0-255).
pub const BOTTOM_FADE_ALPHA: f32 = 170.0;
/// Quanto il banner prende i colori del tema (0.0 = colori originali, 1.0 = tutto nel tema).
pub const BANNER_TINT: f32 = 0.82;
/// Logo animato (la K con la katana) a sinistra: margine dai bordi del banner.
pub const LOGO_MARGIN: i32 = 34;
/// Alone dietro al logo: opacita' per strato (0-255) e velocita' del "respiro".
pub const LOGO_GLOW_ALPHA: f32 = 10.0;
pub const LOGO_GLOW_PULSE: f32 = 8.0;
pub const LOGO_GLOW_SPEED: f32 = 1.9;
/// Altezza della scritta KIRITO rispetto al banner (0.0-1.0).
pub const WORDMARK_HEIGHT: f32 = 0.70;
/// Riflesso che attraversa la scritta: un passaggio ogni quanti secondi.
pub const WORDMARK_SHINE_EVERY: f32 = 3.2;
/// Riga piccola (percorso / sito) in basso nel banner.
pub const EYEBROW_PX: f32 = 10.0;
/// Quanto bianco mescolare all'accento per la riga piccola (0.0 = accento puro, 1.0 = bianco).
pub const EYEBROW_WHITE_MIX: f32 = 0.45;
/// Riga d'accento sotto il banner: opacita' e riflesso che scorre (giri al secondo).
pub const ACCENT_LINE_ALPHA: u8 = 150;
pub const SHIMMER_SPEED: f32 = 0.22;
pub const SHIMMER_COLOR: Rgba = Rgba::new(245, 238, 255, 235);

// --- Bordo animato del pannello ----------------------------------------------------

/// Bagliore attorno al pannello: spessore in pixel e opacita' massima (0-255).
pub const BORDER_GLOW_SIZE: f32 = 14.0;
pub const BORDER_GLOW_ALPHA: f32 = 70.0;
/// Velocita' della pulsazione del bagliore.
pub const BORDER_PULSE_SPEED: f32 = 1.6;
/// Scie luminose che girano attorno al bordo: quante e quanto veloci (giri al secondo).
pub const BORDER_COMETS: u32 = 2;
pub const BORDER_COMET_SPEED: f32 = 0.09;
/// Particelle attorno al bordo (true = acceso).
pub const BORDER_PARTICLES: bool = true;

// --- Temi -----------------------------------------------------------------------------

/// Un tema in una riga: nome, descrizione, effetto, header, pannello, testo voci,
/// separatori, selezione, accento, bagliore, testo selezionato.
#[allow(clippy::too_many_arguments)]
const fn theme(
    name: &'static str,
    desc: &'static str,
    fx: ThemeFx,
    titlebox: Rgba,
    bg: Rgba,
    text: Rgba,
    breaks: Rgba,
    selection: Rgba,
    accent: Rgba,
    glow: Rgba,
    selected_text: Rgba,
) -> KiritoTheme {
    KiritoTheme {
        name,
        gradients: true,
        rainbow: false,
        thin_line_over_footer: true,
        titlebox,
        bg,
        titletext: Rgba::new(255, 255, 255, 255),
        optiontext: text,
        selectedtext: selected_text,
        optionbreaks: breaks,
        optioncount: breaks,
        selectionhi: selection,
        accent,
        fx,
        glow,
        desc,
        font_title: THEME_FONT_TITLE,
        font_options: THEME_FONT_OPTIONS,
        font_selection: THEME_FONT_SELECTION,
        font_breaks: THEME_FONT_BREAKS,
    }
}

const WHITE: Rgba = Rgba::new(255, 255, 255, 255);

/// Tutti i temi. Il primo e' il predefinito.
pub const THEMES: &[KiritoTheme] = &[
    KiritoTheme {
        name: "KIRITO Violet",
        gradients: true,
        rainbow: false,
        thin_line_over_footer: true,
        titlebox: THEME_TITLEBOX,
        bg: THEME_BG,
        titletext: THEME_TITLE_TEXT,
        optiontext: THEME_OPTION_TEXT,
        selectedtext: THEME_SELECTED_TEXT,
        optionbreaks: THEME_BREAKS,
        optioncount: THEME_COUNTER,
        selectionhi: THEME_SELECTION,
        accent: THEME_ACCENT,
        fx: ThemeFx::Moonlight,
        glow: Rgba::new(236, 214, 255, 255),
        desc: "Samurai under the violet moon, drifting fireflies",
        font_title: THEME_FONT_TITLE,
        font_options: THEME_FONT_OPTIONS,
        font_selection: THEME_FONT_SELECTION,
        font_breaks: THEME_FONT_BREAKS,
    },
    theme(
        "Sakura Bloom",
        "Pink cherry blossom, falling petals",
        ThemeFx::Sakura,
        Rgba::new(26, 10, 20, 250),
        Rgba::new(22, 10, 18, 224),
        Rgba::new(252, 234, 243, 255),
        Rgba::new(255, 168, 206, 240),
        Rgba::new(226, 64, 140, 240),
        Rgba::new(255, 128, 186, 255),
        Rgba::new(255, 230, 242, 255),
        WHITE,
    ),
    theme(
        "Crimson Ronin",
        "Blood moon red, rising flames",
        ThemeFx::Embers,
        Rgba::new(18, 6, 8, 250),
        Rgba::new(16, 6, 8, 228),
        Rgba::new(246, 230, 230, 255),
        Rgba::new(255, 118, 118, 240),
        Rgba::new(190, 22, 42, 240),
        Rgba::new(255, 62, 78, 255),
        Rgba::new(255, 196, 128, 255),
        WHITE,
    ),
    theme(
        "Neon Tokyo",
        "Cyan & magenta city lights, neon rain",
        ThemeFx::NeonRain,
        Rgba::new(6, 8, 22, 250),
        Rgba::new(6, 8, 20, 226),
        Rgba::new(226, 246, 255, 255),
        Rgba::new(0, 226, 255, 240),
        Rgba::new(0, 150, 214, 240),
        Rgba::new(255, 0, 196, 255),
        Rgba::new(120, 255, 255, 255),
        WHITE,
    ),
    theme(
        "Frost Blade",
        "Ice blue steel, falling snow",
        ThemeFx::Snow,
        Rgba::new(8, 14, 26, 250),
        Rgba::new(8, 14, 24, 222),
        Rgba::new(232, 244, 255, 255),
        Rgba::new(168, 222, 255, 240),
        Rgba::new(48, 132, 214, 240),
        Rgba::new(140, 214, 255, 255),
        Rgba::new(238, 250, 255, 255),
        WHITE,
    ),
    theme(
        "Jade Dragon",
        "Emerald green & gold, floating lights",
        ThemeFx::Jade,
        Rgba::new(6, 18, 13, 250),
        Rgba::new(6, 16, 12, 225),
        Rgba::new(228, 250, 238, 255),
        Rgba::new(126, 240, 178, 240),
        Rgba::new(14, 140, 92, 240),
        Rgba::new(52, 226, 144, 255),
        Rgba::new(240, 210, 110, 255),
        WHITE,
    ),
    theme(
        "Golden Shogun",
        "Black lacquer & gold, sparkling dust",
        ThemeFx::GoldDust,
        Rgba::new(16, 12, 6, 250),
        Rgba::new(14, 11, 6, 228),
        Rgba::new(250, 242, 224, 255),
        Rgba::new(255, 210, 118, 240),
        Rgba::new(178, 128, 24, 240),
        Rgba::new(255, 196, 64, 255),
        Rgba::new(255, 244, 196, 255),
        WHITE,
    ),
    theme(
        "Raiden Storm",
        "Electric blue & yellow, lightning",
        ThemeFx::Storm,
        Rgba::new(8, 10, 24, 250),
        Rgba::new(8, 10, 22, 225),
        Rgba::new(230, 236, 255, 255),
        Rgba::new(250, 228, 96, 240),
        Rgba::new(64, 84, 240, 240),
        Rgba::new(118, 166, 255, 255),
        Rgba::new(255, 240, 128, 255),
        WHITE,
    ),
    theme(
        "Autumn Leaves",
        "Orange autumn, falling leaves",
        ThemeFx::Autumn,
        Rgba::new(18, 8, 4, 250),
        Rgba::new(16, 8, 4, 228),
        Rgba::new(255, 238, 224, 255),
        Rgba::new(255, 168, 78, 240),
        Rgba::new(222, 80, 10, 240),
        Rgba::new(255, 136, 36, 255),
        Rgba::new(255, 228, 120, 255),
        WHITE,
    ),
    theme(
        "Shadow Ninja",
        "Black & silver, drifting smoke",
        ThemeFx::Smoke,
        Rgba::new(10, 10, 12, 250),
        Rgba::new(10, 10, 12, 230),
        Rgba::new(232, 232, 238, 255),
        Rgba::new(176, 176, 188, 240),
        Rgba::new(226, 226, 232, 240),
        Rgba::new(204, 204, 214, 255),
        Rgba::new(255, 255, 255, 255),
        Rgba::new(12, 12, 16, 255),
    ),
    theme(
        "Abyss Tide",
        "Deep ocean teal, rising bubbles",
        ThemeFx::Abyss,
        Rgba::new(4, 14, 22, 250),
        Rgba::new(4, 14, 20, 225),
        Rgba::new(222, 246, 248, 255),
        Rgba::new(108, 230, 220, 240),
        Rgba::new(8, 138, 170, 240),
        Rgba::new(44, 210, 190, 255),
        Rgba::new(176, 255, 240, 255),
        WHITE,
    ),
];

// --- Animazioni di apertura, chiusura e avvio ----------------------------------------

/// Durata dell'animazione quando il menu si apre / si chiude (secondi).
pub const MENU_OPEN_SECS: f32 = 0.38;
pub const MENU_CLOSE_SECS: f32 = 0.28;
/// Durata della scritta "KIRITO Trainer Loaded" all'avvio del gioco (secondi).
pub const INTRO_SECS: f32 = 5.5;
/// Testo sotto la scritta KIRITO all'avvio.
pub const INTRO_SUBTITLE: &str = "TRAINER LOADED";
