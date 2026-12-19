//! Effetti grafici dei temi KIRITO: logo vettoriale "KIRITO", particelle e percorso del bordo.
//!
//! Tutto è "senza stato": la posizione di ogni particella dipende solo dal suo numero e dal tempo,
//! così l'animazione non ha bisogno di memoria e con le animazioni spente resta ferma.

use crate::config::Rgba;

/// Effetto animato di un tema (banner tinto + particelle nel banner e attorno al bordo).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemeFx {
    /// Lucciole viola che salgono piano (KIRITO Violet).
    #[default]
    Moonlight,
    /// Petali di ciliegio che cadono in diagonale.
    Sakura,
    /// Braci rosse che salgono e tremolano.
    Embers,
    /// Pioggia al neon (strisce ciano/magenta).
    NeonRain,
    /// Neve che cade ondeggiando.
    Snow,
    /// Luci verdi e dorate che fluttuano.
    Jade,
    /// Scintille d'oro che brillano.
    GoldDust,
    /// Scintille elettriche e lampi.
    Storm,
    /// Foglie d'autunno che cadono girando.
    Autumn,
    /// Fumo grigio che scorre.
    Smoke,
    /// Bolle che salgono dal fondo.
    Abyss,
}

impl ThemeFx {
    pub const ALL: [ThemeFx; 11] = [
        ThemeFx::Moonlight,
        ThemeFx::Sakura,
        ThemeFx::Embers,
        ThemeFx::NeonRain,
        ThemeFx::Snow,
        ThemeFx::Jade,
        ThemeFx::GoldDust,
        ThemeFx::Storm,
        ThemeFx::Autumn,
        ThemeFx::Smoke,
        ThemeFx::Abyss,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ThemeFx::Moonlight => "moonlight",
            ThemeFx::Sakura => "sakura",
            ThemeFx::Embers => "embers",
            ThemeFx::NeonRain => "neon_rain",
            ThemeFx::Snow => "snow",
            ThemeFx::Jade => "jade",
            ThemeFx::GoldDust => "gold_dust",
            ThemeFx::Storm => "storm",
            ThemeFx::Autumn => "autumn",
            ThemeFx::Smoke => "smoke",
            ThemeFx::Abyss => "abyss",
        }
    }

    pub fn from_key(s: &str) -> Option<ThemeFx> {
        let s = s.trim().to_ascii_lowercase();
        if s == "inferno" {
            return Some(ThemeFx::Autumn); // vecchio nome
        }
        ThemeFx::ALL.into_iter().find(|fx| fx.key() == s)
    }

    /// Il banner del tema KIRITO Violet resta con i colori originali; gli altri vengono ricolorati.
    pub fn tints_banner(self) -> bool {
        self != ThemeFx::Moonlight
    }
}

/// Ricolora un pixel: luminosita' -> sfumatura a 3 colori del tema (scuro, accento, chiaro),
/// mescolata con l'originale di `amount`.
#[inline]
pub fn tint_rgb(r: u8, g: u8, b: u8, lo: Rgba, mid: Rgba, hi: Rgba, amount: f32) -> (u8, u8, u8) {
    let l = (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0;
    // un po' di contrasto in piu' cosi' i chiari brillano
    let l = (l * l * (3.0 - 2.0 * l)).clamp(0.0, 1.0);
    let (a, c, t) = if l < 0.5 { (lo, mid, l * 2.0) } else { (mid, hi, (l - 0.5) * 2.0) };
    let mix = |p: u8, q: u8| f32::from(p) + (f32::from(q) - f32::from(p)) * t;
    let (tr, tg, tb) = (mix(a.r, c.r), mix(a.g, c.g), mix(a.b, c.b));
    let k = amount.clamp(0.0, 1.0);
    let out = |o: u8, n: f32| (f32::from(o) + (n - f32::from(o)) * k).round().clamp(0.0, 255.0) as u8;
    (out(r, tr), out(g, tg), out(b, tb))
}

// ---------------------------------------------------------------------------
// Numeri pseudo-casuali stabili
// ---------------------------------------------------------------------------

#[inline]
pub fn hash01(i: u32, salt: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B1) ^ salt.wrapping_mul(0x85EB_CA77);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// Una particella pronta da disegnare, in coordinate relative al riquadro (0..1).
#[derive(Clone, Copy, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    /// Raggio in pixel logici.
    pub r: f32,
    /// Opacità 0..1.
    pub a: f32,
    /// Lunghezza della scia (pioggia, lampi), 0 = punto.
    pub streak: f32,
    /// true = usa il colore secondario (bagliore) invece dell'accento.
    pub alt: bool,
    /// true = cerchio vuoto (bolle).
    pub ring: bool,
    /// Forma disegnata (fiocco, fiamma, foglia...).
    pub shape: PShape,
    /// Rotazione in radianti (foglie, petali, fiocchi).
    pub rot: f32,
}

/// Forma delle particelle di ogni tema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PShape {
    Dot,
    Spark,
    Petal,
    Flame,
    Flake,
    Gem,
    Leaf,
    Bolt,
    Bubble,
    Streak,
}

/// Forma della particella `i` per un tema (alcuni temi mescolano due forme).
pub fn particle_shape(fx: ThemeFx, i: u32) -> PShape {
    let k = hash01(i, 9);
    match fx {
        ThemeFx::Moonlight => if k > 0.75 { PShape::Spark } else { PShape::Dot },
        ThemeFx::Sakura => PShape::Petal,
        ThemeFx::Embers => if k > 0.45 { PShape::Flame } else { PShape::Dot },
        ThemeFx::NeonRain => PShape::Streak,
        ThemeFx::Snow => if k > 0.35 { PShape::Flake } else { PShape::Dot },
        ThemeFx::Jade => if k > 0.4 { PShape::Gem } else { PShape::Dot },
        ThemeFx::GoldDust => if k > 0.3 { PShape::Spark } else { PShape::Dot },
        ThemeFx::Storm => if k > 0.85 { PShape::Bolt } else if k > 0.5 { PShape::Spark } else { PShape::Dot },
        ThemeFx::Autumn => PShape::Leaf,
        ThemeFx::Smoke => PShape::Dot,
        ThemeFx::Abyss => PShape::Bubble,
    }
}

/// Quante particelle mostra ogni effetto nel banner.
pub fn banner_count(fx: ThemeFx) -> u32 {
    match fx {
        ThemeFx::Moonlight => 22,
        ThemeFx::Sakura => 26,
        ThemeFx::Embers => 34,
        ThemeFx::NeonRain => 40,
        ThemeFx::Snow => 46,
        ThemeFx::Jade => 26,
        ThemeFx::GoldDust => 30,
        ThemeFx::Storm => 24,
        ThemeFx::Autumn => 22,
        ThemeFx::Smoke => 12,
        ThemeFx::Abyss => 24,
    }
}

/// Particella `i` del banner al tempo `t` (secondi). Coordinate 0..1 nel banner.
pub fn banner_particle(fx: ThemeFx, i: u32, t: f32) -> Particle {
    let h0 = hash01(i, 1);
    let h1 = hash01(i, 2);
    let h2 = hash01(i, 3);
    let h3 = hash01(i, 4);
    let twinkle = 0.5 + 0.5 * (t * (1.5 + 2.5 * h3) + h2 * 6.283).sin();
    let mut p = Particle {
        x: h0,
        y: h1,
        r: 1.0,
        a: 0.6,
        streak: 0.0,
        alt: h3 > 0.7,
        ring: false,
        shape: particle_shape(fx, i),
        rot: h2 * 6.283 + t * (0.4 + 0.8 * h3),
    };
    match fx {
        ThemeFx::Moonlight => {
            p.y = 1.0 - (h1 + t * (0.03 + 0.05 * h2)).fract();
            p.x = h0 + 0.02 * (t * 0.7 + h3 * 6.0).sin();
            p.r = 0.8 + 1.6 * h2;
            p.a = 0.25 + 0.6 * twinkle;
        }
        ThemeFx::Sakura => {
            let u = (h1 + t * (0.05 + 0.06 * h2)).fract();
            p.y = u;
            p.x = (h0 + u * 0.35 + 0.03 * (t * 1.3 + h3 * 9.0).sin()).fract();
            p.r = 1.4 + 1.8 * h2;
            p.a = 0.55 + 0.35 * twinkle;
            p.alt = h3 > 0.55;
        }
        ThemeFx::Embers => {
            let u = (h1 + t * (0.10 + 0.14 * h2)).fract();
            p.y = 1.0 - u;
            p.x = h0 + 0.03 * (t * 2.0 + h3 * 7.0).sin();
            p.r = (1.3 + 1.7 * h2) * (1.0 - u * 0.5);
            p.a = (1.0 - u).powf(0.8) * (0.6 + 0.4 * twinkle);
            p.alt = u < 0.3;
        }
        ThemeFx::NeonRain => {
            p.y = (h1 + t * (0.55 + 0.6 * h2)).fract();
            p.x = (h0 + p.y * 0.08).fract();
            p.r = 0.6;
            p.streak = 0.10 + 0.14 * h2;
            p.a = 0.35 + 0.4 * h3;
            p.alt = h3 > 0.5;
        }
        ThemeFx::Snow => {
            p.y = (h1 + t * (0.05 + 0.07 * h2)).fract();
            p.x = h0 + 0.025 * (t * 0.9 + h3 * 8.0).sin();
            p.r = 0.7 + 1.5 * h2;
            p.a = 0.45 + 0.45 * h3;
            p.alt = true;
        }
        ThemeFx::Jade => {
            p.y = 1.0 - (h1 + t * (0.04 + 0.05 * h2)).fract();
            p.x = h0 + 0.04 * (t * 0.6 + h3 * 5.0).sin();
            p.r = 1.0 + 1.6 * h2;
            p.a = 0.3 + 0.55 * twinkle;
            p.alt = h3 > 0.75;
        }
        ThemeFx::GoldDust => {
            p.x = (h0 + t * 0.012 * (h2 - 0.5)).rem_euclid(1.0);
            p.y = (h1 + t * 0.01).fract();
            p.r = 0.7 + 1.6 * h2 * twinkle;
            p.a = twinkle.powf(2.0);
            p.alt = h3 > 0.5;
        }
        ThemeFx::Storm => {
            p.x = (h0 + t * (0.05 + 0.10 * h2)).fract();
            p.y = h1 + 0.05 * (t * 3.0 + h3 * 9.0).sin();
            p.r = 0.6 + 1.0 * h2;
            p.a = 0.3 + 0.6 * twinkle;
            p.alt = h3 > 0.5;
        }
        ThemeFx::Autumn => {
            let u = (h1 + t * (0.05 + 0.05 * h2)).fract();
            p.y = u;
            p.x = (h0 + 0.06 * (t * 1.1 + h3 * 9.0).sin() + u * 0.12).rem_euclid(1.0);
            p.r = 2.0 + 1.8 * h2;
            p.a = 0.75 + 0.25 * twinkle;
            p.rot = t * (1.2 + 2.0 * h3) + h2 * 6.283;
            p.alt = h3 > 0.5;
        }
        ThemeFx::Smoke => {
            p.x = (h0 + t * (0.02 + 0.03 * h2)).fract();
            p.y = 0.35 + 0.6 * h1 + 0.05 * (t * 0.4 + h3 * 4.0).sin();
            p.r = 10.0 + 18.0 * h2;
            p.a = 0.06 + 0.06 * twinkle;
            p.alt = h3 > 0.5;
        }
        ThemeFx::Abyss => {
            let u = (h1 + t * (0.06 + 0.08 * h2)).fract();
            p.y = 1.0 - u;
            p.x = h0 + 0.02 * (t * 1.4 + h3 * 6.0).sin();
            p.r = 1.2 + 2.4 * h2;
            p.a = 0.25 + 0.45 * (1.0 - u);
            p.ring = h3 > 0.25;
            p.alt = h3 > 0.6;
        }
    }
    p
}

/// Particella `i` attorno al bordo: `u` = posizione lungo il perimetro (0..1),
/// `out` = distanza verso l'esterno in pixel logici, `a` = opacità.
pub fn border_particle(fx: ThemeFx, i: u32, t: f32) -> (f32, f32, f32, f32, bool) {
    let h0 = hash01(i, 11);
    let h1 = hash01(i, 12);
    let h2 = hash01(i, 13);
    let speed = match fx {
        ThemeFx::Embers => 0.55,
        ThemeFx::NeonRain | ThemeFx::Storm => 0.7,
        ThemeFx::Smoke => 0.18,
        _ => 0.32,
    };
    let life = (h1 + t * speed * (0.6 + 0.8 * h2)).fract();
    let drift = match fx {
        ThemeFx::Sakura | ThemeFx::Snow | ThemeFx::Autumn => 0.02 * life,
        _ => 0.0,
    };
    let u = (h0 + drift).fract();
    let out = 2.0 + life * (10.0 + 16.0 * h2);
    let fade = (life * std::f32::consts::PI).sin();
    let r = match fx {
        ThemeFx::Smoke => 3.0 + 4.0 * h2,
        ThemeFx::Embers => 1.4 + 1.6 * h2,
        ThemeFx::Autumn => 1.6 + 1.4 * h2,
        _ => 0.8 + 1.2 * h2,
    };
    (u, out, r, fade * if fx == ThemeFx::Smoke { 0.25 } else { 0.85 }, h2 > 0.6)
}

/// Quante particelle attorno al bordo.
pub fn border_count(fx: ThemeFx) -> u32 {
    match fx {
        ThemeFx::Embers => 64,
        ThemeFx::Autumn => 30,
        ThemeFx::Smoke => 20,
        _ => 44,
    }
}

/// Punto sul perimetro di un rettangolo arrotondato, `u` 0..1 in senso orario dal lato alto.
/// Restituisce posizione e normale verso l'esterno.
pub fn perimeter_point(x: f32, y: f32, w: f32, h: f32, r: f32, u: f32) -> (f32, f32, f32, f32) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let sw = (w - 2.0 * r).max(0.0);
    let sh = (h - 2.0 * r).max(0.0);
    let arc = std::f32::consts::FRAC_PI_2 * r;
    let total = 2.0 * (sw + sh) + 4.0 * arc;
    let mut d = u.rem_euclid(1.0) * total;
    let corner = |cx: f32, cy: f32, a0: f32, d: f32| {
        let a = a0 + if r > 0.0 { d / r } else { 0.0 };
        let (s, c) = a.sin_cos();
        (cx + c * r, cy + s * r, c, s)
    };
    use std::f32::consts::{FRAC_PI_2, PI};
    if d < sw {
        return (x + r + d, y, 0.0, -1.0);
    }
    d -= sw;
    if d < arc {
        return corner(x + w - r, y + r, -FRAC_PI_2, d);
    }
    d -= arc;
    if d < sh {
        return (x + w, y + r + d, 1.0, 0.0);
    }
    d -= sh;
    if d < arc {
        return corner(x + w - r, y + h - r, 0.0, d);
    }
    d -= arc;
    if d < sw {
        return (x + w - r - d, y + h, 0.0, 1.0);
    }
    d -= sw;
    if d < arc {
        return corner(x + r, y + h - r, FRAC_PI_2, d);
    }
    d -= arc;
    if d < sh {
        return (x, y + h - r - d, -1.0, 0.0);
    }
    d -= sh;
    corner(x + r, y + r, PI, d)
}

// ---------------------------------------------------------------------------
// Logo "KIRITO": lettere geometriche inclinate con una katana che attraversa la K.
// ---------------------------------------------------------------------------

type Poly = &'static [(f32, f32)];
/// Una forma = uno o piu' contorni riempiti insieme (pari/dispari: il secondo contorno fa il foro).
type Shape = &'static [Poly];

/// Ogni lettera è un elenco di forme, in unità 0..100 di altezza (y verso il basso).
/// Angoli tagliati in alto a sinistra e in basso a destra, come un colpo di lama.
const GLYPH_K: &[Shape] = &[
    &[&[(14.0, 0.0), (28.0, 0.0), (28.0, 100.0), (0.0, 100.0), (0.0, 14.0)]],
    &[&[(22.0, 50.0), (62.0, 0.0), (88.0, 0.0), (36.0, 64.0)]],
    &[&[(38.0, 46.0), (88.0, 100.0), (60.0, 100.0), (24.0, 62.0)]],
];
const GLYPH_I: &[Shape] = &[&[&[(14.0, 0.0), (28.0, 0.0), (28.0, 86.0), (14.0, 100.0), (0.0, 100.0), (0.0, 14.0)]]];
const GLYPH_R: &[Shape] = &[
    &[
        &[(14.0, 0.0), (62.0, 0.0), (78.0, 16.0), (78.0, 44.0), (62.0, 60.0), (28.0, 60.0), (28.0, 100.0), (0.0, 100.0), (0.0, 14.0)],
        &[(28.0, 22.0), (52.0, 22.0), (52.0, 38.0), (28.0, 38.0)],
    ],
    &[&[(36.0, 54.0), (64.0, 54.0), (82.0, 100.0), (54.0, 100.0)]],
];
const GLYPH_T: &[Shape] = &[
    &[&[(14.0, 0.0), (82.0, 0.0), (82.0, 26.0), (0.0, 26.0), (0.0, 14.0)]],
    &[&[(27.0, 20.0), (55.0, 20.0), (55.0, 86.0), (41.0, 100.0), (27.0, 100.0)]],
];
const GLYPH_O: &[Shape] = &[&[
    &[(24.0, 0.0), (60.0, 0.0), (84.0, 24.0), (84.0, 76.0), (60.0, 100.0), (24.0, 100.0), (0.0, 76.0), (0.0, 24.0)],
    &[(36.0, 26.0), (48.0, 26.0), (56.0, 34.0), (56.0, 66.0), (48.0, 74.0), (36.0, 74.0), (28.0, 66.0), (28.0, 34.0)],
]];

/// Katana sopra la K: lama sottile che sale a destra oltre le lettere, con guardia (tsuba).
const KATANA_BLADE: Poly = &[(30.0, 58.0), (118.0, -40.0), (112.0, -22.0), (38.0, 66.0)];
const KATANA_GUARD: Poly = &[(20.0, 58.0), (32.0, 46.0), (48.0, 62.0), (36.0, 74.0)];

const WORD: &[(&[Shape], f32)] = &[
    (GLYPH_K, 88.0),
    (GLYPH_I, 28.0),
    (GLYPH_R, 82.0),
    (GLYPH_I, 28.0),
    (GLYPH_T, 82.0),
    (GLYPH_O, 84.0),
];
const LETTER_GAP: f32 = 13.0;
/// Inclinazione in avanti (corsivo).
const SLANT: f32 = 0.16;
/// Spazio sopra le lettere per la punta della katana.
const TOP_ROOM: f32 = 44.0;

/// Proporzione larghezza/altezza del logo completo.
pub fn wordmark_aspect() -> f32 {
    let (w, h) = wordmark_units();
    w / h
}

fn wordmark_units() -> (f32, f32) {
    let letters: f32 = WORD.iter().map(|(_, w)| *w).sum::<f32>() + LETTER_GAP * (WORD.len() as f32 - 1.0);
    (letters + SLANT * (100.0 + TOP_ROOM) + 40.0, 100.0 + TOP_ROOM + 8.0)
}

/// Colori del logo per un tema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WordmarkColors {
    pub top: Rgba,
    pub bottom: Rgba,
    pub blade: Rgba,
    pub outline: Rgba,
    pub glow: Rgba,
}

/// Logo già disegnato: pixel ARGB non premoltiplicati + maschera delle lettere (per il riflesso).
pub struct Wordmark {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
    pub letters: Vec<u8>,
}

/// Copertura antialiasing (4x4 campioni) di un insieme di contorni con la regola pari/dispari.
fn rasterize(contours: &[Vec<(f32, f32)>], w: usize, h: usize, out: &mut [u8]) {
    const SS: usize = 4;
    let mut xs: Vec<f32> = Vec::with_capacity(16);
    let mut acc = vec![0u16; w];
    for py in 0..h {
        acc.iter_mut().for_each(|a| *a = 0);
        for sy in 0..SS {
            let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
            xs.clear();
            for c in contours {
                let n = c.len();
                for k in 0..n {
                    let (x0, y0) = c[k];
                    let (x1, y1) = c[(k + 1) % n];
                    if (y0 <= y && y1 > y) || (y1 <= y && y0 > y) {
                        xs.push(x0 + (y - y0) / (y1 - y0) * (x1 - x0));
                    }
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            for pair in xs.chunks_exact(2) {
                for sx in 0..SS {
                    let off = (sx as f32 + 0.5) / SS as f32;
                    let a = (pair[0] - off).ceil().max(0.0) as usize;
                    let b = ((pair[1] - off).ceil().max(0.0) as usize).min(w);
                    for item in acc.iter_mut().take(b).skip(a) {
                        *item += 1;
                    }
                }
            }
        }
        let row = &mut out[py * w..py * w + w];
        for (o, a) in row.iter_mut().zip(acc.iter()) {
            let v = (u32::from(*a) * 255 / (SS * SS) as u32) as u8;
            *o = (*o).max(v);
        }
    }
}

fn box_blur(src: &[u8], w: usize, h: usize, r: usize) -> Vec<u8> {
    let mut tmp = vec![0u32; w * h];
    let mut out = vec![0u8; w * h];
    let div = (2 * r + 1) as u32;
    for y in 0..h {
        let mut s: u32 = 0;
        for x in 0..(w + r) {
            if x < w {
                s += u32::from(src[y * w + x]);
            }
            if x >= 2 * r + 1 {
                s -= u32::from(src[y * w + x - 2 * r - 1]);
            }
            if x >= r {
                tmp[y * w + x - r] = s;
            }
        }
    }
    for x in 0..w {
        let mut s: u32 = 0;
        for y in 0..(h + r) {
            if y < h {
                s += tmp[y * w + x];
            }
            if y >= 2 * r + 1 {
                s -= tmp[(y - 2 * r - 1) * w + x];
            }
            if y >= r {
                out[(y - r) * w + x] = (s / (div * div)).min(255) as u8;
            }
        }
    }
    out
}

fn lerp(a: u8, b: u8, t: f32) -> f32 {
    f32::from(a) + (f32::from(b) - f32::from(a)) * t.clamp(0.0, 1.0)
}

/// Disegna il logo KIRITO alto `h` pixel fisici.
pub fn build_wordmark(h: usize, col: WordmarkColors) -> Wordmark {
    let (uw, uh) = wordmark_units();
    let s = h as f32 / uh;
    let w = (uw * s).ceil() as usize + 2;
    let pad = 20.0 * s;
    let map = |(x, y): (f32, f32), ox: f32| -> (f32, f32) {
        let yy = y + TOP_ROOM;
        (pad + (ox + x + SLANT * (uh - yy)) * s, yy * s)
    };
    let mut letters = vec![0u8; w * h];
    let mut blade = vec![0u8; w * h];
    let mut ox = 0.0f32;
    for (glyph, gw) in WORD {
        for shape in glyph.iter() {
            let contours: Vec<Vec<(f32, f32)>> =
                shape.iter().map(|poly| poly.iter().map(|&p| map(p, ox)).collect()).collect();
            rasterize(&contours, w, h, &mut letters);
        }
        ox += gw + LETTER_GAP;
    }
    rasterize(&[KATANA_BLADE.iter().map(|&p| map(p, 0.0)).collect()], w, h, &mut blade);
    rasterize(&[KATANA_GUARD.iter().map(|&p| map(p, 0.0)).collect()], w, h, &mut blade);

    let solid: Vec<u8> = letters.iter().zip(&blade).map(|(a, b)| (*a).max(*b)).collect();
    let r_out = ((2.2 * s * 1.6).round() as usize).max(1);
    let outline = box_blur(&solid, w, h, r_out).iter().map(|v| (u32::from(*v) * 4).min(255) as u8).collect::<Vec<_>>();
    let glow = box_blur(&solid, w, h, ((9.0 * s * 1.6).round() as usize).max(2));
    let d = ((2.0 * s * 1.6).round() as isize).max(1);

    let mut px = vec![0u32; w * h];
    let (top_y, bot_y) = (TOP_ROOM * s, (TOP_ROOM + 100.0) * s);
    for y in 0..h {
        let ty = ((y as f32 - top_y) / (bot_y - top_y)).clamp(0.0, 1.0);
        for x in 0..w {
            let i = y * w + x;
            // 1. alone esterno
            let ga = f32::from(glow[i]) / 255.0 * f32::from(col.glow.a) / 255.0 * 0.9;
            let (mut r, mut g, mut b, mut a) = (f32::from(col.glow.r), f32::from(col.glow.g), f32::from(col.glow.b), ga);
            // 2. contorno scuro
            let oa = f32::from(outline[i]) / 255.0 * f32::from(col.outline.a) / 255.0;
            if oa > 0.0 {
                let na = oa + a * (1.0 - oa);
                r = (f32::from(col.outline.r) * oa + r * a * (1.0 - oa)) / na.max(1e-4);
                g = (f32::from(col.outline.g) * oa + g * a * (1.0 - oa)) / na.max(1e-4);
                b = (f32::from(col.outline.b) * oa + b * a * (1.0 - oa)) / na.max(1e-4);
                a = na;
            }
            // 3. lettere: sfumatura verticale + rilievo (luce in alto a sinistra, ombra in basso a destra)
            let la = f32::from(letters[i]) / 255.0;
            let ba = f32::from(blade[i]) / 255.0;
            let fill_a = la.max(ba);
            if fill_a > 0.0 {
                let sample = |m: &Vec<u8>, dx: isize, dy: isize| -> f32 {
                    let xx = x as isize + dx;
                    let yy = y as isize + dy;
                    if xx < 0 || yy < 0 || xx >= w as isize || yy >= h as isize {
                        0.0
                    } else {
                        f32::from(m[yy as usize * w + xx as usize]) / 255.0
                    }
                };
                let (fr, fg, fb) = if ba > la {
                    // lama: acciaio chiaro con filo bianco
                    let edge = (sample(&blade, -d, -d) - 0.0).clamp(0.0, 1.0);
                    let e = 1.0 - edge;
                    (lerp(col.blade.r, 255, e), lerp(col.blade.g, 255, e), lerp(col.blade.b, 255, e))
                } else {
                    let mut cr = lerp(col.top.r, col.bottom.r, ty);
                    let mut cg = lerp(col.top.g, col.bottom.g, ty);
                    let mut cb = lerp(col.top.b, col.bottom.b, ty);
                    let hi = (la - sample(&letters, -d, -d)).max(0.0);
                    let sh = (la - sample(&letters, d, d)).max(0.0);
                    cr = cr + (255.0 - cr) * hi * 0.75 - cr * sh * 0.45;
                    cg = cg + (255.0 - cg) * hi * 0.75 - cg * sh * 0.45;
                    cb = cb + (255.0 - cb) * hi * 0.75 - cb * sh * 0.45;
                    (cr, cg, cb)
                };
                let na = fill_a + a * (1.0 - fill_a);
                r = (fr * fill_a + r * a * (1.0 - fill_a)) / na.max(1e-4);
                g = (fg * fill_a + g * a * (1.0 - fill_a)) / na.max(1e-4);
                b = (fb * fill_a + b * a * (1.0 - fill_a)) / na.max(1e-4);
                a = na;
            }
            let a8 = (a * 255.0).round().clamp(0.0, 255.0) as u32;
            if a8 > 0 {
                px[i] = (a8 << 24)
                    | ((r.clamp(0.0, 255.0) as u32) << 16)
                    | ((g.clamp(0.0, 255.0) as u32) << 8)
                    | (b.clamp(0.0, 255.0) as u32);
            }
        }
    }
    let letters_mask = letters.iter().zip(&blade).map(|(a, b)| (*a).max(*b)).collect();
    Wordmark { w, h, px, letters: letters_mask }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx_keys_round_trip() {
        for fx in ThemeFx::ALL {
            assert_eq!(ThemeFx::from_key(fx.key()), Some(fx));
        }
    }

    #[test]
    fn wordmark_has_ink_and_transparent_edges() {
        let wm = build_wordmark(80, WordmarkColors {
            top: Rgba::new(255, 255, 255, 255),
            bottom: Rgba::new(160, 100, 255, 255),
            blade: Rgba::new(220, 220, 255, 255),
            outline: Rgba::new(10, 6, 20, 230),
            glow: Rgba::new(160, 100, 255, 200),
        });
        assert!(wm.w > 200 && wm.h == 80);
        let ink = wm.letters.iter().filter(|v| **v > 128).count();
        assert!(ink > wm.w * wm.h / 10, "logo troppo vuoto: {ink}");
        assert_eq!(wm.px[0] >> 24, 0, "l'angolo deve essere trasparente");
    }

    #[test]
    fn perimeter_is_on_the_border() {
        for k in 0..50 {
            let (x, y, _, _) = perimeter_point(10.0, 20.0, 300.0, 400.0, 16.0, k as f32 / 50.0);
            assert!((9.0..=311.0).contains(&x) && (19.0..=421.0).contains(&y));
        }
    }
}
