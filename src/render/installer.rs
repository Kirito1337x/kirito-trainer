//! KIRITO Installer: finestra grafica a tema del trainer (`kirito-installer.exe`).
//!
//! Disegna con lo stesso motore del menu (banner animato, logo, scritta KIRITO, particelle
//! del tema) e per installare / disinstallare esegue `scripts\install.ps1` nascosto, la stessa
//! logica collaudata dell'installer a riga di comando. Non usa internet.
//!
//! Cartella attesa accanto all'exe: `dati\` con `dxgi.dll`, `scripts\install.ps1`, `config\` ...
//! (in sviluppo va bene anche la radice del progetto).

use std::cell::{Cell, RefCell};
use std::io::{BufRead, BufReader, Write as _};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::*;
use crate::kirito_fx as fx;

/// Misure logiche della finestra (a 100% di scala Windows).
const W: i32 = 880;
const H: i32 = 620;
const HEADER_H: i32 = 168;
const TAB_H: i32 = 46;
/// Inizio del contenuto delle schede (sotto banner e barra delle schede).
const TOP: i32 = HEADER_H + TAB_H;
const DISCORD_URL: &str = "https://discord.gg/4sgq9Y5BuY";
const SITE_URL: &str = "https://kirito1337.org";
/// Repository GitHub (pubblico) da cui il launcher legge l'ultima release.
const GITHUB_REPO: &str = "Kirito1337x/kirito-menu";
/// Tasti per aprire il menu (F8 = Spooner e F9 = Free Cam restano liberi).
const OPEN_KEY_OPTS: &[(&str, u8)] = &[("F7", 0x76), ("F4", 0x73), ("F5", 0x74), ("F6", 0x75), ("F10", 0x79), ("F11", 0x7A), ("INSERT", 0x2D)];
/// Tasti della Free Cam ("" = nessuno).
const FREECAM_KEY_OPTS: &[(&str, u8)] = &[("F9", 0x78), ("F10", 0x79), ("F11", 0x7A), ("", 0)];
/// Novità mostrate nella scheda NEWS (le piu' recenti prima).
const CHANGELOG: &[(&str, &str, &str, &str)] = &[
    ("1.0.0", "NEW", "19 Dec 2026", "New KIRITO launcher: tabs, themes, controls and update check."),
    ("1.0.0", "NEW", "19 Dec 2026", "Smooth 60 fps menu, 11 animated themes, 5 fonts and vehicle previews."),
    ("1.0.0", "FIX", "19 Dec 2026", "Works together with DLSS, OptiScaler, ReShade and other dxgi.dll mods."),
    ("1.0.0", "CHANGED", "19 Dec 2026", "F8 opens the Spooner camera, F9 opens the Free Cam."),
    ("1.0.0", "REMOVED", "19 Dec 2026", "Online co-op and servers: the menu is offline only."),
];
const VERSION: &str = env!("CARGO_PKG_VERSION");
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Controllo aggiornamenti dell'INSTALLER (il menu nel gioco resta offline, scelta dell'utente
/// 2026-12-19). Una sola GET a questo file: riga 1 = ultima versione ("1.0.1"),
/// riga 2 (facoltativa) = pagina di download https://...
const UPDATE_URL: &str = "https://kirito1337.org/kirito-menu/latest.txt";
const DOWNLOAD_PAGE: &str = "https://kirito1337.org";

/// (versione nuova, pagina di download) se online c'e' una versione piu' recente.
static NEW_VERSION: std::sync::OnceLock<(String, String)> = std::sync::OnceLock::new();

#[link(name = "wininet")]
unsafe extern "system" {
    fn InternetOpenW(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> *mut core::ffi::c_void;
    fn InternetOpenUrlW(
        h: *mut core::ffi::c_void,
        url: *const u16,
        headers: *const u16,
        headers_len: u32,
        flags: u32,
        ctx: usize,
    ) -> *mut core::ffi::c_void;
    fn InternetReadFile(h: *mut core::ffi::c_void, buf: *mut u8, len: u32, read: *mut u32) -> i32;
    fn InternetCloseHandle(h: *mut core::ffi::c_void) -> i32;
    fn InternetSetOptionW(h: *mut core::ffi::c_void, opt: u32, buf: *const core::ffi::c_void, len: u32) -> i32;
}

fn fetch_small(url: &str) -> Option<String> {
    let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let agent = w(&format!("KIRITO-Installer/{VERSION}"));
    let url = w(url);
    unsafe {
        let net = InternetOpenW(agent.as_ptr(), 0, std::ptr::null(), std::ptr::null(), 0);
        if net.is_null() {
            return None;
        }
        let timeout: u32 = 6000;
        for opt in [2u32, 5, 6] {
            // connect / receive / send timeout
            InternetSetOptionW(net, opt, (&raw const timeout).cast(), 4);
        }
        // RELOAD | NO_CACHE_WRITE | SECURE
        let h = InternetOpenUrlW(net, url.as_ptr(), std::ptr::null(), 0, 0x8000_0000 | 0x0400_0000 | 0x0080_0000, 0);
        let mut out = Vec::new();
        if !h.is_null() {
            let mut buf = [0u8; 512];
            loop {
                let mut n = 0u32;
                if InternetReadFile(h, buf.as_mut_ptr(), buf.len() as u32, &mut n) == 0 || n == 0 || out.len() > 4096 {
                    break;
                }
                out.extend_from_slice(&buf[..n as usize]);
            }
            InternetCloseHandle(h);
        }
        InternetCloseHandle(net);
        (!out.is_empty()).then(|| String::from_utf8_lossy(&out).into_owned())
    }
}

/// Legge "1.0.1\nhttps://..." e restituisce (versione, pagina) solo se valido.
fn parse_latest(txt: &str) -> Option<(String, String)> {
    let mut lines = txt.lines().map(str::trim).filter(|l| !l.is_empty());
    let v = lines.next()?.trim_start_matches(['v', 'V']).to_owned();
    let parts: Vec<&str> = v.split('.').collect();
    if parts.len() != 3 || parts.iter().any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let page = lines
        .next()
        .filter(|l| l.starts_with("https://") && l.len() < 300 && !l.contains(['"', ' ', '<', '>']))
        .unwrap_or(DOWNLOAD_PAGE)
        .to_owned();
    Some((v, page))
}

/// Ultima release del repository GitHub: (versione dal tag "v1.2.3", pagina della release).
fn latest_from_github() -> Option<(String, String)> {
    let json = fetch_small(&format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest"))?;
    let i = json.find("\"tag_name\"")?;
    let rest = &json[i + 10..];
    let q0 = rest.find('"')? + 1;
    let q1 = q0 + rest[q0..].find('"')?;
    let tag = &rest[q0..q1];
    let (v, _) = parse_latest(tag)?;
    Some((v, format!("https://github.com/{GITHUB_REPO}/releases/latest")))
}

fn start_update_check() {
    let _ = std::thread::Builder::new().name("kirito-update-check".into()).spawn(|| {
        if let Some((v, page)) = latest_from_github().or_else(|| fetch_small(UPDATE_URL).as_deref().and_then(parse_latest))
            && ver_tuple(&v) > ver_tuple(VERSION)
        {
            let _ = NEW_VERSION.set((v, page));
        }
    });
}

/// Testi dell'installer nella lingua di Windows (inglese se la lingua non c'e').
struct Tr {
    working_install: &'static str,
    working_uninstall: &'static str,
    done_install: &'static str,
    done_uninstall: &'static str,
    done_fail: &'static str,
    ps_fail: &'static str,
    no_data: &'static str,
    pick_first: &'static str,
    pick_title: &'static str,
    label: &'static str,
    label_hint: &'static str,
    field_empty: &'static str,
    browse: &'static str,
    st_none: &'static str,
    st_installed: &'static str,
    st_noexe: &'static str,
    st_ready: &'static str,
    info: &'static str,
    uninstall: &'static str,
    uninstall_sure: &'static str,
    install: &'static str,
    update: &'static str,
    done_update: &'static str,
    st_update: &'static str,
    new_version: &'static str,
    tab_install: &'static str,
    tab_theme: &'static str,
    tab_controls: &'static str,
    tab_news: &'static str,
    save: &'static str,
    saved: &'static str,
    need_install: &'static str,
    k_open: &'static str,
    k_open_d: &'static str,
    k_freecam: &'static str,
    k_freecam_d: &'static str,
    k_font: &'static str,
    k_font_d: &'static str,
    k_anim: &'static str,
    k_anim_d: &'static str,
    theme_hint: &'static str,
    none_key: &'static str,
    no_data_long: &'static str,
    sub_install: &'static str,
    sub_uninstall: &'static str,
    see_details: &'static str,
    open_folder: &'static str,
    back: &'static str,
    close: &'static str,
}

static TR_IT: Tr = Tr {
    working_install: "INSTALLAZIONE IN CORSO",
    working_uninstall: "DISINSTALLAZIONE IN CORSO",
    done_install: "KIRITO INSTALLATO!",
    done_uninstall: "KIRITO DISINSTALLATO",
    done_fail: "QUALCOSA E' ANDATO STORTO",
    ps_fail: "Non riesco ad avviare PowerShell",
    no_data: "Manca la cartella 'dati' accanto all'installer.",
    pick_first: "Prima scegli la cartella della port con SFOGLIA.",
    pick_title: "Scegli la cartella della port (es. VODKA, LarpCity: quella con l'.exe)",
    label: "CARTELLA DELLA PORT",
    label_hint: "(es. VODKA, LarpCity)",
    field_empty: "Nessuna cartella: premi SFOGLIA e scegli la cartella della port",
    browse: "SFOGLIA...",
    st_none: "Scegli la cartella della port, quella con l'.exe (es. VODKA o LarpCity).",
    st_installed: "KIRITO e' gia' installato qui: INSTALLA lo aggiorna e tiene le tue impostazioni.",
    st_noexe: "Attenzione: in questa cartella non c'e' nessun .exe. Sei sicuro che sia quella giusta?",
    st_ready: "Cartella pronta: premi INSTALLA (anteprime dei veicoli incluse).",
    info: "Il menu funziona solo offline, in story mode.  F7 apre e chiude il menu nel gioco.",
    uninstall: "DISINSTALLA",
    uninstall_sure: "SICURO? CLICCA ANCORA",
    install: "INSTALLA",
    update: "AGGIORNA",
    done_update: "KIRITO AGGIORNATO!",
    st_update: "In questa cartella c'e' KIRITO {old}: INSTALLA mette la {new} (le impostazioni restano).",
    new_version: "Nuova versione {new} disponibile (hai {cur}): aggiorna solo se vuoi.",
    tab_install: "INSTALLA",
    tab_theme: "TEMA",
    tab_controls: "COMANDI",
    tab_news: "NOVITÀ",
    save: "SALVA IMPOSTAZIONI",
    saved: "Impostazioni salvate nel gioco!",
    need_install: "Installa prima KIRITO in questa cartella per salvare.",
    k_open: "Tasto apri menu",
    k_open_d: "Apre e chiude il menu nel gioco.",
    k_freecam: "Free Cam",
    k_freecam_d: "Camera libera senza HUD (F8 = Spooner).",
    k_font: "Font del menu",
    k_font_d: "Carattere delle scritte del menu.",
    k_anim: "Animazioni",
    k_anim_d: "Banner, particelle e bordo animati.",
    theme_hint: "Il tema si vede subito qui; nel gioco dopo SALVA.",
    none_key: "NESSUNO",
    no_data_long: "Manca la cartella 'dati' accanto all'installer: estrai tutto il pacchetto.",
    sub_install: "Avvia il gioco e premi F7 per aprire il menu.",
    sub_uninstall: "File originali ripristinati: il gioco e' come prima.",
    see_details: "Guarda i dettagli qui sotto.",
    open_folder: "APRI CARTELLA",
    back: "INDIETRO",
    close: "CHIUDI",
};

static TR_EN: Tr = Tr {
    working_install: "INSTALLING",
    working_uninstall: "UNINSTALLING",
    done_install: "KIRITO INSTALLED!",
    done_uninstall: "KIRITO UNINSTALLED",
    done_fail: "SOMETHING WENT WRONG",
    ps_fail: "Cannot start PowerShell",
    no_data: "The 'dati' folder next to the installer is missing.",
    pick_first: "First choose the port folder with BROWSE.",
    pick_title: "Choose the port folder (e.g. VODKA, LarpCity: the one with the .exe)",
    label: "PORT FOLDER",
    label_hint: "(e.g. VODKA, LarpCity)",
    field_empty: "No folder: press BROWSE and choose the port folder",
    browse: "BROWSE...",
    st_none: "Choose the port folder, the one with the .exe (e.g. VODKA or LarpCity).",
    st_installed: "KIRITO is already installed here: INSTALL updates it and keeps your settings.",
    st_noexe: "Warning: there is no .exe in this folder. Are you sure it is the right one?",
    st_ready: "Folder ready: press INSTALL (vehicle previews included).",
    info: "The menu works offline only, in story mode.  F7 opens and closes the menu in game.",
    uninstall: "UNINSTALL",
    uninstall_sure: "SURE? CLICK AGAIN",
    install: "INSTALL",
    update: "UPDATE",
    done_update: "KIRITO UPDATED!",
    st_update: "This folder has KIRITO {old}: INSTALL puts {new} (your settings are kept).",
    new_version: "New version {new} available (you have {cur}): update only if you want.",
    tab_install: "INSTALL",
    tab_theme: "THEME",
    tab_controls: "CONTROLS",
    tab_news: "NEWS",
    save: "SAVE SETTINGS",
    saved: "Settings saved to the game!",
    need_install: "Install KIRITO in this folder first to save.",
    k_open: "Menu key",
    k_open_d: "Opens and closes the menu in game.",
    k_freecam: "Free Cam",
    k_freecam_d: "HUD-free camera (F8 = Spooner).",
    k_font: "Menu font",
    k_font_d: "Font used by the menu.",
    k_anim: "Animations",
    k_anim_d: "Animated banner, particles and border.",
    theme_hint: "You see the theme here now; in game after SAVE.",
    none_key: "NONE",
    no_data_long: "The 'dati' folder next to the installer is missing: extract the whole package.",
    sub_install: "Start the game and press F7 to open the menu.",
    sub_uninstall: "Original files restored: the game is back as it was.",
    see_details: "See the details below.",
    open_folder: "OPEN FOLDER",
    back: "BACK",
    close: "CLOSE",
};

static TR_ES: Tr = Tr {
    working_install: "INSTALANDO",
    working_uninstall: "DESINSTALANDO",
    done_install: "¡KIRITO INSTALADO!",
    done_uninstall: "KIRITO DESINSTALADO",
    done_fail: "ALGO HA SALIDO MAL",
    ps_fail: "No se puede iniciar PowerShell",
    no_data: "Falta la carpeta 'dati' junto al instalador.",
    pick_first: "Primero elige la carpeta del port con EXAMINAR.",
    pick_title: "Elige la carpeta del port (ej. VODKA, LarpCity: la que tiene el .exe)",
    label: "CARPETA DEL PORT",
    label_hint: "(ej. VODKA, LarpCity)",
    field_empty: "Sin carpeta: pulsa EXAMINAR y elige la carpeta del port",
    browse: "EXAMINAR...",
    st_none: "Elige la carpeta del port, la que tiene el .exe (ej. VODKA o LarpCity).",
    st_installed: "KIRITO ya está instalado aquí: INSTALAR lo actualiza y conserva tus ajustes.",
    st_noexe: "Atención: en esta carpeta no hay ningún .exe. ¿Seguro que es la correcta?",
    st_ready: "Carpeta lista: pulsa INSTALAR (vistas previas de vehículos incluidas).",
    info: "El menú funciona solo sin conexión, en modo historia.  F7 abre y cierra el menú.",
    uninstall: "DESINSTALAR",
    uninstall_sure: "¿SEGURO? PULSA OTRA VEZ",
    install: "INSTALAR",
    update: "ACTUALIZAR",
    done_update: "¡KIRITO ACTUALIZADO!",
    st_update: "Esta carpeta tiene KIRITO {old}: INSTALAR pone la {new} (se conservan tus ajustes).",
    new_version: "Nueva versión {new} disponible (tienes {cur}): actualiza solo si quieres.",
    tab_install: "INSTALAR",
    tab_theme: "TEMA",
    tab_controls: "CONTROLES",
    tab_news: "NOVEDADES",
    save: "GUARDAR AJUSTES",
    saved: "¡Ajustes guardados en el juego!",
    need_install: "Primero instala KIRITO en esta carpeta para guardar.",
    k_open: "Tecla del menú",
    k_open_d: "Abre y cierra el menú en el juego.",
    k_freecam: "Free Cam",
    k_freecam_d: "Cámara libre sin HUD (F8 = Spooner).",
    k_font: "Fuente del menú",
    k_font_d: "Letra usada por el menú.",
    k_anim: "Animaciones",
    k_anim_d: "Banner, partículas y borde animados.",
    theme_hint: "El tema se ve aquí ya; en el juego tras GUARDAR.",
    none_key: "NINGUNA",
    no_data_long: "Falta la carpeta 'dati' junto al instalador: extrae todo el paquete.",
    sub_install: "Inicia el juego y pulsa F7 para abrir el menú.",
    sub_uninstall: "Archivos originales restaurados: el juego está como antes.",
    see_details: "Mira los detalles abajo.",
    open_folder: "ABRIR CARPETA",
    back: "ATRÁS",
    close: "CERRAR",
};

static TR_FR: Tr = Tr {
    working_install: "INSTALLATION EN COURS",
    working_uninstall: "DÉSINSTALLATION EN COURS",
    done_install: "KIRITO INSTALLÉ !",
    done_uninstall: "KIRITO DÉSINSTALLÉ",
    done_fail: "UN PROBLÈME EST SURVENU",
    ps_fail: "Impossible de lancer PowerShell",
    no_data: "Le dossier 'dati' à côté de l'installateur est absent.",
    pick_first: "Choisis d'abord le dossier du port avec PARCOURIR.",
    pick_title: "Choisis le dossier du port (ex. VODKA, LarpCity : celui avec le .exe)",
    label: "DOSSIER DU PORT",
    label_hint: "(ex. VODKA, LarpCity)",
    field_empty: "Aucun dossier : appuie sur PARCOURIR et choisis le dossier du port",
    browse: "PARCOURIR...",
    st_none: "Choisis le dossier du port, celui avec le .exe (ex. VODKA ou LarpCity).",
    st_installed: "KIRITO est déjà installé ici : INSTALLER le met à jour et garde tes réglages.",
    st_noexe: "Attention : aucun .exe dans ce dossier. Es-tu sûr que c'est le bon ?",
    st_ready: "Dossier prêt : appuie sur INSTALLER (aperçus des véhicules inclus).",
    info: "Le menu fonctionne hors ligne, en mode histoire.  F7 ouvre et ferme le menu en jeu.",
    uninstall: "DÉSINSTALLER",
    uninstall_sure: "SÛR ? CLIQUE ENCORE",
    install: "INSTALLER",
    update: "METTRE À JOUR",
    done_update: "KIRITO MIS À JOUR !",
    st_update: "Ce dossier contient KIRITO {old} : INSTALLER met la {new} (réglages conservés).",
    new_version: "Nouvelle version {new} disponible (tu as {cur}) : mets à jour si tu veux.",
    tab_install: "INSTALLER",
    tab_theme: "THÈME",
    tab_controls: "COMMANDES",
    tab_news: "NOUVEAUTÉS",
    save: "ENREGISTRER",
    saved: "Réglages enregistrés dans le jeu !",
    need_install: "Installe d'abord KIRITO dans ce dossier pour enregistrer.",
    k_open: "Touche du menu",
    k_open_d: "Ouvre et ferme le menu en jeu.",
    k_freecam: "Free Cam",
    k_freecam_d: "Caméra libre sans HUD (F8 = Spooner).",
    k_font: "Police du menu",
    k_font_d: "Police utilisée par le menu.",
    k_anim: "Animations",
    k_anim_d: "Bannière, particules et bordure animées.",
    theme_hint: "Le thème est visible ici ; en jeu après ENREGISTRER.",
    none_key: "AUCUNE",
    no_data_long: "Le dossier 'dati' est absent : extrais tout le paquet.",
    sub_install: "Lance le jeu et appuie sur F7 pour ouvrir le menu.",
    sub_uninstall: "Fichiers d'origine restaurés : le jeu est comme avant.",
    see_details: "Voir les détails ci-dessous.",
    open_folder: "OUVRIR LE DOSSIER",
    back: "RETOUR",
    close: "FERMER",
};

static TR_DE: Tr = Tr {
    working_install: "INSTALLATION LÄUFT",
    working_uninstall: "DEINSTALLATION LÄUFT",
    done_install: "KIRITO INSTALLIERT!",
    done_uninstall: "KIRITO DEINSTALLIERT",
    done_fail: "ETWAS IST SCHIEFGELAUFEN",
    ps_fail: "PowerShell kann nicht gestartet werden",
    no_data: "Der Ordner 'dati' neben dem Installer fehlt.",
    pick_first: "Wähle zuerst den Port-Ordner mit DURCHSUCHEN.",
    pick_title: "Port-Ordner wählen (z. B. VODKA, LarpCity: der mit der .exe)",
    label: "PORT-ORDNER",
    label_hint: "(z. B. VODKA, LarpCity)",
    field_empty: "Kein Ordner: DURCHSUCHEN drücken und den Port-Ordner wählen",
    browse: "DURCHSUCHEN...",
    st_none: "Wähle den Port-Ordner mit der .exe (z. B. VODKA oder LarpCity).",
    st_installed: "KIRITO ist hier schon installiert: INSTALLIEREN aktualisiert, Einstellungen bleiben.",
    st_noexe: "Achtung: in diesem Ordner ist keine .exe. Ist es sicher der richtige?",
    st_ready: "Ordner bereit: INSTALLIEREN drücken (Fahrzeugvorschauen inklusive).",
    info: "Das Menü funktioniert nur offline, im Story-Modus.  F7 öffnet und schließt das Menü.",
    uninstall: "DEINSTALLIEREN",
    uninstall_sure: "SICHER? NOCHMAL KLICKEN",
    install: "INSTALLIEREN",
    update: "AKTUALISIEREN",
    done_update: "KIRITO AKTUALISIERT!",
    st_update: "In diesem Ordner ist KIRITO {old}: INSTALLIEREN setzt {new} (Einstellungen bleiben).",
    new_version: "Neue Version {new} verfügbar (du hast {cur}): nur aktualisieren, wenn du willst.",
    tab_install: "INSTALLIEREN",
    tab_theme: "THEMA",
    tab_controls: "STEUERUNG",
    tab_news: "NEUIGKEITEN",
    save: "SPEICHERN",
    saved: "Einstellungen im Spiel gespeichert!",
    need_install: "Installiere KIRITO zuerst in diesem Ordner, um zu speichern.",
    k_open: "Menü-Taste",
    k_open_d: "Öffnet und schließt das Menü im Spiel.",
    k_freecam: "Free Cam",
    k_freecam_d: "Freie Kamera ohne HUD (F8 = Spooner).",
    k_font: "Menü-Schrift",
    k_font_d: "Schriftart des Menüs.",
    k_anim: "Animationen",
    k_anim_d: "Animiertes Banner, Partikel und Rahmen.",
    theme_hint: "Thema hier sofort sichtbar, im Spiel nach SPEICHERN.",
    none_key: "KEINE",
    no_data_long: "Der Ordner 'dati' fehlt: das ganze Paket entpacken.",
    sub_install: "Starte das Spiel und drücke F7, um das Menü zu öffnen.",
    sub_uninstall: "Originaldateien wiederhergestellt: das Spiel ist wie vorher.",
    see_details: "Details siehe unten.",
    open_folder: "ORDNER ÖFFNEN",
    back: "ZURÜCK",
    close: "SCHLIESSEN",
};

static TR_PT: Tr = Tr {
    working_install: "INSTALANDO",
    working_uninstall: "DESINSTALANDO",
    done_install: "KIRITO INSTALADO!",
    done_uninstall: "KIRITO DESINSTALADO",
    done_fail: "ALGO DEU ERRADO",
    ps_fail: "Não foi possível iniciar o PowerShell",
    no_data: "Falta a pasta 'dati' ao lado do instalador.",
    pick_first: "Primeiro escolha a pasta do port com PROCURAR.",
    pick_title: "Escolha a pasta do port (ex. VODKA, LarpCity: a que tem o .exe)",
    label: "PASTA DO PORT",
    label_hint: "(ex. VODKA, LarpCity)",
    field_empty: "Nenhuma pasta: clique em PROCURAR e escolha a pasta do port",
    browse: "PROCURAR...",
    st_none: "Escolha a pasta do port, a que tem o .exe (ex. VODKA ou LarpCity).",
    st_installed: "O KIRITO já está instalado aqui: INSTALAR atualiza e mantém suas configurações.",
    st_noexe: "Atenção: não há nenhum .exe nesta pasta. Tem certeza de que é a certa?",
    st_ready: "Pasta pronta: clique em INSTALAR (prévias dos veículos incluídas).",
    info: "O menu funciona só offline, no modo história.  F7 abre e fecha o menu no jogo.",
    uninstall: "DESINSTALAR",
    uninstall_sure: "CERTEZA? CLIQUE DE NOVO",
    install: "INSTALAR",
    update: "ATUALIZAR",
    done_update: "KIRITO ATUALIZADO!",
    st_update: "Esta pasta tem o KIRITO {old}: INSTALAR coloca a {new} (configurações mantidas).",
    new_version: "Nova versão {new} disponível (você tem {cur}): atualize só se quiser.",
    tab_install: "INSTALAR",
    tab_theme: "TEMA",
    tab_controls: "CONTROLES",
    tab_news: "NOVIDADES",
    save: "SALVAR",
    saved: "Configurações salvas no jogo!",
    need_install: "Instale o KIRITO nesta pasta primeiro para salvar.",
    k_open: "Tecla do menu",
    k_open_d: "Abre e fecha o menu no jogo.",
    k_freecam: "Free Cam",
    k_freecam_d: "Câmera livre sem HUD (F8 = Spooner).",
    k_font: "Fonte do menu",
    k_font_d: "Fonte usada pelo menu.",
    k_anim: "Animações",
    k_anim_d: "Banner, partículas e borda animados.",
    theme_hint: "O tema aparece aqui já; no jogo depois de SALVAR.",
    none_key: "NENHUMA",
    no_data_long: "Falta a pasta 'dati' ao lado do instalador: extraia o pacote inteiro.",
    sub_install: "Inicie o jogo e pressione F7 para abrir o menu.",
    sub_uninstall: "Arquivos originais restaurados: o jogo está como antes.",
    see_details: "Veja os detalhes abaixo.",
    open_folder: "ABRIR PASTA",
    back: "VOLTAR",
    close: "FECHAR",
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

/// Lingua dell'interfaccia di Windows (`KIRITO_INSTALLER_LANG` = it/en/es/fr/de/pt la forza).
fn tr() -> &'static Tr {
    static T: std::sync::OnceLock<&'static Tr> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let code = std::env::var("KIRITO_INSTALLER_LANG").unwrap_or_default();
        let primary = match code.as_str() {
            "it" => 0x10,
            "en" => 0x09,
            "es" => 0x0A,
            "fr" => 0x0C,
            "de" => 0x07,
            "pt" => 0x16,
            _ => (unsafe { GetUserDefaultUILanguage() }) & 0x3FF,
        };
        match primary {
            0x10 => &TR_IT,
            0x0A => &TR_ES,
            0x0C => &TR_FR,
            0x07 => &TR_DE,
            0x16 => &TR_PT,
            _ => &TR_EN,
        }
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Btn {
    Close,
    Minimize,
    Browse,
    Install,
    Uninstall,
    Theme(usize),
    Back,
    OpenFolder,
    Download,
    Tab(usize),
    Opt(usize, usize),
    Toggle(usize),
    Save,
    Discord,
    Site,
    Github,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Job {
    Install,
    Update,
    Uninstall,
}

impl Job {
    fn working_title(self) -> &'static str {
        match self {
            Self::Install | Self::Update => tr().working_install,
            Self::Uninstall => tr().working_uninstall,
        }
    }
    fn done_title(self, ok: bool) -> &'static str {
        match (self, ok) {
            (Self::Install, true) => tr().done_install,
            (Self::Update, true) => tr().done_update,
            (Self::Uninstall, true) => tr().done_uninstall,
            _ => tr().done_fail,
        }
    }
}

/// Stato condiviso con il thread che esegue PowerShell.
#[derive(Default)]
struct JobState {
    log: Vec<String>,
    errors: Vec<String>,
    finished: Option<bool>,
}

enum Phase {
    Home,
    Working(Job, Instant),
    Done(Job, bool),
}

#[derive(Clone, Copy, PartialEq)]
enum Ev {
    Move(i32, i32),
    Down(i32, i32),
    Up(i32, i32),
}

thread_local! {
    static EVENTS: RefCell<Vec<Ev>> = const { RefCell::new(Vec::new()) };
    /// Rettangoli (logici) dei tasti nell'header: li' la finestra non si trascina.
    static NO_DRAG: RefCell<Vec<[i32; 4]>> = const { RefCell::new(Vec::new()) };
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
    static HAND: Cell<bool> = const { Cell::new(false) };
}

struct App {
    canvas: Canvas,
    text: TextRasterizer,
    banner: Option<crate::kirito_anim::KAnim>,
    logo: Option<crate::kirito_anim::KAnim>,
    logo_tint: Vec<u32>,
    wordmark: Option<(usize, fx::WordmarkColors, fx::Wordmark)>,
    theme: usize,
    payload: Option<PathBuf>,
    game_dir: Option<PathBuf>,
    phase: Phase,
    job: Arc<Mutex<JobState>>,
    mouse: (i32, i32),
    hover: Option<Btn>,
    pressed: Option<Btn>,
    hits: Vec<(Btn, [i32; 4])>,
    uninstall_armed: Option<Instant>,
    note: Option<(String, Instant)>,
    t0: Instant,
    tab: usize,
    cfg: Option<crate::config::KiritoConfig>,
    cfg_dir: Option<PathBuf>,
    saved_at: Option<Instant>,
}

fn last_dir_file() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("KiritoMenu").join("installer_last.txt"))
}

/// Cerca la cartella con `scripts\install.ps1` accanto all'exe (`dati\`), poi nella radice del progetto.
fn find_payload() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.to_path_buf();
    let mut cands = vec![dir.join("dati"), dir.clone()];
    if let Some(root) = dir.parent().and_then(Path::parent) {
        cands.push(root.to_path_buf());
    }
    cands.into_iter().find(|c| c.join("scripts").join("install.ps1").is_file())
}

fn kirito_stuff_dir(game: &Path) -> PathBuf {
    game.join("kiritoStuff")
}

/// Versione di KIRITO installata nella cartella (scritta dall'installer dopo ogni installazione).
fn installed_version(game: &Path) -> Option<String> {
    let s = std::fs::read_to_string(kirito_stuff_dir(game).join("kirito_version.txt")).ok()?;
    let s = s.trim().trim_start_matches(['v', 'V']).to_owned();
    (!s.is_empty()).then_some(s)
}

fn ver_tuple(s: &str) -> (u32, u32, u32) {
    let mut it = s.split('.').map(|p| p.trim().parse::<u32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0), it.next().unwrap_or(0))
}

/// KIRITO e' installato qui ma in una versione piu' vecchia (o senza versione: installazioni prima della v1).
fn update_available(game: &Path) -> bool {
    kirito_stuff_dir(game).is_dir()
        && installed_version(game).is_none_or(|v| ver_tuple(&v) < ver_tuple(VERSION))
}

fn has_exe(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|rd| {
        rd.flatten()
            .any(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")))
    })
}

impl App {
    fn new(scale: f32) -> Self {
        let mut canvas = Canvas::new();
        if scale > 1.01 {
            canvas.set_physical_size(
                (CANVAS_W as f32 * scale).round() as usize,
                (CANVAS_H as f32 * scale).round() as usize,
            );
        }
        let mut text = TextRasterizer::new();
        text.set_dpi_scale(canvas.dpi_scale);
        let game_dir = last_dir_file()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .map(|s| PathBuf::from(s.trim()))
            .filter(|p| p.is_dir());
        Self {
            canvas,
            text,
            banner: crate::kirito_anim::KAnim::parse(crate::kirito_anim::BANNER_KANIM),
            logo: crate::kirito_anim::KAnim::parse(crate::kirito_anim::LOGO_KANIM),
            logo_tint: Vec::new(),
            wordmark: None,
            theme: 0,
            payload: find_payload(),
            game_dir,
            phase: Phase::Home,
            job: Arc::new(Mutex::new(JobState::default())),
            mouse: (-1, -1),
            hover: None,
            pressed: None,
            hits: Vec::new(),
            uninstall_armed: None,
            note: None,
            t0: Instant::now(),
            tab: 0,
            cfg: None,
            cfg_dir: None,
            saved_at: None,
        }
    }

    fn theme(&self) -> &'static crate::config::KiritoTheme {
        &crate::config::THEMES[self.theme.min(crate::config::THEMES.len() - 1)]
    }

    fn set_note(&mut self, s: &str) {
        self.note = Some((s.to_owned(), Instant::now()));
    }

    // ---------------------------------------------------------------- lavori in background

    fn start_job(&mut self, job: Job, script: PathBuf, args: Vec<String>) {
        let state = Arc::new(Mutex::new(JobState::default()));
        self.job = state.clone();
        self.phase = Phase::Working(job, Instant::now());
        std::thread::spawn(move || {
            let push = |st: &Arc<Mutex<JobState>>, line: String, err: bool| {
                let clean: String = line.chars().filter(|c| !c.is_control()).collect();
                let clean = clean.trim().to_owned();
                if clean.is_empty() || clean.chars().all(|c| c == '=' || c == '-') {
                    return;
                }
                let mut g = st.lock().unwrap_or_else(|e| e.into_inner());
                if err {
                    g.errors.push(clean.clone());
                }
                g.log.push(clean);
                let n = g.log.len();
                if n > 400 {
                    g.log.drain(..n - 400);
                }
            };
            let mut cmd = Command::new("powershell.exe");
            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
                .arg(&script)
                .args(&args)
                .env("KIRITO_NO_PAUSE", "1")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .creation_flags(CREATE_NO_WINDOW);
            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(e) => {
                    push(&state, format!("{}: {e}", tr().ps_fail), true);
                    state.lock().unwrap_or_else(|e| e.into_inner()).finished = Some(false);
                    return;
                }
            };
            // Eventuali domande dello script prendono la risposta predefinita (Invio).
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(b"\r\n\r\n\r\n\r\n\r\n\r\n");
            }
            let err_thread = child.stderr.take().map(|se| {
                let st = state.clone();
                std::thread::spawn(move || {
                    for line in BufReader::new(se).split(b'\n').map_while(Result::ok) {
                        push(&st, String::from_utf8_lossy(&line).into_owned(), true);
                    }
                })
            });
            if let Some(so) = child.stdout.take() {
                for line in BufReader::new(so).split(b'\n').map_while(Result::ok) {
                    push(&state, String::from_utf8_lossy(&line).into_owned(), false);
                }
            }
            if let Some(t) = err_thread {
                let _ = t.join();
            }
            let ok = child.wait().is_ok_and(|s| s.success());
            state.lock().unwrap_or_else(|e| e.into_inner()).finished = Some(ok);
        });
    }

    fn run_install(&mut self, uninstall: bool) {
        let Some(payload) = self.payload.clone() else {
            self.set_note(tr().no_data);
            return;
        };
        let Some(game) = self.game_dir.clone() else {
            self.set_note(tr().pick_first);
            return;
        };
        let script = payload.join("scripts").join("install.ps1");
        let mut args = vec!["-GameDir".to_owned(), game.display().to_string()];
        if uninstall {
            args.insert(0, "-Uninstall".to_owned());
            self.start_job(Job::Uninstall, script, args);
        } else {
            args.extend(["-Mode".to_owned(), "trainer".to_owned(), "-SkipBuild".to_owned()]);
            let job = if self.game_dir.as_deref().is_some_and(update_available) { Job::Update } else { Job::Install };
            self.start_job(job, script, args);
        }
    }

    fn browse(&mut self, hwnd: windows::Win32::Foundation::HWND) {
        if let Some(dir) = pick_folder(hwnd, tr().pick_title) {
            if let Some(f) = last_dir_file() {
                if let Some(p) = f.parent() {
                    let _ = std::fs::create_dir_all(p);
                }
                let _ = std::fs::write(f, dir.display().to_string());
            }
            self.game_dir = Some(dir);
            self.uninstall_armed = None;
        }
    }

    // ---------------------------------------------------------------- input

    fn hit(&self, x: i32, y: i32) -> Option<Btn> {
        self.hits
            .iter()
            .rev()
            .find(|(_, r)| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3])
            .map(|(b, _)| *b)
    }

    /// Ritorna `true` se la finestra va chiusa.
    fn handle_events(&mut self, hwnd: windows::Win32::Foundation::HWND) -> bool {
        let evs: Vec<Ev> = EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut()));
        for ev in evs {
            match ev {
                Ev::Move(x, y) => {
                    self.mouse = (x, y);
                }
                Ev::Down(x, y) => {
                    self.mouse = (x, y);
                    self.pressed = self.hit(x, y);
                }
                Ev::Up(x, y) => {
                    self.mouse = (x, y);
                    let b = self.hit(x, y);
                    let p = self.pressed.take();
                    if b.is_some() && b == p && self.click(b.unwrap_or(Btn::Back), hwnd) {
                        return true;
                    }
                }
            }
        }
        self.hover = self.hit(self.mouse.0, self.mouse.1);
        HAND.with(|h| h.set(self.hover.is_some()));
        false
    }

    fn click(&mut self, b: Btn, hwnd: windows::Win32::Foundation::HWND) -> bool {
        use windows::Win32::UI::WindowsAndMessaging::{SW_MINIMIZE, ShowWindow};
        let busy = matches!(self.phase, Phase::Working(..));
        match b {
            Btn::Close | Btn::Quit => return !busy,
            Btn::Minimize => unsafe {
                let _ = ShowWindow(hwnd, SW_MINIMIZE);
            },
            Btn::Theme(i) => {
                self.theme = i;
                self.wordmark = None;
                if let Some(c) = &mut self.cfg {
                    c.apply_theme(&crate::config::THEMES[i]);
                }
            }
            _ if busy => {}
            Btn::Browse => self.browse(hwnd),
            Btn::Install => self.run_install(false),
            Btn::Discord => Self::open_url(DISCORD_URL),
            Btn::Site => Self::open_url(SITE_URL),
            Btn::Github => Self::open_url(&format!("https://github.com/{GITHUB_REPO}")),
            Btn::Tab(i) => self.tab = i,
            Btn::Save => self.save_settings(),
            Btn::Toggle(_) => {
                if let Some(c) = &mut self.cfg {
                    c.animated_banner = !c.animated_banner;
                }
            }
            Btn::Opt(row, i) => {
                if let Some(c) = &mut self.cfg {
                    match row {
                        0 => {
                            c.open_key_vk = OPEN_KEY_OPTS[i].1;
                            if c.detached_cam_hotkey_vk == c.open_key_vk {
                                c.detached_cam_hotkey_vk = 0;
                            }
                        }
                        1 => {
                            let v = FREECAM_KEY_OPTS[i].1;
                            if v == 0 || v != c.open_key_vk {
                                c.detached_cam_hotkey_vk = v;
                            }
                        }
                        _ => c.kirito_font = i as u8,
                    }
                }
            }
            Btn::Download => {
                if let Some((_, page)) = NEW_VERSION.get() {
                    let _ = Command::new("explorer.exe").arg(page).spawn();
                }
            }
            Btn::Uninstall => {
                if self.game_dir.is_none() {
                    self.set_note(tr().pick_first);
                } else if self.uninstall_armed.is_some_and(|t| t.elapsed() < Duration::from_secs(4)) {
                    self.uninstall_armed = None;
                    self.run_install(true);
                } else {
                    self.uninstall_armed = Some(Instant::now());
                }
            }
            Btn::Back => self.phase = Phase::Home,
            Btn::OpenFolder => {
                if let Some(d) = &self.game_dir {
                    let _ = Command::new("explorer.exe").arg(d).spawn();
                }
            }
        }
        false
    }

    fn poll_job(&mut self) {
        if let Phase::Working(job, started) = self.phase {
            let fin = self.job.lock().unwrap_or_else(|e| e.into_inner()).finished;
            // resta almeno un attimo sulla schermata di lavoro, cosi' si vede l'animazione
            if let Some(ok) = fin
                && started.elapsed() > Duration::from_millis(1400)
            {
                if ok && matches!(job, Job::Install | Job::Update)
                    && let Some(d) = &self.game_dir
                {
                    let _ = std::fs::write(kirito_stuff_dir(d).join("kirito_version.txt"), VERSION);
                }
                self.phase = Phase::Done(job, ok);
            }
        }
    }

    // ---------------------------------------------------------------- disegno

    fn render(&mut self) {
        let theme = self.theme();
        let accent = theme.accent;
        let _ = theme.glow;
        let t = self.t0.elapsed().as_secs_f32();
        let (pw, ph) = (self.canvas.sx(W) as usize, self.canvas.sx(H) as usize);
        self.canvas.clear_rect([0, 0, pw.min(self.canvas.phys_w), ph.min(self.canvas.phys_h)]);
        self.hits.clear();

        // sfondo: vetro scuro con una leggera tinta del tema
        let bg = Rgba::new(lerp_u8(10, accent.r, 0.05), lerp_u8(9, accent.g, 0.05), lerp_u8(16, accent.b, 0.06), 255);
        self.canvas.fill_rect(0, 0, W, H, bg);
        for j in 0..(H - HEADER_H) {
            let k = j as f32 / (H - HEADER_H) as f32;
            let a = (34.0 * (1.0 - k)) as u8;
            if a > 0 {
                self.canvas.fill_rect(0, HEADER_H + j, W, 1, Rgba::new(accent.r, accent.g, accent.b, a));
            }
        }
        self.draw_body_particles(t);
        self.draw_header(t);
        self.sync_settings();
        self.draw_tabs();

        match self.phase {
            Phase::Home if self.tab == 1 => self.draw_theme_tab(),
            Phase::Home if self.tab == 2 => self.draw_controls_tab(),
            Phase::Home if self.tab == 3 => self.draw_news_tab(),
            Phase::Home => self.draw_home(t),
            Phase::Working(job, started) => self.draw_working(job, started, t),
            Phase::Done(job, ok) => self.draw_done(job, ok, t),
        }
        self.draw_footer();

        // bordo della finestra
        self.canvas
            .stroke_rounded_rect(0, 0, W, H, 0.0, 0.0, 0.0, 0.0, 1.5, Rgba::new(accent.r, accent.g, accent.b, 200));

        let hdr: Vec<[i32; 4]> = self
            .hits
            .iter()
            .filter(|(_, r)| r[1] < HEADER_H)
            .map(|(_, r)| *r)
            .collect();
        NO_DRAG.with(|n| *n.borrow_mut() = hdr);
    }

    fn draw_body_particles(&mut self, t: f32) {
        let theme = self.theme();
        let (accent, glow, tfx) = (theme.accent, theme.glow, theme.fx);
        let (x0, y0, w, h) = (6.0, (HEADER_H + 6) as f32, (W - 12) as f32, (H - HEADER_H - 40) as f32);
        for i in 0..fx::banner_count(tfx) {
            let p = fx::banner_particle(tfx, i + 900, t * 0.8);
            let a = (p.a.clamp(0.0, 1.0) * 90.0) as u8;
            if a < 4 {
                continue;
            }
            let c = if p.alt { glow } else { accent };
            let px = x0 + p.x.clamp(0.0, 1.0) * w;
            let py = y0 + p.y.clamp(0.0, 1.0) * h;
            let r = if p.shape == fx::PShape::Streak { (p.streak * h / 12.0).max(0.4) } else { (p.r * 1.2).clamp(0.5, 6.0) };
            self.canvas
                .draw_particle_shape(px, py, r, p.rot, p.shape, Rgba::new(c.r, c.g, c.b, a), Rgba::new(glow.r, glow.g, glow.b, a));
        }
    }

    fn draw_header(&mut self, t: f32) {
        let theme = self.theme();
        let (accent, glow, tfx) = (theme.accent, theme.glow, theme.fx);
        let (x, y, w, h) = (0, 0, W, HEADER_H);
        let now = Instant::now();
        let tint = tfx.tints_banner();
        let tint_lo = Rgba::new(
            lerp_u8(theme.titlebox.r, accent.r, 0.10),
            lerp_u8(theme.titlebox.g, accent.g, 0.10),
            lerp_u8(theme.titlebox.b, accent.b, 0.10),
            255,
        );
        let tint_mid = Rgba::new((f32::from(accent.r) * 0.78) as u8, (f32::from(accent.g) * 0.78) as u8, (f32::from(accent.b) * 0.78) as u8, 255);

        // banner animato + tinta del tema
        {
            let Self { banner, canvas, .. } = self;
            if let Some(anim) = banner.as_mut() {
                let (aw, ah) = (anim.width(), anim.height());
                if let Some(px) = anim.frame(now, true) {
                    canvas.blit_argb_top_rounded_cover(x, y, w, h, 0.0, aw, ah, px);
                }
            }
        }
        if tint {
            self.canvas.tint_rect(x, y, w, h, tint_lo, tint_mid, glow, crate::kirito_style::BANNER_TINT);
        }
        // velo e sfumatura in basso
        for i in 0..w {
            let k = (i as f32 / w as f32 - 0.5).abs() * 2.0;
            let a = (crate::kirito_style::VEIL_ALPHA * (1.0 - 0.45 * k * k)) as u8;
            self.canvas.fill_rect(x + i, y, 1, h, Rgba::new(8, 6, 16, a));
        }
        let fade_h = h / 2;
        for j in 0..fade_h {
            let k = j as f32 / fade_h as f32;
            let a = (200.0 * k * k) as u8;
            if a > 0 {
                self.canvas.fill_rect(x, y + h - fade_h + j, w, 1, Rgba::new(6, 4, 12, a));
            }
        }
        // particelle del tema nel banner
        for i in 0..fx::banner_count(tfx) {
            let p = fx::banner_particle(tfx, i, t);
            let a = (p.a.clamp(0.0, 1.0) * 255.0) as u8;
            if a < 4 {
                continue;
            }
            let c = if p.alt { glow } else { accent };
            let px = 4.0 + p.x.clamp(0.0, 1.0) * (w - 8) as f32;
            let py = 4.0 + p.y.clamp(0.0, 1.0) * (h - 8) as f32;
            let r = if p.shape == fx::PShape::Streak { (p.streak * h as f32 / 10.0).max(0.3) } else { p.r.clamp(0.4, 6.0) };
            self.canvas
                .draw_particle_shape(px, py, r, p.rot, p.shape, Rgba::new(c.r, c.g, c.b, a), Rgba::new(glow.r, glow.g, glow.b, a));
        }

        // logo animato a sinistra, ricolorato
        let logo_sz = 112;
        let (lx, ly) = (30, (h - logo_sz) / 2 - 6);
        let breathe = 0.5 + 0.5 * (t * crate::kirito_style::LOGO_GLOW_SPEED).sin();
        for k in 0..6 {
            let kr = logo_sz as f32 * (0.58 + 0.05 * breathe) * (1.0 - k as f32 * 0.13);
            let ka = (crate::kirito_style::LOGO_GLOW_ALPHA + crate::kirito_style::LOGO_GLOW_PULSE * breathe) as u8;
            self.canvas
                .fill_circle((lx + logo_sz / 2) as f32, (ly + logo_sz / 2) as f32, kr, Rgba::new(accent.r, accent.g, accent.b, ka));
        }
        {
            let Self { logo, logo_tint, canvas, .. } = self;
            if let Some(anim) = logo.as_mut() {
                let (aw, ah) = (anim.width(), anim.height());
                if let Some(px) = anim.frame(now, true) {
                    let src: &[u32] = if tint {
                        logo_tint.clear();
                        logo_tint.extend(px.iter().map(|&p| {
                            let a = p & 0xFF00_0000;
                            if a == 0 {
                                return 0;
                            }
                            let (r8, g8, b8) = fx::tint_rgb(
                                ((p >> 16) & 0xFF) as u8,
                                ((p >> 8) & 0xFF) as u8,
                                (p & 0xFF) as u8,
                                tint_lo,
                                accent,
                                glow,
                                0.85,
                            );
                            a | (u32::from(r8) << 16) | (u32::from(g8) << 8) | u32::from(b8)
                        }));
                        logo_tint
                    } else {
                        px
                    };
                    canvas.blit_argb_top_rounded_cover(lx, ly, logo_sz, logo_sz, 0.0, aw, ah, src);
                }
            }
        }

        // scritta KIRITO al centro
        let aspect = fx::wordmark_aspect();
        let wm_h = 92;
        let wm_w = (wm_h as f32 * aspect) as i32;
        let wm_x = (W - wm_w) / 2 + 30;
        let wm_y = 16;
        let (ppx, ppy, _, pph) = self.canvas.phys_rect(wm_x, wm_y, wm_w, wm_h);
        let colors = fx::WordmarkColors {
            top: Rgba::new(lerp_u8(glow.r, 255, 0.55), lerp_u8(glow.g, 255, 0.55), lerp_u8(glow.b, 255, 0.55), 255),
            bottom: Rgba::new(lerp_u8(accent.r, glow.r, 0.15), lerp_u8(accent.g, glow.g, 0.15), lerp_u8(accent.b, glow.b, 0.15), 255),
            blade: Rgba::new(lerp_u8(glow.r, 255, 0.3), lerp_u8(glow.g, 255, 0.3), lerp_u8(glow.b, 255, 0.3), 255),
            outline: Rgba::new(tint_lo.r / 2, tint_lo.g / 2, tint_lo.b / 2, 240),
            glow: Rgba::new(accent.r, accent.g, accent.b, 215),
        };
        let key = pph.max(8) as usize;
        if self.wordmark.as_ref().is_none_or(|(k, c, _)| *k != key || *c != colors) {
            self.wordmark = Some((key, colors, fx::build_wordmark(key, colors)));
        }
        if let Some((_, _, wm)) = self.wordmark.as_ref() {
            self.canvas.blit_straight_phys(ppx, ppy, wm.w, wm.h, &wm.px, None, 1.0, (0, usize::MAX));
        }
        // sottotitolo
        let sub = "TRAINER  INSTALLER";
        let (sw, sh) = self.text.measure(sub, MenuFont::Caps, 15, true);
        let sx = wm_x + (wm_w - sw) / 2;
        let sy = wm_y + wm_h + 10;
        let line_c = Rgba::new(accent.r, accent.g, accent.b, 190);
        self.canvas.fill_rect(sx - 54, sy + sh / 2, 40, 1, line_c);
        self.canvas.fill_rect(sx + sw + 14, sy + sh / 2, 40, 1, line_c);
        let sub_c = Rgba::new(lerp_u8(accent.r, 255, 0.6), lerp_u8(accent.g, 255, 0.6), lerp_u8(accent.b, 255, 0.6), 245);
        self.text
            .draw(&mut self.canvas, sub, sx, sy, MenuFont::Caps, 15, true, sub_c, Some((Rgba::new(6, 4, 14, 200), 1)));

        // riga d'accento con riflesso che scorre
        self.canvas.fill_rect(0, h - 2, W, 2, Rgba::new(accent.r, accent.g, accent.b, 230));
        let shine_x = ((t * 0.35).fract() * (W + 300) as f32) as i32 - 150;
        self.canvas.fill_horizontal_gradient_rect(shine_x - 120, h - 2, 120, 2, 120, Rgba::new(255, 255, 255, 0), glow, 255);
        self.canvas.fill_horizontal_gradient_rect(shine_x, h - 2, 120, 2, 120, glow, Rgba::new(255, 255, 255, 0), 255);

        // tasti finestra
        let (bx_min, bx_close, by, bs) = (W - 76, W - 40, 10, 30);
        for (b, bx) in [(Btn::Minimize, bx_min), (Btn::Close, bx_close)] {
            let hov = self.hover == Some(b);
            let c = if !hov { Rgba::new(0, 0, 0, 90) } else if b == Btn::Close { Rgba::new(210, 40, 60, 220) } else { Rgba::new(255, 255, 255, 50) };
            self.canvas.fill_rounded_rect(bx, by, bs, bs, 8.0, c);
            let ic = Rgba::new(235, 235, 245, if hov { 255 } else { 200 });
            let (cx, cy) = ((bx + bs / 2) as f32, (by + bs / 2) as f32);
            if b == Btn::Close {
                self.canvas.draw_line(cx - 6.0, cy - 6.0, cx + 6.0, cy + 6.0, 1.8, ic);
                self.canvas.draw_line(cx - 6.0, cy + 6.0, cx + 6.0, cy - 6.0, 1.8, ic);
            } else {
                self.canvas.draw_line(cx - 6.0, cy, cx + 6.0, cy, 1.8, ic);
            }
            self.hits.push((b, [bx, by, bs, bs]));
        }
        let ver = format!("v{VERSION}");
        let (vw, _) = self.text.measure(&ver, MenuFont::Caps, 12, true);
        self.text.draw(&mut self.canvas, &ver, W - vw - 18, h - 26, MenuFont::Caps, 12, true, Rgba::new(220, 220, 235, 150), None);
    }

    /// Tasto arrotondato con bagliore al passaggio del mouse.
    fn button(&mut self, b: Btn, x: i32, y: i32, w: i32, h: i32, label: &str, primary: bool, enabled: bool) {
        let theme = self.theme();
        let (accent, glow) = (theme.accent, theme.glow);
        let hov = enabled && self.hover == Some(b);
        let down = hov && self.pressed == Some(b);
        let r = 10.0;
        if primary && enabled {
            let pulse = 0.5 + 0.5 * (self.t0.elapsed().as_secs_f32() * 2.2).sin();
            self.canvas.glow_rounded_border(x, y, w, h, r, if hov { 16.0 } else { 10.0 + 4.0 * pulse }, glow, if hov { 0.55 } else { 0.32 });
            let c = if down { Rgba::new((f32::from(accent.r) * 0.8) as u8, (f32::from(accent.g) * 0.8) as u8, (f32::from(accent.b) * 0.8) as u8, 255) } else { accent };
            self.canvas.fill_rounded_rect(x, y, w, h, r, c);
            self.canvas.fill_rounded_rect_corners(x + 1, y + 1, w - 2, h / 2, r, r, 0.0, 0.0, Rgba::new(255, 255, 255, if hov { 46 } else { 30 }));
        } else {
            let fill_a = if !enabled { 18 } else if hov { 60 } else { 34 };
            self.canvas.fill_rounded_rect(x, y, w, h, r, Rgba::new(accent.r, accent.g, accent.b, fill_a));
            let edge_a = if !enabled { 60 } else if hov { 230 } else { 150 };
            self.canvas.stroke_rounded_rect(x, y, w, h, r, r, r, r, 1.3, Rgba::new(accent.r, accent.g, accent.b, edge_a));
        }
        let txt = if primary && enabled {
            theme.selectedtext
        } else if enabled {
            Rgba::new(lerp_u8(accent.r, 255, 0.75), lerp_u8(accent.g, 255, 0.75), lerp_u8(accent.b, 255, 0.75), 255)
        } else {
            Rgba::new(150, 150, 165, 140)
        };
        let px = if primary { 18 } else { 15 };
        let (tw, th) = self.text.measure(label, MenuFont::Caps, px, true);
        let oy = i32::from(down);
        self.text.draw(&mut self.canvas, label, x + (w - tw) / 2, y + (h - th) / 2 + oy, MenuFont::Caps, px, true, txt, None);
        if enabled {
            self.hits.push((b, [x, y, w, h]));
        }
    }

    fn draw_home(&mut self, t: f32) {
        let theme = self.theme();
        let accent = theme.accent;
        let mx = 44;
        let label_c = Rgba::new(lerp_u8(accent.r, 255, 0.35), lerp_u8(accent.g, 255, 0.35), lerp_u8(accent.b, 255, 0.35), 255);

        let t_ = tr();
        self.text.draw(&mut self.canvas, t_.label, mx, TOP + 28, MenuFont::Caps, 15, true, label_c, None);
        let (lw_, _) = self.text.measure(t_.label, MenuFont::Caps, 15, true);
        self.text.draw(&mut self.canvas, t_.label_hint, mx + lw_ + 10, TOP + 29, MenuFont::Arial, 14, false, Rgba::new(150, 152, 172, 210), None);
        // campo con il percorso scelto
        let (fx0, fy, fw, fh) = (mx, TOP + 56, W - mx * 2 - 170, 50);
        self.canvas.fill_rounded_rect(fx0, fy, fw, fh, 10.0, Rgba::new(0, 0, 0, 110));
        self.canvas
            .stroke_rounded_rect(fx0, fy, fw, fh, 10.0, 10.0, 10.0, 10.0, 1.2, Rgba::new(accent.r, accent.g, accent.b, 120));
        // icona cartella
        let (ix, iy) = (fx0 + 16, fy + 15);
        self.canvas.fill_rounded_rect(ix, iy + 3, 26, 17, 3.0, Rgba::new(accent.r, accent.g, accent.b, 200));
        self.canvas.fill_rounded_rect(ix, iy, 11, 6, 2.0, Rgba::new(accent.r, accent.g, accent.b, 200));
        let (path_txt, path_c) = match &self.game_dir {
            Some(d) => (d.display().to_string(), Rgba::new(236, 238, 248, 255)),
            None => (t_.field_empty.to_owned(), Rgba::new(160, 160, 178, 230)),
        };
        let fit = fit_text_ellipsis(&mut self.text, &path_txt, MenuFont::Arial, 17, false, fw - 70);
        let (_, th) = self.text.measure(&fit, MenuFont::Arial, 17, false);
        self.text.draw(&mut self.canvas, &fit, fx0 + 56, fy + (fh - th) / 2, MenuFont::Arial, 17, false, path_c, None);
        self.button(Btn::Browse, fx0 + fw + 14, fy, 156, fh, tr().browse, false, true);

        // stato della cartella scelta
        let (status, sc) = match &self.game_dir {
            None => (t_.st_none.to_owned(), Rgba::new(170, 170, 188, 220)),
            Some(d) if update_available(d) => (
                t_.st_update
                    .replace("{old}", &installed_version(d).map_or_else(|| "pre-1.0".to_owned(), |v| format!("v{v}")))
                    .replace("{new}", &format!("v{VERSION}")),
                Rgba::new(255, 210, 110, 245),
            ),
            Some(d) if kirito_stuff_dir(d).is_dir() => (
                t_.st_installed.to_owned(),
                Rgba::new(120, 230, 160, 240),
            ),
            Some(d) if !has_exe(d) => (
                t_.st_noexe.to_owned(),
                Rgba::new(255, 200, 90, 240),
            ),
            Some(_) => (t_.st_ready.to_owned(), Rgba::new(200, 205, 225, 230)),
        };
        self.text.draw(&mut self.canvas, &status, mx + 2, fy + fh + 14, MenuFont::Arial, 15, false, sc, None);

        // riga informativa
        let info = t_.info;
        self.text.draw(&mut self.canvas, info, mx + 2, fy + fh + 40, MenuFont::Arial, 14, false, Rgba::new(150, 152, 172, 200), None);

        // versione nuova trovata online
        if let Some((v, _)) = NEW_VERSION.get() {
            let (bx, byy, bw, bh) = (mx, H - 40 - 62 - 66, W - mx * 2, 50);
            self.canvas.fill_rounded_rect(bx, byy, bw, bh, 10.0, Rgba::new(accent.r, accent.g, accent.b, 46));
            self.canvas.stroke_rounded_rect(bx, byy, bw, bh, 10.0, 10.0, 10.0, 10.0, 1.2, Rgba::new(accent.r, accent.g, accent.b, 170));
            let msg = t_.new_version.replace("{new}", &format!("v{v}")).replace("{cur}", &format!("v{VERSION}"));
            let (_, mh) = self.text.measure(&msg, MenuFont::Arial, 15, true);
            self.text.draw(&mut self.canvas, &msg, bx + 18, byy + (bh - mh) / 2, MenuFont::Arial, 15, true, Rgba::new(240, 236, 255, 255), None);
            self.button(Btn::Download, bx + bw - 176, byy + 7, 168, bh - 14, t_.update, false, true);
        }

        // nota temporanea (errori di uso)
        if let Some((n, at)) = &self.note {
            if at.elapsed() < Duration::from_secs(4) {
                let n = n.clone();
                self.text.draw(&mut self.canvas, &n, mx + 2, fy + fh + 66, MenuFont::Arial, 15, true, Rgba::new(255, 130, 130, 255), None);
            } else {
                self.note = None;
            }
        }

        // tasti
        let by = H - 40 - 62;
        let ready = self.game_dir.is_some() && self.payload.is_some();
        let armed = self.uninstall_armed.is_some_and(|a| a.elapsed() < Duration::from_secs(4));
        if !armed {
            self.uninstall_armed = None;
        }
        let un_lbl = if armed { t_.uninstall_sure } else { t_.uninstall };
        self.button(Btn::Uninstall, mx, by, 300, 50, un_lbl, false, ready);
        let iw = 300;
        let inst_lbl = t_.install;
        self.button(Btn::Install, W - mx - iw, by - 4, iw, 58, inst_lbl, true, ready);
        let _ = t;

        if self.payload.is_none() {
            let msg = t_.no_data_long;
            self.text.draw(&mut self.canvas, msg, mx + 2, by - 30, MenuFont::Arial, 15, true, Rgba::new(255, 130, 130, 255), None);
        }
    }

    fn log_box(&mut self, y: i32, h: i32, lines: usize) {
        let theme = self.theme();
        let accent = theme.accent;
        let (x, w) = (60, W - 120);
        self.canvas.fill_rounded_rect(x, y, w, h, 10.0, Rgba::new(0, 0, 0, 120));
        self.canvas
            .stroke_rounded_rect(x, y, w, h, 10.0, 10.0, 10.0, 10.0, 1.0, Rgba::new(accent.r, accent.g, accent.b, 90));
        let log: Vec<String> = {
            let g = self.job.lock().unwrap_or_else(|e| e.into_inner());
            g.log.iter().rev().take(lines).rev().cloned().collect()
        };
        for (i, l) in log.iter().enumerate() {
            let fit = fit_text_ellipsis(&mut self.text, l, MenuFont::Arial, 14, false, w - 32);
            self.text
                .draw(&mut self.canvas, &fit, x + 16, y + 10 + i as i32 * 19, MenuFont::Arial, 14, false, Rgba::new(190, 194, 212, 220), None);
        }
    }

    fn draw_working(&mut self, job: Job, started: Instant, t: f32) {
        let theme = self.theme();
        let (accent, glow) = (theme.accent, theme.glow);
        let title = job.working_title();
        let (tw, _) = self.text.measure(title, MenuFont::Caps, 24, true);
        self.text.draw(&mut self.canvas, title, (W - tw) / 2, TOP + 30, MenuFont::Caps, 24, true, Rgba::new(245, 245, 252, 255), None);
        if let Some(d) = &self.game_dir {
            let s = fit_text_ellipsis(&mut self.text, &d.display().to_string(), MenuFont::Arial, 15, false, W - 160);
            let (sw, _) = self.text.measure(&s, MenuFont::Arial, 15, false);
            self.text.draw(&mut self.canvas, &s, (W - sw) / 2, TOP + 66, MenuFont::Arial, 15, false, Rgba::new(170, 172, 192, 230), None);
        }
        // barra che scorre (lama di luce)
        let (bx, by, bw, bh) = (90, TOP + 100, W - 180, 10);
        self.canvas.fill_rounded_rect(bx, by, bw, bh, 5.0, Rgba::new(255, 255, 255, 22));
        let el = started.elapsed().as_secs_f32();
        let seg = 220;
        let pos = (((el * 0.7).fract() * (bw + seg) as f32) as i32 - seg).clamp(-seg, bw);
        let (s0, s1) = (pos.max(0), (pos + seg).min(bw));
        if s1 > s0 {
            self.canvas.glow_rounded_border(bx + s0, by, s1 - s0, bh, 5.0, 10.0, glow, 0.45);
            self.canvas.fill_rounded_rect(bx + s0, by, s1 - s0, bh, 5.0, accent);
            self.canvas.fill_rounded_rect(bx + s0, by + 1, s1 - s0, bh / 2 - 1, 4.0, Rgba::new(255, 255, 255, 60));
        }
        // scintille sulla punta
        let tip = (bx + s1) as f32;
        for k in 0..6 {
            let a = (t * 9.0 + k as f32 * 1.7).sin().abs();
            self.canvas.glow_dot(tip - k as f32 * 9.0, by as f32 + 5.0 + (k as f32 * 2.3 + t * 6.0).sin() * 6.0, 2.0 + a, Rgba::new(glow.r, glow.g, glow.b, (200.0 * a) as u8));
        }
        self.log_box(TOP + 136, 160, 7);
    }

    fn draw_done(&mut self, job: Job, ok: bool, t: f32) {
        let theme = self.theme();
        let (accent, glow) = (theme.accent, theme.glow);
        let col = if ok { accent } else { Rgba::new(230, 70, 90, 255) };
        // medaglione con spunta / croce
        let (cx, cy, r) = ((W / 2) as f32, (TOP + 62) as f32, 34.0);
        let pulse = 0.5 + 0.5 * (t * 2.0).sin();
        for k in 0..5 {
            self.canvas
                .fill_circle(cx, cy, r + 6.0 + k as f32 * 4.0 + pulse * 2.0, Rgba::new(col.r, col.g, col.b, (26 - k * 4) as u8));
        }
        self.canvas.fill_circle(cx, cy, r, col);
        let ic = if ok { theme.selectedtext } else { Rgba::new(255, 255, 255, 255) };
        if ok {
            self.canvas.draw_line(cx - 14.0, cy + 1.0, cx - 4.0, cy + 11.0, 4.0, ic);
            self.canvas.draw_line(cx - 4.0, cy + 11.0, cx + 15.0, cy - 10.0, 4.0, ic);
        } else {
            self.canvas.draw_line(cx - 11.0, cy - 11.0, cx + 11.0, cy + 11.0, 4.0, ic);
            self.canvas.draw_line(cx - 11.0, cy + 11.0, cx + 11.0, cy - 11.0, 4.0, ic);
        }
        let title = job.done_title(ok);
        let (tw, _) = self.text.measure(title, MenuFont::Caps, 26, true);
        self.text.draw(&mut self.canvas, title, (W - tw) / 2, TOP + 108, MenuFont::Caps, 26, true, Rgba::new(248, 248, 255, 255), Some((Rgba::new(col.r / 3, col.g / 3, col.b / 3, 200), 1)));
        let msg = match (job, ok) {
            (Job::Install | Job::Update, true) => tr().sub_install.to_owned(),
            (Job::Uninstall, true) => tr().sub_uninstall.to_owned(),
            _ => {
                let g = self.job.lock().unwrap_or_else(|e| e.into_inner());
                g.errors
                    .iter()
                    .rev()
                    .find(|l| !l.starts_with("At ") && !l.starts_with('+') && !l.contains("CategoryInfo") && !l.contains("FullyQualifiedErrorId"))
                    .cloned()
                    .unwrap_or_else(|| tr().see_details.to_owned())
            }
        };
        let lines = wrap_text_max_lines(&mut self.text, &msg, MenuFont::Arial, 16, W - 160, 2);
        for (i, l) in lines.iter().enumerate() {
            let (lw, _) = self.text.measure(l, MenuFont::Arial, 16, false);
            let c = if ok { Rgba::new(205, 208, 226, 245) } else { Rgba::new(255, 170, 175, 255) };
            self.text.draw(&mut self.canvas, l, (W - lw) / 2, TOP + 148 + i as i32 * 22, MenuFont::Arial, 16, false, c, None);
        }
        if !ok {
            self.log_box(TOP + 196, 66, 3);
        } else {
            // coriandoli del tema attorno al medaglione
            for i in 0..18u32 {
                let ang = i as f32 / 18.0 * std::f32::consts::TAU + t * 0.4;
                let rr = 60.0 + 10.0 * (t * 1.5 + i as f32).sin();
                let c = if i % 2 == 0 { glow } else { accent };
                self.canvas.glow_dot(cx + ang.cos() * rr * 1.6, cy + ang.sin() * rr * 0.62, 2.2, Rgba::new(c.r, c.g, c.b, 200));
            }
        }
        let by = H - 40 - 62;
        if ok {
            self.button(Btn::OpenFolder, 44, by, 236, 50, tr().open_folder, false, true);
            self.button(Btn::Back, W / 2 - 110, by, 220, 50, tr().back, false, true);
            self.button(Btn::Quit, W - 44 - 260, by - 4, 260, 58, tr().close, true, true);
        } else {
            self.button(Btn::Back, W - 44 - 260, by - 4, 260, 58, tr().back, true, true);
        }
    }

    /// Impostazioni del menu (`kiritoStuff\kiritoConfig.ini`) della cartella scelta, caricate al cambio cartella.
    fn sync_settings(&mut self) {
        if self.cfg_dir == self.game_dir && self.cfg.is_some() {
            return;
        }
        self.cfg_dir = self.game_dir.clone();
        let cfg = match &self.game_dir {
            Some(d) => crate::config::KiritoConfig::load(&kirito_stuff_dir(d)),
            None => crate::config::KiritoConfig::default(),
        };
        if let Some(i) = crate::config::THEMES.iter().position(|t| t.accent == cfg.accent) {
            if i != self.theme {
                self.theme = i;
                self.wordmark = None;
            }
        }
        self.cfg = Some(cfg);
        self.saved_at = None;
    }

    fn can_save(&self) -> bool {
        self.game_dir.as_deref().is_some_and(|d| kirito_stuff_dir(d).is_dir())
    }

    fn save_settings(&mut self) {
        if let (Some(cfg), Some(d)) = (&self.cfg, &self.game_dir) {
            if cfg.save(&kirito_stuff_dir(d)).is_ok() {
                self.saved_at = Some(Instant::now());
            }
        }
    }

    fn open_url(url: &str) {
        let _ = Command::new("explorer.exe").arg(url).spawn();
    }

    fn draw_tabs(&mut self) {
        let theme = self.theme();
        let accent = theme.accent;
        let y = HEADER_H;
        self.canvas.fill_rect(0, y, W, TAB_H, Rgba::new(0, 0, 0, 80));
        self.canvas.fill_rect(0, y + TAB_H - 1, W, 1, Rgba::new(accent.r, accent.g, accent.b, 70));
        let busy = !matches!(self.phase, Phase::Home);
        let t_ = tr();
        let mut x = 22;
        for (i, lbl) in [t_.tab_install, t_.tab_theme, t_.tab_controls, t_.tab_news].into_iter().enumerate() {
            let (tw, th) = self.text.measure(lbl, MenuFont::Caps, 14, true);
            let w = tw + 30;
            let active = self.tab == i;
            let hov = !busy && self.hover == Some(Btn::Tab(i));
            if active {
                self.canvas.fill_rounded_rect_corners(x, y + 6, w, TAB_H - 7, 9.0, 9.0, 0.0, 0.0, Rgba::new(accent.r, accent.g, accent.b, 40));
                self.canvas.glow_rounded_border(x + 8, y + TAB_H - 4, w - 16, 3, 1.5, 8.0, theme.glow, 0.45);
                self.canvas.fill_rounded_rect(x + 8, y + TAB_H - 4, w - 16, 3, 1.5, accent);
            } else if hov {
                self.canvas.fill_rounded_rect_corners(x, y + 6, w, TAB_H - 7, 9.0, 9.0, 0.0, 0.0, Rgba::new(255, 255, 255, 14));
            }
            let c = if active {
                Rgba::new(255, 255, 255, 255)
            } else if busy {
                Rgba::new(120, 120, 136, 160)
            } else if hov {
                Rgba::new(225, 225, 238, 255)
            } else {
                Rgba::new(165, 165, 182, 235)
            };
            self.text.draw(&mut self.canvas, lbl, x + 15, y + (TAB_H - th) / 2 + 1, MenuFont::Caps, 14, true, c, None);
            if !busy {
                self.hits.push((Btn::Tab(i), [x, y + 4, w, TAB_H - 4]));
            }
            x += w + 4;
        }
        // Discord, sito e GitHub a destra (con icona)
        let items = [(Btn::Discord, 0u8, "DISCORD"), (Btn::Site, 1, crate::kirito_style::BRAND_EYEBROW), (Btn::Github, 2, "GITHUB")];
        let widths: Vec<i32> = items.iter().map(|(_, _, l)| self.text.measure(l, MenuFont::Caps, 14, true).0 + 52).collect();
        let mut rx = W - 18 - widths.iter().sum::<i32>() - 6 * (items.len() as i32 - 1);
        for (b, icon, lbl) in items {
            let w = self.icon_button(b, rx, y + 8, TAB_H - 16, icon, lbl);
            rx += w + 6;
        }
    }

    /// Riquadro di un'impostazione (titolo + descrizione a sinistra).
    fn setting_row(&mut self, y: i32, h: i32, title: &str, desc: &str) {
        let accent = self.theme().accent;
        let (x, w) = (34, W - 68);
        self.canvas.fill_rounded_rect(x, y, w, h, 10.0, Rgba::new(255, 255, 255, 9));
        self.canvas.stroke_rounded_rect(x, y, w, h, 10.0, 10.0, 10.0, 10.0, 1.0, Rgba::new(accent.r, accent.g, accent.b, 60));
        self.text.draw(&mut self.canvas, title, x + 16, y + 9, MenuFont::Caps, 15, true, Rgba::new(240, 240, 250, 255), None);
        self.text.draw(&mut self.canvas, desc, x + 16, y + 32, MenuFont::Arial, 13, false, Rgba::new(150, 152, 172, 220), None);
    }

    /// Scelte a pulsantiera allineate a destra nella riga.
    fn segmented(&mut self, row: usize, y: i32, h: i32, opts: &[&str], sel: usize) {
        let theme = self.theme();
        let accent = theme.accent;
        let ws: Vec<i32> = opts.iter().map(|o| (self.text.measure(o, MenuFont::Caps, 13, true).0 + 22).max(48)).collect();
        let total: i32 = ws.iter().sum::<i32>() + 8;
        let (bh, by) = (h - 20, y + 10);
        let mut x = W - 34 - 12 - total;
        self.canvas.fill_rounded_rect(x, by, total, bh, 8.0, Rgba::new(0, 0, 0, 110));
        x += 4;
        for (i, o) in opts.iter().enumerate() {
            let w = ws[i];
            let hov = self.hover == Some(Btn::Opt(row, i));
            if i == sel {
                self.canvas.fill_rounded_rect(x, by + 4, w, bh - 8, 6.0, accent);
            } else if hov {
                self.canvas.fill_rounded_rect(x, by + 4, w, bh - 8, 6.0, Rgba::new(255, 255, 255, 22));
            }
            let c = if i == sel { theme.selectedtext } else { Rgba::new(200, 200, 215, 240) };
            let (tw, th) = self.text.measure(o, MenuFont::Caps, 13, true);
            self.text.draw(&mut self.canvas, o, x + (w - tw) / 2, by + (bh - th) / 2, MenuFont::Caps, 13, true, c, None);
            self.hits.push((Btn::Opt(row, i), [x, by + 4, w, bh - 8]));
            x += w;
        }
    }

    fn switch(&mut self, row: usize, y: i32, h: i32, on: bool) {
        let accent = self.theme().accent;
        let (sw, sh) = (50, 26);
        let (x, sy) = (W - 34 - 16 - sw, y + (h - sh) / 2);
        let bg = if on { accent } else { Rgba::new(70, 70, 84, 255) };
        self.canvas.fill_rounded_rect(x, sy, sw, sh, sh as f32 / 2.0, bg);
        let kx = if on { x + sw - sh + 3 } else { x + 3 };
        self.canvas.fill_circle((kx + (sh - 6) / 2) as f32, (sy + sh / 2) as f32, (sh - 6) as f32 / 2.0, Rgba::new(250, 250, 255, 255));
        self.hits.push((Btn::Toggle(row), [x, sy, sw, sh]));
    }

    /// Barra in fondo alle schede Tema e Comandi: messaggio + SALVA.
    fn save_bar(&mut self, hint: &str) {
        let t_ = tr();
        let by = H - 40 - 56;
        let ok = self.can_save();
        let (msg, c) = if self.saved_at.is_some_and(|t| t.elapsed() < Duration::from_secs(4)) {
            (t_.saved, Rgba::new(120, 230, 160, 245))
        } else if !ok {
            (t_.need_install, Rgba::new(255, 200, 90, 235))
        } else {
            (hint, Rgba::new(150, 152, 172, 220))
        };
        self.text.draw(&mut self.canvas, msg, 36, by + 17, MenuFont::Arial, 14, false, c, None);
        self.button(Btn::Save, W - 34 - 260, by, 260, 50, t_.save, true, ok);
    }

    fn draw_theme_tab(&mut self) {
        let n = crate::config::THEMES.len();
        let cols = 4;
        let (gx, gy, gap) = (34, TOP + 18, 12);
        let cw = (W - 68 - gap * (cols as i32 - 1)) / cols as i32;
        let ch = 62;
        for i in 0..n {
            let th = &crate::config::THEMES[i];
            let (cx, cy) = (gx + (i % cols) as i32 * (cw + gap), gy + (i / cols) as i32 * (ch + gap));
            let sel = i == self.theme;
            let hov = self.hover == Some(Btn::Theme(i));
            if sel {
                self.canvas.glow_rounded_border(cx, cy, cw, ch, 10.0, 12.0, th.glow, 0.5);
            }
            self.canvas.fill_rounded_rect(cx, cy, cw, ch, 10.0, Rgba::new(th.bg.r / 2, th.bg.g / 2, th.bg.b / 2, 235));
            // striscia di colore del tema
            for k in 0..44 {
                let t = k as f32 / 43.0;
                let c = Rgba::new(lerp_u8(th.accent.r, th.glow.r, t), lerp_u8(th.accent.g, th.glow.g, t), lerp_u8(th.accent.b, th.glow.b, t), 255);
                self.canvas.fill_rect(cx + 12 + k, cy + 12, 1, ch - 24, c);
            }
            let edge = if sel { Rgba::new(th.glow.r, th.glow.g, th.glow.b, 255) } else { Rgba::new(th.accent.r, th.accent.g, th.accent.b, if hov { 200 } else { 90 }) };
            self.canvas.stroke_rounded_rect(cx, cy, cw, ch, 10.0, 10.0, 10.0, 10.0, if sel { 2.0 } else { 1.2 }, edge);
            let name = fit_text_ellipsis(&mut self.text, th.name, MenuFont::Caps, 14, true, cw - 76);
            let (_, nh) = self.text.measure(&name, MenuFont::Caps, 14, true);
            self.text.draw(&mut self.canvas, &name, cx + 66, cy + (ch - nh) / 2, MenuFont::Caps, 14, true, Rgba::new(240, 240, 250, 255), None);
            self.hits.push((Btn::Theme(i), [cx, cy, cw, ch]));
        }
        self.save_bar(tr().theme_hint);
    }

    fn draw_controls_tab(&mut self) {
        let t_ = tr();
        let Some(cfg) = self.cfg.clone() else {
            return;
        };
        let (rh, gap) = (56, 9);
        let mut y = TOP + 16;
        self.setting_row(y, rh, t_.k_open, t_.k_open_d);
        let names: Vec<&str> = OPEN_KEY_OPTS.iter().map(|(n, _)| *n).collect();
        let sel = OPEN_KEY_OPTS.iter().position(|(_, v)| *v == cfg.open_key_vk).unwrap_or(0);
        self.segmented(0, y, rh, &names, sel);
        y += rh + gap;
        self.setting_row(y, rh, t_.k_freecam, t_.k_freecam_d);
        let names: Vec<&str> = FREECAM_KEY_OPTS.iter().map(|(n, _)| if n.is_empty() { t_.none_key } else { *n }).collect();
        let sel = FREECAM_KEY_OPTS.iter().position(|(_, v)| *v == cfg.detached_cam_hotkey_vk).unwrap_or(0);
        self.segmented(1, y, rh, &names, sel);
        y += rh + gap;
        self.setting_row(y, rh, t_.k_font, t_.k_font_d);
        let names: Vec<&str> = KIRITO_FONT_FAMILIES.iter().map(|f| f.name).collect();
        self.segmented(2, y, rh, &names, usize::from(cfg.kirito_font).min(names.len() - 1));
        y += rh + gap;
        self.setting_row(y, rh, t_.k_anim, t_.k_anim_d);
        self.switch(3, y, rh, cfg.animated_banner);
        self.save_bar("");
    }

    fn draw_news_tab(&mut self) {
        let accent = self.theme().accent;
        let (x, w, ch, gap) = (34, W - 68, 56, 8);
        let mut y = TOP + 16;
        for (ver, kind, date, txt) in CHANGELOG {
            if y + ch > H - 44 {
                break;
            }
            self.canvas.fill_rounded_rect(x, y, w, ch, 10.0, Rgba::new(255, 255, 255, 9));
            self.canvas.stroke_rounded_rect(x, y, w, ch, 10.0, 10.0, 10.0, 10.0, 1.0, Rgba::new(accent.r, accent.g, accent.b, 55));
            let bc = match *kind {
                "FIX" => Rgba::new(70, 200, 120, 255),
                "REMOVED" => Rgba::new(235, 80, 90, 255),
                "CHANGED" => Rgba::new(240, 170, 60, 255),
                _ => accent,
            };
            let (bw, bh) = (self.text.measure(kind, MenuFont::Caps, 11, true).0 + 16, 20);
            self.canvas.fill_rounded_rect(x + 14, y + 8, bw, bh, 6.0, Rgba::new(bc.r, bc.g, bc.b, 60));
            self.canvas.stroke_rounded_rect(x + 14, y + 8, bw, bh, 6.0, 6.0, 6.0, 6.0, 1.0, Rgba::new(bc.r, bc.g, bc.b, 200));
            let (_, kh) = self.text.measure(kind, MenuFont::Caps, 11, true);
            self.text.draw(&mut self.canvas, kind, x + 22, y + 8 + (bh - kh) / 2, MenuFont::Caps, 11, true, Rgba::new(lerp_u8(bc.r, 255, 0.4), lerp_u8(bc.g, 255, 0.4), lerp_u8(bc.b, 255, 0.4), 255), None);
            self.text.draw(&mut self.canvas, &format!("v{ver}"), x + 24 + bw, y + 8, MenuFont::Caps, 15, true, Rgba::new(240, 240, 250, 255), None);
            let (dw, _) = self.text.measure(date, MenuFont::Arial, 13, false);
            self.text.draw(&mut self.canvas, date, x + w - 16 - dw, y + 10, MenuFont::Arial, 13, false, Rgba::new(140, 142, 160, 220), None);
            let fit = fit_text_ellipsis(&mut self.text, txt, MenuFont::Arial, 14, false, w - 30);
            self.text.draw(&mut self.canvas, &fit, x + 14, y + 32, MenuFont::Arial, 14, false, Rgba::new(205, 207, 222, 240), None);
            y += ch + gap;
        }
    }

    /// Tasto con icona disegnata + testo (Discord, sito, GitHub).
    fn icon_button(&mut self, b: Btn, x: i32, y: i32, h: i32, icon: u8, label: &str) -> i32 {
        let (tw, th) = self.text.measure(label, MenuFont::Caps, 14, true);
        let w = tw + 30 + 22;
        self.button(b, x, y, w, h, "", false, true);
        let hov = self.hover == Some(b);
        let accent = self.theme().accent;
        let c = if hov { Rgba::new(255, 255, 255, 255) } else { Rgba::new(lerp_u8(accent.r, 255, 0.75), lerp_u8(accent.g, 255, 0.75), lerp_u8(accent.b, 255, 0.75), 255) };
        let bg = Rgba::new(lerp_u8(18, accent.r, 0.2), lerp_u8(14, accent.g, 0.2), lerp_u8(26, accent.b, 0.2), 255);
        let (cx, cy) = ((x + 22) as f32, (y + h / 2) as f32);
        match icon {
            0 => draw_icon_discord(&mut self.canvas, cx, cy, 9.0, c, bg),
            1 => draw_icon_globe(&mut self.canvas, cx, cy, 8.0, c),
            _ => draw_icon_github(&mut self.canvas, cx, cy, 9.0, c, bg),
        }
        self.text.draw(&mut self.canvas, label, x + 38, y + (h - th) / 2, MenuFont::Caps, 14, true, c, None);
        w
    }

    fn draw_footer(&mut self) {
        let theme = self.theme();
        let accent = theme.accent;
        let fy = H - 34;
        self.canvas.fill_rect(0, fy, W, 34, Rgba::new(0, 0, 0, 90));
        self.canvas.fill_rect(0, fy, W, 1, Rgba::new(accent.r, accent.g, accent.b, 80));
        let c = Rgba::new(lerp_u8(accent.r, 255, 0.5), lerp_u8(accent.g, 255, 0.5), lerp_u8(accent.b, 255, 0.5), 200);
        self.text.draw(&mut self.canvas, crate::kirito_style::BRAND_EYEBROW, 18, fy + 10, MenuFont::Caps, 12, true, c, None);
        // a destra: stato dell'installazione + versione
        let status = match &self.game_dir {
            Some(d) if kirito_stuff_dir(d).is_dir() => installed_version(d).map_or_else(|| "KIRITO".to_owned(), |v| format!("KIRITO v{v}")),
            _ => String::new(),
        };
        let ver = format!("INSTALLER v{VERSION}");
        let (vw, _) = self.text.measure(&ver, MenuFont::Caps, 12, true);
        self.text.draw(&mut self.canvas, &ver, W - 18 - vw, fy + 10, MenuFont::Caps, 12, true, c, None);
        if !status.is_empty() {
            let (sw, _) = self.text.measure(&status, MenuFont::Caps, 12, true);
            let sx = W - 18 - vw - 28 - sw;
            self.canvas.fill_circle((sx - 10) as f32, (fy + 17) as f32, 4.0, Rgba::new(110, 225, 150, 255));
            self.text.draw(&mut self.canvas, &status, sx, fy + 10, MenuFont::Caps, 12, true, c, None);
        }
    }

    /// Copia la zona della finestra (fisica) in un buffer opaco BGRA.
    fn frame(&self) -> (usize, usize, Vec<u32>) {
        let w = (self.canvas.sx(W) as usize).min(self.canvas.phys_w);
        let h = (self.canvas.sx(H) as usize).min(self.canvas.phys_h);
        let mut out = Vec::with_capacity(w * h);
        for y in 0..h {
            let row = &self.canvas.pixels[y * self.canvas.phys_w..y * self.canvas.phys_w + w];
            out.extend(row.iter().map(|p| p | 0xFF00_0000));
        }
        (w, h, out)
    }
}

/// Finestra di scelta cartella di Windows (quella moderna di Esplora file).
fn pick_folder(hwnd: windows::Win32::Foundation::HWND, title: &str) -> Option<PathBuf> {
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
    use windows::Win32::UI::Shell::{FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH};
    unsafe {
        let dlg: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let opts = dlg.GetOptions().ok()?;
        dlg.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        let t: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        let _ = dlg.SetTitle(windows::core::PCWSTR(t.as_ptr()));
        dlg.Show(Some(hwnd)).ok()?;
        let item = dlg.GetResult().ok()?;
        let p = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}

/// Apre la finestra dell'installer e resta nel ciclo finche' non viene chiusa.
pub fn run() {
    start_update_check();
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, DIB_RGB_COLORS, EndPaint, InvalidateRect, PAINTSTRUCT,
        SetDIBitsToDevice, ScreenToClient,
    };
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetSystemMetrics, HTCAPTION, HTCLIENT, IDC_ARROW, IDC_HAND,
        LoadCursorW, MSG, PM_REMOVE, PeekMessageW, PostQuitMessage, RegisterClassW, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW,
        SetCursor, ShowWindow, TranslateMessage, WM_DESTROY, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCHITTEST,
        LoadIconW, WM_PAINT, WM_QUIT, WM_SETCURSOR, WNDCLASSW, WS_EX_APPWINDOW, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU,
    };
    use windows::core::PCWSTR;

    thread_local! {
        static FRAME: RefCell<(usize, usize, Vec<u32>)> = const { RefCell::new((0, 0, Vec::new())) };
    }

    fn logical(lparam: LPARAM) -> (i32, i32) {
        let x = (lparam.0 & 0xFFFF) as u16 as i16 as i32;
        let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
        let s = SCALE.with(Cell::get);
        ((x as f32 / s) as i32, (y as f32 / s) as i32)
    }

    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match msg {
            WM_DESTROY => {
                unsafe { PostQuitMessage(0) };
                LRESULT(0)
            }
            WM_NCHITTEST => {
                let mut pt = POINT {
                    x: (lparam.0 & 0xFFFF) as u16 as i16 as i32,
                    y: ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32,
                };
                let _ = unsafe { ScreenToClient(hwnd, &mut pt) };
                let s = SCALE.with(Cell::get);
                let (x, y) = ((pt.x as f32 / s) as i32, (pt.y as f32 / s) as i32);
                let on_btn = NO_DRAG.with(|n| n.borrow().iter().any(|r| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]));
                if y < HEADER_H - 8 && !on_btn {
                    LRESULT(HTCAPTION as isize)
                } else {
                    LRESULT(HTCLIENT as isize)
                }
            }
            WM_SETCURSOR if (lparam.0 & 0xFFFF) as u32 == HTCLIENT => {
                let id = if HAND.with(Cell::get) { IDC_HAND } else { IDC_ARROW };
                unsafe {
                    if let Ok(c) = LoadCursorW(None, id) {
                        SetCursor(Some(c));
                    }
                }
                LRESULT(1)
            }
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
                let (x, y) = logical(lparam);
                let ev = match msg {
                    WM_MOUSEMOVE => Ev::Move(x, y),
                    WM_LBUTTONDOWN => Ev::Down(x, y),
                    _ => Ev::Up(x, y),
                };
                EVENTS.with(|e| e.borrow_mut().push(ev));
                LRESULT(0)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
                if !hdc.is_invalid() {
                    FRAME.with(|f| {
                        let f = f.borrow();
                        let (w, h, buf) = (&f.0, &f.1, &f.2);
                        if *w > 0 && buf.len() == w * h {
                            let bmi = BITMAPINFO {
                                bmiHeader: BITMAPINFOHEADER {
                                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                                    biWidth: *w as i32,
                                    biHeight: -(*h as i32),
                                    biPlanes: 1,
                                    biBitCount: 32,
                                    biCompression: BI_RGB.0,
                                    ..Default::default()
                                },
                                ..Default::default()
                            };
                            unsafe {
                                SetDIBitsToDevice(hdc, 0, 0, *w as u32, *h as u32, 0, 0, 0, *h as u32, buf.as_ptr().cast(), &bmi, DIB_RGB_COLORS);
                            }
                        }
                    });
                    let _ = unsafe { EndPaint(hwnd, &ps) };
                }
                LRESULT(0)
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    register_kirito_fonts();
    let scale = (unsafe { GetDpiForSystem() } as f32 / 96.0).clamp(1.0, 3.0);
    SCALE.with(|s| s.set(scale));
    let mut app = App::new(scale);
    let (ww, wh) = ((W as f32 * scale).round() as i32, (H as f32 * scale).round() as i32);

    let class: Vec<u16> = "KiritoInstaller\0".encode_utf16().collect();
    let title: Vec<u16> = "KIRITO Installer\0".encode_utf16().collect();
    let hwnd = unsafe {
        let hinst = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: hinst.into(),
            lpszClassName: PCWSTR(class.as_ptr()),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(Some(hinst.into()), PCWSTR(1 as *const u16)).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_APPWINDOW,
            PCWSTR(class.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
            ((sw - ww) / 2).max(0),
            ((sh - wh) / 2).max(0),
            ww,
            wh,
            None,
            None,
            Some(hinst.into()),
            None,
        ) else {
            return;
        };
        let pref = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const pref).cast(), size_of_val(&pref) as u32);
        hwnd
    };

    // primo fotogramma prima di mostrare la finestra (niente lampo bianco)
    app.render();
    FRAME.with(|f| *f.borrow_mut() = app.frame());
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
    }

    let mut msg = MSG::default();
    loop {
        let frame_start = Instant::now();
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if app.handle_events(hwnd) {
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd);
            }
            continue;
        }
        app.poll_job();
        app.render();
        FRAME.with(|f| *f.borrow_mut() = app.frame());
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None::<*const RECT>, false);
        }
        let spent = frame_start.elapsed();
        if spent < Duration::from_millis(33) {
            std::thread::sleep(Duration::from_millis(33) - spent);
        }
    }
}

/// Disegna una schermata dell'installer in un PNG (per le anteprime senza aprire la finestra).
#[cfg(test)]
pub(crate) fn snapshot(path: &Path, theme: usize, screen: u8, game_dir: Option<&str>) {
    register_kirito_fonts();
    let mut app = App::new(1.0);
    app.theme = theme;
    app.payload = Some(PathBuf::from("."));
    app.game_dir = game_dir.map(PathBuf::from);
    if std::env::var_os("KIRITO_SNAP_NO_UPDATE").is_none() {
        let _ = NEW_VERSION.set(("1.0.1".to_owned(), DOWNLOAD_PAGE.to_owned()));
    }
    match screen {
        1 => {
            app.phase = Phase::Working(Job::Install, Instant::now() - Duration::from_millis(900));
            let mut g = app.job.lock().unwrap();
            for l in [
                "Selected Mode: Kirito Menu Trainer",
                "[Build] Skipped (-SkipBuild).",
                "Staging kiritoStuff (config, fonts, sounds, languages)...",
                "Backing up existing dxgi.dll...",
                "Copying dxgi.dll into the game folder...",
            ] {
                g.log.push(l.to_owned());
            }
        }
        2 => app.phase = Phase::Done(Job::Install, true),
        3 => {
            app.phase = Phase::Done(Job::Install, false);
            let mut g = app.job.lock().unwrap();
            g.errors.push("WRONG FOLDER -- 'D:\\Giochi' is the raw game files folder, NOT your launcher / runner folder!".to_owned());
            g.log.push("Scanning folder...".to_owned());
        }
        6 => app.tab = 1,
        7 => app.tab = 2,
        8 => app.tab = 3,
        _ => {}
    }
    app.t0 = Instant::now() - Duration::from_millis(2400);
    app.render();
    let (w, h, px) = app.frame();
    let mut rgba = Vec::with_capacity(w * h * 4);
    for p in px {
        rgba.extend_from_slice(&[((p >> 16) & 0xFF) as u8, ((p >> 8) & 0xFF) as u8, (p & 0xFF) as u8, 255]);
    }
    crate::previews::write_rgba_png(path, w as u32, h as u32, &rgba).expect("png");
}


/// Esporta l'icona dell'installer (`assets/kirito/installer.ico`): K del logo su tessera
/// arrotondata viola scuro con bordo e alone del tema KIRITO Violet. Immagini PNG 256..16 px.
#[cfg(test)]
pub(crate) fn export_icon(ico: &Path, preview: &Path) {
    let mut a = crate::kirito_anim::KAnim::parse(crate::kirito_anim::LOGO_KANIM).expect("logo");
    let (lw, lh) = (a.width(), a.height());
    let logo = a.frame_at(0).expect("frame").to_vec();
    let th = &crate::config::THEMES[0];
    let acc = [f32::from(th.accent.r), f32::from(th.accent.g), f32::from(th.accent.b)];
    let glow = [f32::from(th.glow.r), f32::from(th.glow.g), f32::from(th.glow.b)];
    let sample = |u: f32, v: f32| -> [f32; 4] {
        // bilineare sul logo (alpha non premoltiplicata -> premoltiplicata)
        let x = (u * lw as f32 - 0.5).clamp(0.0, (lw - 1) as f32);
        let y = (v * lh as f32 - 0.5).clamp(0.0, (lh - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(lw - 1), (y0 + 1).min(lh - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let px = |xx: usize, yy: usize| {
            let p = logo[yy * lw + xx];
            let al = ((p >> 24) & 0xFF) as f32 / 255.0;
            [((p >> 16) & 0xFF) as f32 * al, ((p >> 8) & 0xFF) as f32 * al, (p & 0xFF) as f32 * al, al]
        };
        let (a, b, c, d) = (px(x0, y0), px(x1, y0), px(x0, y1), px(x1, y1));
        let mut o = [0.0; 4];
        for i in 0..4 {
            o[i] = (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy;
        }
        o
    };
    let sizes = [256usize, 64, 48, 32, 24, 16];
    let mut pngs: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut preview_rgba: Option<Vec<u8>> = None;
    for &s in &sizes {
        let ss = if s >= 128 { 2 } else { 4 };
        let big = s * ss;
        let bf = big as f32;
        let r = bf * 0.23;
        let bw = (bf * 0.03).max(ss as f32 * 0.9);
        let lb = bf * if s <= 24 { 0.80 } else { 0.70 };
        let l0 = (bf - lb) / 2.0;
        let mut buf = vec![[0f32; 4]; big * big];
        for y in 0..big {
            for x in 0..big {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let half = bf / 2.0;
                let qx = (fx - half).abs() - (half - r);
                let qy = (fy - half).abs() - (half - r);
                let d = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - r;
                let cov = (0.5 - d / ss as f32).clamp(0.0, 1.0);
                if cov <= 0.0 {
                    continue;
                }
                let t = fy / bf;
                let mut col = [
                    40.0 * (1.0 - t) + 10.0 * t,
                    22.0 * (1.0 - t) + 7.0 * t,
                    74.0 * (1.0 - t) + 22.0 * t,
                ];
                // alone centrale del colore del tema
                let dist = ((fx - half).hypot(fy - half * 0.96)) / (bf * 0.5);
                let k = (1.0 - dist).clamp(0.0, 1.0);
                for i in 0..3 {
                    col[i] += acc[i] * 0.45 * k * k;
                }
                // bordo luminoso
                if d > -bw {
                    let e = ((d + bw) / bw).clamp(0.0, 1.0);
                    let edge = [glow[0] * 0.6 + acc[0] * 0.4, glow[1] * 0.6 + acc[1] * 0.4, glow[2] * 0.6 + acc[2] * 0.4];
                    for i in 0..3 {
                        col[i] = col[i] * (1.0 - 0.9 * e) + edge[i] * 0.9 * e;
                    }
                }
                // K del logo
                let (u, v) = ((fx - l0) / lb, (fy - l0) / lb);
                if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
                    let p = sample(u, v);
                    for i in 0..3 {
                        col[i] = p[i] + col[i] * (1.0 - p[3]);
                    }
                }
                buf[y * big + x] = [col[0].min(255.0) * cov, col[1].min(255.0) * cov, col[2].min(255.0) * cov, cov];
            }
        }
        let mut rgba = vec![0u8; s * s * 4];
        let n = (ss * ss) as f32;
        for y in 0..s {
            for x in 0..s {
                let mut acc4 = [0f32; 4];
                for dy in 0..ss {
                    for dx in 0..ss {
                        let p = buf[(y * ss + dy) * big + x * ss + dx];
                        for i in 0..4 {
                            acc4[i] += p[i];
                        }
                    }
                }
                let al = acc4[3] / n;
                let o = (y * s + x) * 4;
                if al > 0.0 {
                    for i in 0..3 {
                        rgba[o + i] = ((acc4[i] / n) / al).round().clamp(0.0, 255.0) as u8;
                    }
                }
                rgba[o + 3] = (al * 255.0).round() as u8;
            }
        }
        let tmp = std::env::temp_dir().join(format!("kirito_icon_{s}.png"));
        crate::previews::write_rgba_png(&tmp, s as u32, s as u32, &rgba).expect("png");
        pngs.push((s, std::fs::read(&tmp).expect("read png")));
        let _ = std::fs::remove_file(&tmp);
        if s == 256 {
            preview_rgba = Some(rgba);
        }
    }
    // file .ico con immagini PNG
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 1, 0]);
    out.extend_from_slice(&(pngs.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * pngs.len();
    for (s, data) in &pngs {
        let dim = if *s >= 256 { 0u8 } else { *s as u8 };
        out.extend_from_slice(&[dim, dim, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for (_, data) in &pngs {
        out.extend_from_slice(data);
    }
    std::fs::write(ico, out).expect("write ico");
    // anteprima: 256 su sfondo chiaro e scuro
    if let Some(rgba) = preview_rgba {
        let (w, h) = (512usize, 256usize);
        let mut sheet = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let bg = if x < 256 { 240u32 } else { 32 };
                let p = &rgba[(y * 256 + x % 256) * 4..(y * 256 + x % 256) * 4 + 4];
                let al = u32::from(p[3]);
                let o = (y * w + x) * 4;
                for i in 0..3 {
                    sheet[o + i] = ((u32::from(p[i]) * al + bg * (255 - al)) / 255) as u8;
                }
                sheet[o + 3] = 255;
            }
        }
        crate::previews::write_rgba_png(preview, w as u32, h as u32, &sheet).expect("png");
    }
}

/// Icona Discord semplificata (corpo arrotondato con due "piedini" e gli occhi).
fn draw_icon_discord(cv: &mut Canvas, cx: f32, cy: f32, s: f32, c: Rgba, bg: Rgba) {
    let (x, y, w, h) = ((cx - s) as i32, (cy - s * 0.62) as i32, (s * 2.0) as i32, (s * 1.3) as i32);
    cv.fill_rounded_rect(x, y, w, h, s * 0.55, c);
    cv.fill_triangle((cx - s, cy + s * 0.2), (cx - s * 0.45, cy + s * 0.55), (cx - s * 0.75, cy + s * 0.85), c);
    cv.fill_triangle((cx + s, cy + s * 0.2), (cx + s * 0.45, cy + s * 0.55), (cx + s * 0.75, cy + s * 0.85), c);
    cv.fill_rect((cx - s * 0.35) as i32, (cy - s * 0.85) as i32, (s * 0.7) as i32, (s * 0.35) as i32, bg);
    cv.fill_circle(cx - s * 0.36, cy + s * 0.02, s * 0.2, bg);
    cv.fill_circle(cx + s * 0.36, cy + s * 0.02, s * 0.2, bg);
}

/// Icona globo (sito web).
fn draw_icon_globe(cv: &mut Canvas, cx: f32, cy: f32, r: f32, c: Rgba) {
    cv.stroke_circle(cx, cy, r, 1.5, c);
    cv.draw_line(cx - r, cy, cx + r, cy, 1.2, c);
    let k = r * 0.86;
    cv.draw_line(cx - k, cy - r * 0.5, cx + k, cy - r * 0.5, 1.1, c);
    cv.draw_line(cx - k, cy + r * 0.5, cx + k, cy + r * 0.5, 1.1, c);
    let n = 16;
    for i in 0..n {
        let a0 = std::f32::consts::PI * (i as f32 / n as f32 - 0.5);
        let a1 = std::f32::consts::PI * ((i + 1) as f32 / n as f32 - 0.5);
        let rx = r * 0.45;
        for sgn in [-1.0f32, 1.0] {
            cv.draw_line(cx + sgn * rx * a0.cos(), cy + r * a0.sin(), cx + sgn * rx * a1.cos(), cy + r * a1.sin(), 1.2, c);
        }
    }
}

/// Icona GitHub semplificata (cerchio con la sagoma del gatto).
fn draw_icon_github(cv: &mut Canvas, cx: f32, cy: f32, r: f32, c: Rgba, bg: Rgba) {
    cv.fill_circle(cx, cy, r, c);
    let hy = cy - r * 0.12;
    cv.fill_circle(cx, hy, r * 0.46, bg);
    cv.fill_triangle((cx - r * 0.46, hy - r * 0.05), (cx - r * 0.42, hy - r * 0.62), (cx - r * 0.12, hy - r * 0.38), bg);
    cv.fill_triangle((cx + r * 0.46, hy - r * 0.05), (cx + r * 0.42, hy - r * 0.62), (cx + r * 0.12, hy - r * 0.38), bg);
    cv.fill_rect((cx - r * 0.22) as i32, (hy + r * 0.2) as i32, (r * 0.44).ceil() as i32, (r * 0.75) as i32, bg);
}
