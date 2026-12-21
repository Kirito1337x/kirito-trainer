//! Kirito Trainer — Live Visual Preview PNG Cards (`kiritoStuff/Previews/{vehicles,weapons,peds,props,weathers}/*.png`).
//!
//! Decodes real external 8-bit RGB/RGBA PNGs via `postfx::load_png_backdrop` (using the
//! workspace's existing `zlib-rs` dependency) with an in-memory thumbnail cache (zero per-frame
//! disk I/O), and supports live in-game viewport snapping to save new `.png` previews directly
//! into `kiritoStuff/Previews/`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use super::postfx::{load_png_backdrop, load_png_native};

pub const PREVIEW_W: usize = 320;
pub const PREVIEW_H: usize = 180;

/// Full portrait info card logical dimensions (`320x512`, PR #10 `kiritoStuff/Cards/`).
pub const CARD_W: usize = 320;
pub const CARD_H: usize = 512;
const CARD_MAX_DECODE_DIM: usize = 2048;

/// Decoded preview artwork ready for canvas compositing.
pub enum ResolvedPreview<'a> {
    /// Full `320x512` (or native aspect) portrait info card from `kiritoStuff/Cards/`.
    PortraitCard {
        width: usize,
        height: usize,
        pixels: &'a [u32],
    },
    /// Standard `320x180` landscape preview thumbnail from `kiritoStuff/Previews/`.
    Landscape(&'a [u32]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PreviewKind {
    Vehicle,
    Weapon,
    Ped,
    Prop,
    Weather,
    /// Capi del guardaroba, indossati da Jason o Lucia.
    Clothing,
}

impl PreviewKind {
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Vehicle => "vehicles",
            Self::Weapon => "weapons",
            Self::Ped => "peds",
            Self::Prop => "props",
            Self::Weather => "weathers",
            Self::Clothing => "clothes",
        }
    }

    pub const fn header_label(self) -> &'static str {
        match self {
            Self::Vehicle => "VEHICLE PREVIEW",
            Self::Weapon => "ARMORY PREVIEW",
            Self::Ped => "PED / MODEL PREVIEW",
            Self::Prop => "SPOONER PROP PREVIEW",
            Self::Weather => "WEATHER PREVIEW",
            Self::Clothing => "CLOTHING PREVIEW",
        }
    }
}

/// Descriptor for the currently highlighted menu item's floating PNG preview card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewSpec {
    pub kind: PreviewKind,
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub exact_slug: String,
    pub hash_hex: String,
    pub category_slug: String,
}

/// Modello 3D di un capo del guardaroba, che e' anche il nome della sua foto. `None` se la foto
/// non c'e'. Piu' colori dello stesso capo condividono modello e foto.
pub fn clothes_model(item_hash: u32) -> Option<&'static str> {
    static MODELS: std::sync::OnceLock<HashMap<u32, &'static str>> = std::sync::OnceLock::new();
    MODELS
        .get_or_init(|| {
            include_str!("../data/game/clothes-models.txt")
                .lines()
                .filter(|l| !l.starts_with('#'))
                .flat_map(|l| {
                    let mut words = l.split_whitespace();
                    let model = words.next().unwrap_or_default();
                    words.filter_map(move |h| Some((u32::from_str_radix(h, 16).ok()?, model)))
                })
                .collect()
        })
        .get(&item_hash)
        .copied()
}

/// Normalizes any display name (`"Apex '95 Bison 900"`, `"Bikes & Cycles"`) into a clean
/// lowercase filesystem slug (`"apex_gtr_coupe"`).
pub fn slugify(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_us = true;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_us = false;
        } else if !prev_us {
            out.push('_');
            prev_us = true;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    out
}

/// Maps Kirito's live vehicle category label (`"Bikes & Cycles"`, `"Cars"`, `"Helicopters"`, ...)
/// + optional vehicle name hints onto the best studio preview PNG slug.
pub fn vehicle_category_slug(category: &str, name: &str) -> &'static str {
    let c = category.to_ascii_lowercase();
    let n = name.to_ascii_lowercase();
    if c.contains("bike") || c.contains("cycle") || c.contains("motor") {
        return "bikes";
    }
    if c.contains("boat") || c.contains("water") {
        return "boats";
    }
    if c.contains("heli") || c.contains("blimp") {
        return "helicopters";
    }
    if c.contains("plane") || c.contains("air") || c.contains("jet") {
        return "planes";
    }
    if c.contains("emergency") || c.contains("military") || c.contains("armored") || c.contains("weaponized") {
        return "emergency";
    }
    if c.contains("super") || c.contains("sport") {
        return "super";
    }
    if c.contains("muscle") {
        return "muscle";
    }
    if c.contains("suv") || c.contains("van") {
        return "suv";
    }
    if c.contains("industrial") || c.contains("utility") || c.contains("off-road") || c.contains("offroad") {
        return "trucks";
    }
    if c.contains("trailer") || c.contains("train") || c.contains("comm") || c.contains("service") {
        return "commercial";
    }
    if n.contains("bison")
        || n.contains("truck")
        || n.contains("pickup")
        || n.contains("rancher")
        || n.contains("sandking")
        || n.contains("yosemite")
        || n.contains("bobcat")
        || n.contains("sadler")
        || n.contains("mule")
        || n.contains("benson")
        || n.contains("phantom")
        || n.contains("hauler")
        || n.contains("packer")
        || n.contains("pounder")
        || n.contains("flatbed")
        || n.contains("caracara")
        || n.contains("kamacho")
    {
        return "trucks";
    }
    if n.contains("police")
        || n.contains("sheriff")
        || n.contains("ambulance")
        || n.contains("fire")
        || n.contains("fbi")
        || n.contains("riot")
        || n.contains("cruiser")
        || n.contains("interceptor")
    {
        return "emergency";
    }
    if n.contains("granger")
        || n.contains("cavalcade")
        || n.contains("baller")
        || n.contains("jubilee")
        || n.contains("mesa")
        || n.contains("dubsta")
        || n.contains("patriot")
        || n.contains("landstalker")
        || n.contains("gresley")
        || n.contains("serrano")
        || n.contains("van")
        || n.contains("burrito")
        || n.contains("rumpo")
        || n.contains("speedo")
    {
        return "suv";
    }
    if n.contains("gauntlet")
        || n.contains("dominator")
        || n.contains("dukes")
        || n.contains("sabre")
        || n.contains("vigero")
        || n.contains("stallion")
        || n.contains("ruiner")
        || n.contains("phoenix")
        || n.contains("buccaneer")
        || n.contains("tampa")
        || n.contains("tulip")
    {
        return "muscle";
    }
    if n.contains("cheetah")
        || n.contains("infernus")
        || n.contains("banshee")
        || n.contains("turismo")
        || n.contains("comet")
        || n.contains("coquette")
        || n.contains("zentorno")
        || n.contains("adder")
        || n.contains("osiris")
        || n.contains("entity")
        || n.contains("bullet")
        || n.contains("vacca")
        || n.contains("monroe")
    {
        return "super";
    }
    if c.contains("trailer") || c.contains("train") || c.contains("comm") {
        return "commercial";
    }
    "cars"
}

/// Maps weapon category label (`"Pistols"`, `"Assault Rifles"`, ...) to preview PNG slug.
pub fn weapon_category_slug(category: &str) -> &'static str {
    let c = category.to_ascii_lowercase();
    if c.contains("pistol") {
        "pistols"
    } else if c.contains("smg") || c.contains("machine") {
        "smgs"
    } else if c.contains("shotgun") {
        "shotguns"
    } else if c.contains("sniper") {
        "snipers"
    } else if c.contains("heavy") {
        "heavy"
    } else if c.contains("throw") {
        "throwables"
    } else if c.contains("melee") {
        "melee"
    } else {
        "rifles"
    }
}

/// Maps weather name (`"High Pressure"`, `"Thunder"`, `"Fog"`, ...) to atmospheric preview PNG slug.
pub fn weather_category_slug(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    if n.contains("thunder") || n.contains("storm") || n.contains("hurricane") || n.contains("squall") {
        "thunder"
    } else if n.contains("rain") || n.contains("drizzle") || n.contains("shower") || n.contains("monsoon") {
        "rain"
    } else if n.contains("fog") || n.contains("mist") || n.contains("smog") || n.contains("haze") {
        "fog"
    } else if n.contains("cloud") || n.contains("overcast") {
        "clouds"
    } else if n.contains("night") || n.contains("dusk") || n.contains("neon") || n.contains("dark") {
        "night"
    } else if n.contains("sun") || n.contains("clear") || n.contains("high pressure") || n.contains("heat") {
        "sunny"
    } else {
        "default"
    }
}

/// Normalizes any display name (`"Bravado '07 Buffalo"`) into a canonical sorted-token
/// portrait card index key (`"07_bravado_buffalo"`), matching PR #10 `index.txt` entries.
pub fn canonical_card_key(s: &str) -> String {
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            cur.push(ch.to_ascii_lowercase());
        } else if !cur.is_empty() {
            tokens.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens.sort_unstable();
    tokens.join("_")
}

/// Strictly validates a portrait card PNG basename from `index.txt`:
/// rejects empty names, path traversal (`..`), slashes (`/` or `\`), drive colons (`:`),
/// NUL bytes, and non-`.png` extensions so untrusted indexes can never escape the folder.
pub fn is_safe_card_png_basename(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.len() > 160
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.contains(':')
        || trimmed.contains('\0')
        || trimmed.starts_with('.')
    {
        return false;
    }
    trimmed.len() > 4 && trimmed[trimmed.len() - 4..].eq_ignore_ascii_case(".png")
}

/// Parses `kiritoStuff/Cards/<cat>/index.txt` (`key=filename.png`), rejecting unsafe paths
/// and marking conflicting duplicate keys (mapping to different filenames) as `None` (ignored).
fn load_card_index_txt(path: &Path) -> HashMap<String, Option<String>> {
    let mut map: HashMap<String, Option<String>> = HashMap::new();
    let Ok(raw) = std::fs::read_to_string(path) else {
        return map;
    };
    for line in raw.trim_start_matches('\u{FEFF}').lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with(';') {
            continue;
        }
        let Some((lhs, rhs)) = l.split_once('=') else {
            continue;
        };
        let key = canonical_card_key(lhs);
        let file = rhs.trim();
        if key.is_empty() || !is_safe_card_png_basename(file) {
            continue;
        }
        match map.get(&key) {
            None => {
                map.insert(key, Some(file.to_owned()));
            }
            Some(Some(existing)) if existing.eq_ignore_ascii_case(file) => {}
            Some(_) => {
                // Conflicting alias -> mark ambiguous so we NEVER display wrong item stats!
                map.insert(key, None);
            }
        }
    }
    map
}

/// Minimal zero-dependency parser for `kiritoStuff/Cards/aliases.json`
/// (`{"vehicles": {"From": "To", ...}, "weapons": {"From": "To", ...}}`).
fn load_card_aliases_json(path: &Path) -> (HashMap<String, String>, HashMap<String, String>) {
    let mut veh = HashMap::new();
    let mut wep = HashMap::new();
    let Ok(raw) = std::fs::read_to_string(path) else {
        return (veh, wep);
    };
    let raw = raw.trim_start_matches('\u{FEFF}');
    for (section, target) in [("vehicles", &mut veh), ("weapons", &mut wep)] {
        let needle = format!("\"{section}\"");
        let Some(pos) = raw.find(&needle) else {
            continue;
        };
        let rest = &raw[pos + needle.len()..];
        let Some(open) = rest.find('{') else {
            continue;
        };
        let inner = &rest[open + 1..];
        let mut depth = 1usize;
        let mut in_str = false;
        let mut esc = false;
        let mut end = inner.len();
        for (i, ch) in inner.char_indices() {
            if in_str {
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == '"' {
                    in_str = false;
                }
            } else {
                match ch {
                    '"' => in_str = true,
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            end = i;
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
        let body = &inner[..end];
        let mut strings: Vec<String> = Vec::new();
        let mut cur = String::new();
        let mut reading = false;
        let mut escaped = false;
        for ch in body.chars() {
            if reading {
                if escaped {
                    cur.push(ch);
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    reading = false;
                    strings.push(std::mem::take(&mut cur));
                } else {
                    cur.push(ch);
                }
            } else if ch == '"' {
                reading = true;
            }
        }
        for pair in strings.chunks_exact(2) {
            let k = canonical_card_key(&pair[0]);
            let v = canonical_card_key(&pair[1]);
            if !k.is_empty() && !v.is_empty() {
                target.insert(k, v);
            }
        }
    }
    (veh, wep)
}

#[derive(Default)]
struct CardIndexState {
    loaded: bool,
    cards_present: bool,
    veh_index: HashMap<String, Option<String>>,
    wep_index: HashMap<String, Option<String>>,
    veh_aliases: HashMap<String, String>,
    wep_aliases: HashMap<String, String>,
}

/// Bounded LRU in-memory RGBA (`0xFFRRGGBB`) thumbnail & portrait card cache for
/// `kiritoStuff/Previews/*.png` and optional `kiritoStuff/Cards/{vehicles,weapons}/*.png`.
///
/// Caches decoded thumbnails (`MAX_ENTRIES = 64`), decoded portrait info cards
/// (`MAX_CARD_ENTRIES = 32`), index tables, and negative path misses (all cleared on
/// `clear()` / `Ctrl + F7`) so browsing menus performs zero per-frame filesystem syscalls.
#[derive(Default)]
pub struct PreviewCache {
    entries: HashMap<PathBuf, (u64, Option<Vec<u32>>)>,
    card_entries: HashMap<PathBuf, (u64, Option<(usize, usize, Vec<u32>)>)>,
    missing: HashSet<PathBuf>,
    cards: CardIndexState,
    clock: u64,
    /// Nomi dei PNG presenti in `Previews/vehicles/` (letti una volta) per l'abbinamento tollerante.
    veh_folder_slugs: Option<Vec<String>>,
}

impl PreviewCache {
    const MAX_ENTRIES: usize = 64;
    const MAX_CARD_ENTRIES: usize = 32;
    const MAX_MISSING: usize = 2048;

    pub fn clear(&mut self) {
        self.entries.clear();
        self.card_entries.clear();
        self.missing.clear();
        self.cards = CardIndexState::default();
        self.veh_folder_slugs = None;
        self.clock = 0;
    }

    fn next_tick(&mut self) -> u64 {
        self.clock = self.clock.wrapping_add(1);
        self.clock
    }

    fn evict_lru_if_full(&mut self) {
        if self.entries.len() < Self::MAX_ENTRIES {
            return;
        }
        if let Some(oldest_key) = self
            .entries
            .iter()
            .min_by_key(|(_, (tick, _))| *tick)
            .map(|(k, _)| k.clone())
        {
            self.entries.remove(&oldest_key);
        }
    }

    fn evict_card_lru_if_full(&mut self) {
        if self.card_entries.len() < Self::MAX_CARD_ENTRIES {
            return;
        }
        if let Some(oldest_key) = self
            .card_entries
            .iter()
            .min_by_key(|(_, (tick, _))| *tick)
            .map(|(k, _)| k.clone())
        {
            self.card_entries.remove(&oldest_key);
        }
    }

    fn ensure_card_indexes(&mut self, stuff_dir: &Path) {
        if self.cards.loaded {
            return;
        }
        self.cards.loaded = true;
        let root = stuff_dir.join("Cards");
        if !root.is_dir() {
            self.cards.cards_present = false;
            return;
        }
        self.cards.cards_present = true;
        self.cards.veh_index = load_card_index_txt(&root.join("vehicles").join("index.txt"));
        self.cards.wep_index = load_card_index_txt(&root.join("weapons").join("index.txt"));
        let (va, wa) = load_card_aliases_json(&root.join("aliases.json"));
        self.cards.veh_aliases = va;
        self.cards.wep_aliases = wa;
    }

    /// Resolves a full portrait info card from `kiritoStuff/Cards/{vehicles,weapons}/` if present:
    /// 1. Exact slug (`<exact_slug>.png`)
    /// 2. Exact hash (`<clean_hex>.png` / `0x<clean_hex>.png`, lowercase; 16-hex veh / 8-hex wep)
    /// 3. Indexed alias via `index.txt` (canonical sorted tokens, optional `aliases.json` remap)
    /// Never substitutes a generic category card or another item's statistics.
    fn resolve_portrait_card_path(
        &mut self,
        stuff_dir: &Path,
        spec: &PreviewSpec,
    ) -> Option<PathBuf> {
        // Personaggi, animali e vestiti: foto grandi, verticali o orizzontali, in `Previews/`.
        if matches!(spec.kind, PreviewKind::Ped | PreviewKind::Clothing) {
            let base = stuff_dir.join("Previews").join(spec.kind.folder());
            let name = if spec.hash_hex.is_empty() { &spec.exact_slug } else { &spec.hash_hex };
            return self.pick_card(png_or_jpg(vec![base.join(format!("{name}.png"))]));
        }
        if !matches!(spec.kind, PreviewKind::Vehicle | PreviewKind::Weapon) {
            return None;
        }
        self.ensure_card_indexes(stuff_dir);
        if !self.cards.cards_present {
            return None;
        }
        let base = stuff_dir.join("Cards").join(spec.kind.folder());
        let mut candidates = Vec::<PathBuf>::with_capacity(6);

        // 1. Exact slug
        if !spec.exact_slug.is_empty() && is_safe_card_png_basename(&format!("{}.png", spec.exact_slug)) {
            candidates.push(base.join(format!("{}.png", spec.exact_slug)));
        }

        // 2. Exact hash (vehicles: 16 hex digits; weapons: 8 hex digits; optional 0x prefix)
        if !spec.hash_hex.is_empty() {
            let clean_hex = spec
                .hash_hex
                .trim()
                .strip_prefix("0x")
                .or_else(|| spec.hash_hex.trim().strip_prefix("0X"))
                .unwrap_or(spec.hash_hex.trim())
                .to_ascii_lowercase();
            let expected_len = match spec.kind {
                PreviewKind::Vehicle => 16,
                PreviewKind::Weapon => 8,
                _ => 0,
            };
            if !clean_hex.is_empty()
                && clean_hex.bytes().all(|b| b.is_ascii_hexdigit())
            {
                candidates.push(base.join(format!("{clean_hex}.png")));
                candidates.push(base.join(format!("0x{clean_hex}.png")));
                if expected_len > 0 && clean_hex.len() < expected_len {
                    let padded = format!("{clean_hex:0>expected_len$}");
                    candidates.push(base.join(format!("{padded}.png")));
                    candidates.push(base.join(format!("0x{padded}.png")));
                }
            }
        }

        // 3. Indexed alias lookup (`index.txt` + `aliases.json`)
        let (idx_map, alias_map) = match spec.kind {
            PreviewKind::Vehicle => (&self.cards.veh_index, &self.cards.veh_aliases),
            PreviewKind::Weapon => (&self.cards.wep_index, &self.cards.wep_aliases),
            _ => return None,
        };
        let lookup_key = |raw_name: &str| -> Option<String> {
            let ck = canonical_card_key(raw_name);
            if ck.is_empty() {
                return None;
            }
            if let Some(hit) = idx_map.get(&ck) {
                return hit.clone();
            }
            if let Some(aliased) = alias_map.get(&ck)
                && let Some(hit) = idx_map.get(aliased)
            {
                return hit.clone();
            }
            None
        };
        if let Some(fname) = lookup_key(&spec.title).or_else(|| lookup_key(&spec.exact_slug))
            && is_safe_card_png_basename(&fname)
        {
            let p = base.join(&fname);
            if !candidates.contains(&p) {
                candidates.push(p);
            }
        }

        self.pick_card(candidates)
    }

    /// Primo file esistente e leggibile tra i candidati, tenuto in memoria.
    fn pick_card(&mut self, candidates: Vec<PathBuf>) -> Option<PathBuf> {
        let mut chosen: Option<PathBuf> = None;
        for cand in candidates {
            if let Some((_, cached)) = self.card_entries.get(&cand) {
                if cached.is_some() {
                    chosen = Some(cand);
                    break;
                }
                continue;
            }
            if self.missing.contains(&cand) {
                continue;
            }
            if cand.is_file() {
                chosen = Some(cand);
                break;
            }
            if self.missing.len() >= Self::MAX_MISSING {
                self.missing.clear();
            }
            self.missing.insert(cand);
        }

        let chosen = chosen?;
        let tick = self.next_tick();
        if let Some((entry_tick, _)) = self.card_entries.get_mut(&chosen) {
            *entry_tick = tick;
        } else {
            self.evict_card_lru_if_full();
            let decoded = load_picture(&chosen, CARD_MAX_DECODE_DIM);
            self.card_entries.insert(chosen.clone(), (tick, decoded));
        }
        if self
            .card_entries
            .get(&chosen)
            .is_some_and(|(_, v)| v.is_some())
        {
            Some(chosen)
        } else {
            None
        }
    }

    /// Resolves either a full portrait info card from `kiritoStuff/Cards/` (vehicles/weapons)
    /// or falls back seamlessly to the standard `320x180` preview thumbnail in `kiritoStuff/Previews/`.
    pub fn resolve_with_cards(
        &mut self,
        stuff_dir: &Path,
        spec: &PreviewSpec,
    ) -> Option<ResolvedPreview<'_>> {
        if let Some(card_path) = self.resolve_portrait_card_path(stuff_dir, spec) {
            if let Some((_, Some((cw, ch, px)))) = self.card_entries.get(&card_path) {
                return Some(ResolvedPreview::PortraitCard {
                    width: *cw,
                    height: *ch,
                    pixels: px.as_slice(),
                });
            }
            return None;
        }
        self.resolve(stuff_dir, spec).map(ResolvedPreview::Landscape)
    }

    /// Resolves the highest-priority existing per-item PNG for `spec`:
    /// 1. `Previews/<folder>/<exact_slug>.png`
    /// 2. `Previews/<folder>/<hash_hex>.png`
    /// 3. `Previews/<folder>/0x<hash_hex>.png`
    /// 4. vehicles only: the English catalog name of `hash_hex`, then a word match on either name
    /// Generic category/default fallback PNGs (`<category_slug>.png`, `default.png`) are intentionally
    /// omitted so legacy AI placeholder art never displays — only real per-item `Cards/` portraits
    /// or user-captured per-item snapshots render.
    pub fn resolve(&mut self, stuff_dir: &Path, spec: &PreviewSpec) -> Option<&[u32]> {
        let base = stuff_dir.join("Previews").join(spec.kind.folder());
        let mut candidates = Vec::<PathBuf>::with_capacity(3);
        if !spec.exact_slug.is_empty() {
            candidates.push(base.join(format!("{}.png", spec.exact_slug)));
        }
        if !spec.hash_hex.is_empty() {
            let clean_hex = spec
                .hash_hex
                .strip_prefix("0x")
                .or_else(|| spec.hash_hex.strip_prefix("0X"))
                .unwrap_or(&spec.hash_hex);
            candidates.push(base.join(format!("{clean_hex}.png")));
            candidates.push(base.join(format!("0x{clean_hex}.png")));
        }

        let mut chosen: Option<PathBuf> = None;
        // Solo veicoli: il gioco da' il nome tradotto ("... decappottabile"), i file hanno quello inglese.
        // Prima il nome inglese del catalogo, poi quello mostrato; anche senza/con la marca davanti.
        if spec.kind == PreviewKind::Vehicle {
            let english = crate::names::parse_hash64(&spec.hash_hex)
                .and_then(crate::names::lookup_vehicle)
                .map(|n| slugify(&n))
                .unwrap_or_default();
            if !english.is_empty() && english != spec.exact_slug {
                candidates.push(base.join(format!("{english}.png")));
            }
            let slugs = self.veh_folder_slugs.get_or_insert_with(|| list_png_slugs(&base));
            for name in [&english, &spec.exact_slug] {
                if let Some(f) = fuzzy_vehicle_slug(name, slugs) {
                    candidates.push(base.join(format!("{f}.png")));
                }
            }
        }
        for cand in png_or_jpg(candidates) {
            if let Some((_, cached)) = self.entries.get(&cand) {
                if cached.is_some() {
                    chosen = Some(cand);
                    break;
                }
                continue;
            }
            if self.missing.contains(&cand) {
                continue;
            }
            if cand.is_file() {
                chosen = Some(cand);
                break;
            }
            if self.missing.len() >= Self::MAX_MISSING {
                self.missing.clear();
            }
            self.missing.insert(cand);
        }

        let chosen = chosen?;
        let tick = self.next_tick();
        if let Some((entry_tick, _)) = self.entries.get_mut(&chosen) {
            *entry_tick = tick;
        } else {
            self.evict_lru_if_full();
            let decoded = if is_jpg(&chosen) {
                load_picture(&chosen, CARD_MAX_DECODE_DIM).map(|(w, h, px)| {
                    if (w, h) == (PREVIEW_W, PREVIEW_H) {
                        return px;
                    }
                    (0..PREVIEW_W * PREVIEW_H)
                        .map(|i| px[(i / PREVIEW_W * h / PREVIEW_H) * w + i % PREVIEW_W * w / PREVIEW_W])
                        .collect()
                })
            } else {
                load_png_backdrop(&chosen, PREVIEW_W, PREVIEW_H)
            };
            self.entries.insert(chosen.clone(), (tick, decoded));
        }
        self.entries.get(&chosen)?.1.as_deref()
    }
}

fn is_jpg(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("jpg"))
}

/// Le anteprime del pacchetto sono JPEG (pesano molto meno), quelle scattate in gioco PNG:
/// per ogni nome si prova prima il PNG, cosi' la foto dell'utente vince.
fn png_or_jpg(candidates: Vec<PathBuf>) -> Vec<PathBuf> {
    candidates
        .into_iter()
        .flat_map(|png| {
            let jpg = png.with_extension("jpg");
            [png, jpg]
        })
        .collect()
}

/// Legge una foto PNG o JPEG alla sua dimensione.
fn load_picture(path: &Path, max_dim: usize) -> Option<(usize, usize, Vec<u32>)> {
    if !is_jpg(path) {
        return load_png_native(path, max_dim);
    }
    let (w, h, px) = super::render::load_jpg(path)?;
    (w > 0 && h > 0 && w <= max_dim && h <= max_dim && px.len() == w * h).then_some((w, h, px))
}

/// Elenca i nomi (senza estensione, minuscoli) delle foto `.png` e `.jpg` di una cartella.
fn list_png_slugs(dir: &Path) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    rd.filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .map(|n| n.to_ascii_lowercase())
        .filter_map(|n| {
            let slug = n.strip_suffix(".png").or_else(|| n.strip_suffix(".jpg"))?;
            (!slug.is_empty()).then(|| slug.to_owned())
        })
        .collect()
}

/// Abbina il nome di un veicolo a un file confrontando le parole, in qualsiasi ordine:
/// `bravado_07_buffalo` trova `buffalo_07.png`, `dinka_double_t` trova `double_t.png`,
/// `blista` trova `ahol_blista.png`. Prima i file con tutte le parole contenute nel nome
/// (vince quello con piu' parole), poi i file che contengono tutto il nome (vince il piu' corto).
/// Serve almeno una parola comune di 3+ caratteri, cosi' "07" o "gt" da soli non abbinano.
pub fn fuzzy_vehicle_slug<'a>(name: &str, files: &'a [String]) -> Option<&'a str> {
    let n: Vec<&str> = name.split('_').filter(|s| !s.is_empty()).collect();
    if n.is_empty() {
        return None;
    }
    // stesso nome scritto senza spazi ("metro_train" = "metrotrain")
    let joined: String = n.concat();
    if let Some(f) = files.iter().find(|f| f.len() >= 4 && f.replace('_', "") == joined) {
        return Some(f.as_str());
    }
    let is_trailer = n.contains(&"trailer");
    let mut best_sub: Option<(&'a str, usize)> = None;
    let mut best_sup: Option<(&'a str, usize)> = None;
    for f in files {
        let ft: Vec<&str> = f.split('_').filter(|s| !s.is_empty()).collect();
        if ft.is_empty() {
            continue;
        }
        // un rimorchio non prende mai la foto del camion con lo stesso nome
        if is_trailer && !ft.contains(&"trailer") {
            continue;
        }
        let strong = ft.iter().any(|w| w.len() >= 3 && n.contains(w));
        if !strong {
            continue;
        }
        if ft.iter().all(|w| n.contains(w)) {
            if best_sub.is_none_or(|(_, k)| ft.len() > k) {
                best_sub = Some((f.as_str(), ft.len()));
            }
        } else if !is_trailer // "Trailer" da solo non deve prendere la foto di un altro
            && n.iter().all(|w| ft.contains(w))
            && best_sup.is_none_or(|(_, k)| ft.len() < k) {
            best_sup = Some((f.as_str(), ft.len()));
        }
    }
    best_sub.or(best_sup).map(|(f, _)| f)
}

/// Encodes an RGBA8 image (`w * h * 4` bytes) to a valid compressed `.png` file using `zlib-rs`
/// (zero extra crate dependencies!). Used by live preview snapping.
pub fn write_rgba_png(path: &Path, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    if rgba.len() < (w as usize) * (h as usize) * 4 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "RGBA buffer smaller than w*h*4",
        ));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let stride = (w as usize) * 4;
    let mut raw = Vec::with_capacity((stride + 1) * (h as usize));
    for y in 0..h as usize {
        raw.push(0u8); // Filter type 0 (None)
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }

    let mut compressed = vec![0u8; zlib_rs::compress_bound(raw.len())];
    let (idat, _rc) = zlib_rs::compress_slice(&mut compressed, &raw, zlib_rs::DeflateConfig::new(6));

    let mut out = Vec::with_capacity(idat.len() + 128);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&w.to_be_bytes());
    ihdr[4..8].copy_from_slice(&h.to_be_bytes());
    ihdr[8] = 8; // 8-bit
    ihdr[9] = 6; // RGBA
    push_png_chunk(&mut out, b"IHDR", &ihdr);
    push_png_chunk(&mut out, b"IDAT", idat);
    push_png_chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out)
}

fn push_png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(payload);
    let mut crc = 0xFFFF_FFFFu32;
    for &b in kind.iter().chain(payload.iter()) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if (crc & 1) != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_vehicle_slug_ignores_manufacturer() {
        let files: Vec<String> = ["double_t", "ahol_blista", "gt", "akane"].iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(fuzzy_vehicle_slug("dinka_double_t", &files), Some("double_t"));
        assert_eq!(fuzzy_vehicle_slug("blista", &files), Some("ahol_blista"));
        assert_eq!(fuzzy_vehicle_slug("akane", &files), Some("akane"));
        assert_eq!(fuzzy_vehicle_slug("speeder_700_gt", &files), None);
        assert_eq!(fuzzy_vehicle_slug("kane", &files), None);
        let files: Vec<String> = ["buffalo_07", "buffalo_19", "bison", "alpha_bison", "020"].iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(fuzzy_vehicle_slug("bravado_07_buffalo", &files), Some("buffalo_07"));
        assert_eq!(fuzzy_vehicle_slug("bravado_bison", &files), Some("bison"));
        assert_eq!(fuzzy_vehicle_slug("bottcher_020_jet", &files), Some("020"));
        assert_eq!(fuzzy_vehicle_slug("bravado_buffalo", &files), None);
        let files: Vec<String> = ["hauler", "metrotrain"].iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(fuzzy_vehicle_slug("car_hauler_trailer", &files), None);
        assert_eq!(fuzzy_vehicle_slug("cartright_hauler", &files), Some("hauler"));
        assert_eq!(fuzzy_vehicle_slug("metro_train", &files), Some("metrotrain"));
    }

    #[test]
    fn png_encode_decode_and_preview_cache_roundtrip() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path().join("Previews").join("vehicles");
        let path = dir.join("apex_truck.png");
        let mut rgba = vec![0u8; 32 * 18 * 4];
        for i in 0..(32 * 18) {
            rgba[i * 4] = 20;
            rgba[i * 4 + 1] = 220;
            rgba[i * 4 + 2] = 245;
            rgba[i * 4 + 3] = 255;
        }
        write_rgba_png(&path, 32, 18, &rgba).expect("write png");

        let mut cache = PreviewCache::default();
        let spec = PreviewSpec {
            kind: PreviewKind::Vehicle,
            title: "Apex Truck".into(),
            subtitle: "Trucks".into(),
            badge: "TRUCKS".into(),
            exact_slug: slugify("Apex Truck"),
            hash_hex: "deadbeef".into(),
            category_slug: vehicle_category_slug("Cars", "Apex Truck").into(),
        };
        assert_eq!(spec.exact_slug, "apex_truck");
        assert_eq!(spec.category_slug, "trucks");
        let px = cache.resolve(tmp.path(), &spec).expect("decoded preview");
        assert_eq!(px.len(), PREVIEW_W * PREVIEW_H);
        let center = px[(PREVIEW_H / 2) * PREVIEW_W + (PREVIEW_W / 2)];
        assert_eq!((center >> 16) & 0xFF, 20);
        assert_eq!((center >> 8) & 0xFF, 220);
        assert_eq!(center & 0xFF, 245);
    }

    #[test]
    fn preview_cache_supports_0x_hash_negative_misses_and_true_lru() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path().join("Previews").join("vehicles");
        let rgba = vec![180u8; 8 * 8 * 4];

        // 0x-prefixed hash filename resolves when exact_slug is missing, and missing slug is cached negatively.
        let hex_path = dir.join("0x0011223344556677.png");
        write_rgba_png(&hex_path, 8, 8, &rgba).expect("write hex png");

        let mut cache = PreviewCache::default();
        let spec = PreviewSpec {
            kind: PreviewKind::Vehicle,
            title: "Test".into(),
            subtitle: "Cars".into(),
            badge: "CARS".into(),
            exact_slug: "nonexistent_slug".into(),
            hash_hex: "0011223344556677".into(),
            category_slug: "cars".into(),
        };
        assert!(cache.resolve(tmp.path(), &spec).is_some());
        assert!(cache.missing.contains(&dir.join("nonexistent_slug.png")));

        // Writing the slug file later is not seen until clear() invalidates negative misses.
        write_rgba_png(&dir.join("nonexistent_slug.png"), 8, 8, &rgba).expect("write slug png");
        assert!(cache.missing.contains(&dir.join("nonexistent_slug.png")));
        cache.clear();
        assert!(cache.missing.is_empty());

        // True LRU eviction: insert MAX_ENTRIES items, touch item 0 so item 1 is LRU, then insert one more.
        for i in 0..=PreviewCache::MAX_ENTRIES {
            let slug = format!("car_{i:03}");
            write_rgba_png(&dir.join(format!("{slug}.png")), 8, 8, &rgba).expect("write car");
        }
        let mk = |i: usize| PreviewSpec {
            kind: PreviewKind::Vehicle,
            title: String::new(),
            subtitle: String::new(),
            badge: String::new(),
            exact_slug: format!("car_{i:03}"),
            hash_hex: String::new(),
            category_slug: String::new(),
        };
        for i in 0..PreviewCache::MAX_ENTRIES {
            assert!(cache.resolve(tmp.path(), &mk(i)).is_some());
        }
        // Re-touch car_000 so car_001 becomes least-recently-used.
        assert!(cache.resolve(tmp.path(), &mk(0)).is_some());
        assert!(cache.resolve(tmp.path(), &mk(PreviewCache::MAX_ENTRIES)).is_some());
        assert_eq!(cache.entries.len(), PreviewCache::MAX_ENTRIES);
        assert!(cache.entries.contains_key(&dir.join("car_000.png")));
        assert!(!cache.entries.contains_key(&dir.join("car_001.png")));
        assert!(cache.entries.contains_key(&dir.join(format!("car_{:03}.png", PreviewCache::MAX_ENTRIES))));
    }

    #[test]
    fn v313_vehicle_category_slug_supports_all_schema_v31_classes() {
        assert_eq!(vehicle_category_slug("Motorcycles", "Pulsebike"), "bikes");
        assert_eq!(vehicle_category_slug("Super", "Apex GT"), "super");
        assert_eq!(vehicle_category_slug("Sports", "Apex Coupe"), "super");
        assert_eq!(vehicle_category_slug("Muscle", "Classic V8"), "muscle");
        assert_eq!(vehicle_category_slug("SUVs", "Touring 4x4"), "suv");
        assert_eq!(vehicle_category_slug("Vans", "Cargo Box"), "suv");
        assert_eq!(vehicle_category_slug("Emergency", "City Unit"), "emergency");
        assert_eq!(vehicle_category_slug("Military", "Armored Carrier"), "emergency");
        assert_eq!(vehicle_category_slug("Off-Road", "Dune Buggy"), "trucks");
        assert_eq!(vehicle_category_slug("Industrial", "Heavy Hauler"), "trucks");
        assert_eq!(vehicle_category_slug("Trains", "Freight Loco"), "commercial");
    }

    #[test]
    fn v333_portrait_info_cards_lookup_aliases_security_and_fallback() {
        assert_eq!(canonical_card_key("Bravado '07 Buffalo"), "07_bravado_buffalo");
        assert_eq!(canonical_card_key("Jack Sheepe '99 Fieldmaster"), "99_fieldmaster_jack_sheepe");
        assert!(is_safe_card_png_basename("card_ab91a4578f0d9cc18891.png"));
        assert!(!is_safe_card_png_basename("../escape.png"));
        assert!(!is_safe_card_png_basename("sub/card.png"));
        assert!(!is_safe_card_png_basename("sub\\card.png"));
        assert!(!is_safe_card_png_basename("C:card.png"));
        assert!(!is_safe_card_png_basename("card.jpg"));

        let tmp = tempfile::tempdir().expect("tempdir");
        let cards_veh = tmp.path().join("Cards").join("vehicles");
        let cards_wep = tmp.path().join("Cards").join("weapons");
        let prev_veh = tmp.path().join("Previews").join("vehicles");
        std::fs::create_dir_all(&cards_veh).unwrap();
        std::fs::create_dir_all(&cards_wep).unwrap();
        std::fs::create_dir_all(&prev_veh).unwrap();

        let portrait_rgba = vec![90u8; 32 * 51 * 4];
        let thumb_rgba = vec![200u8; 32 * 18 * 4];
        write_rgba_png(&cards_veh.join("card_buffalo.png"), 32, 51, &portrait_rgba).unwrap();
        write_rgba_png(&cards_veh.join("card_lombike.png"), 32, 51, &portrait_rgba).unwrap();
        write_rgba_png(&cards_wep.join("1d073a89.png"), 32, 51, &portrait_rgba).unwrap();
        write_rgba_png(&prev_veh.join("cars.png"), 32, 18, &thumb_rgba).unwrap();
        // Corrupt card file should fall back cleanly to Previews!
        std::fs::write(cards_veh.join("corrupt_car.png"), b"not-a-valid-png").unwrap();

        // Index with normal alias, conflict alias, and path traversal attempt
        std::fs::write(
            cards_veh.join("index.txt"),
            "07_bravado_buffalo=card_buffalo.png\n\
             lombike=card_lombike.png\n\
             conflict_car=card_buffalo.png\n\
             conflict_car=card_lombike.png\n\
             evil_car=..\\evil.png\n",
        )
        .unwrap();
        std::fs::write(
            tmp.path().join("Cards").join("aliases.json"),
            r#"{"vehicles": {"Walter Lombike": "Lombike"}, "weapons": {}}"#,
        )
        .unwrap();

        let mut cache = PreviewCache::default();

        // 1. Canonical token index match (`"Bravado '07 Buffalo"` -> `07_bravado_buffalo`)
        let s_buf = PreviewSpec {
            kind: PreviewKind::Vehicle,
            title: "Bravado '07 Buffalo".into(),
            subtitle: "Sports".into(),
            badge: "SPORTS".into(),
            exact_slug: slugify("Bravado '07 Buffalo"),
            hash_hex: "0011223344556677".into(),
            category_slug: "cars".into(),
        };
        match cache.resolve_with_cards(tmp.path(), &s_buf) {
            Some(ResolvedPreview::PortraitCard { width, height, pixels }) => {
                assert_eq!((width, height), (32, 51));
                assert_eq!(pixels.len(), 32 * 51);
            }
            _ => panic!("expected portrait card for Bravado '07 Buffalo"),
        }

        // 2. aliases.json remap (`"Walter Lombike"` -> `"Lombike"` -> `card_lombike.png`)
        let s_lom = PreviewSpec {
            kind: PreviewKind::Vehicle,
            title: "Walter Lombike".into(),
            subtitle: "Bikes".into(),
            badge: "BIKES".into(),
            exact_slug: slugify("Walter Lombike"),
            hash_hex: String::new(),
            category_slug: "cars".into(),
        };
        assert!(matches!(
            cache.resolve_with_cards(tmp.path(), &s_lom),
            Some(ResolvedPreview::PortraitCard { width: 32, height: 51, .. })
        ));

        // 3. Exact 8-hex weapon hash match
        let s_wep = PreviewSpec {
            kind: PreviewKind::Weapon,
            title: "Pump Shotgun".into(),
            subtitle: "Shotguns".into(),
            badge: "SHOTGUNS".into(),
            exact_slug: "pump_shotgun".into(),
            hash_hex: "0x1D073A89".into(),
            category_slug: "shotguns".into(),
        };
        assert!(matches!(
            cache.resolve_with_cards(tmp.path(), &s_wep),
            Some(ResolvedPreview::PortraitCard { width: 32, height: 51, .. })
        ));

        // 4. Conflicting alias, path traversal, and corrupt PNG MUST NOT fall back to generic
        //    category/default AI placeholder art (`cars.png` / `default.png`), only exact item PNGs.
        write_rgba_png(&prev_veh.join("corrupt_car.png"), 32, 18, &thumb_rgba).unwrap();
        for bad_name in ["Conflict Car", "Evil Car"] {
            let s_bad = PreviewSpec {
                kind: PreviewKind::Vehicle,
                title: bad_name.into(),
                subtitle: "Cars".into(),
                badge: "CARS".into(),
                exact_slug: slugify(bad_name),
                hash_hex: String::new(),
                category_slug: "cars".into(),
            };
            assert!(
                cache.resolve_with_cards(tmp.path(), &s_bad).is_none(),
                "generic category fallback cars.png must NOT render for `{bad_name}`"
            );
        }
        let s_corrupt = PreviewSpec {
            kind: PreviewKind::Vehicle,
            title: "Corrupt Car".into(),
            subtitle: "Cars".into(),
            badge: "CARS".into(),
            exact_slug: slugify("Corrupt Car"),
            hash_hex: String::new(),
            category_slug: "cars".into(),
        };
        assert!(
            matches!(
                cache.resolve_with_cards(tmp.path(), &s_corrupt),
                Some(ResolvedPreview::Landscape(_))
            ),
            "corrupt card should still fall back to an exact per-item user snapshot"
        );

        // 5. Ctrl+F7 clear() resets indexes & misses so newly added PNGs resolve immediately
        cache.clear();
        assert!(!cache.cards.loaded);
        assert!(cache.card_entries.is_empty());
    }
}
