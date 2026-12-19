//! KIRITO TRAINER sound engine with the synthesized KIRITO samurai soundset
//! (katana draw, bamboo woodblock, koto plucks, wind chimes, taiko).
//!
//! Uses a lightweight pure-Win32 `winmm.dll` (`waveOut`) polyphonic stereo mixer
//! at 44.1 kHz (zero external crate dependencies, zero audio clipping during fast
//! scrolling, sleeps with 0% CPU when idle).
//!
//! Automatically loads optional user-supplied PCM `.wav` overrides from
//! `<kiritoStuff>/Sounds/{focus_in,nav_up_down,nav_left_right,select,back,text_arrive,error}.wav`
//! and falls back to the built-in synthesized KIRITO soundset.

use std::f32::consts::TAU;
use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

/// All seven frontend cues used by original Kirito Trainer (`Menu.cpp` & `Game.cpp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum MenuSound {
    /// `HintCamSounds` / `"FocusIn"` — menu opened (F8 / RB+Left).
    FocusIn = 0,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"NAV_UP_DOWN"` — scroll up/down.
    NavUpDown = 1,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"NAV_LEFT_RIGHT"` — slider/texter step.
    NavLeftRight = 2,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"SELECT"` — confirm / toggle.
    Select = 3,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"BACK"` — submenu back / menu close.
    Back = 4,
    /// `Phone_SoundSet_Default` / `"Text_Arrive_Tone"` — bottom-left feed toast.
    TextArrive = 5,
    /// `HUD_FRONTEND_DEFAULT_SOUNDSET` / `"ERROR"` — invalid/locked feedback.
    Error = 6,
}

impl MenuSound {
    pub const COUNT: usize = 7;

    pub const fn file_stem(self) -> &'static str {
        match self {
            Self::FocusIn => "focus_in",
            Self::NavUpDown => "nav_up_down",
            Self::NavLeftRight => "nav_left_right",
            Self::Select => "select",
            Self::Back => "back",
            Self::TextArrive => "text_arrive",
            Self::Error => "error",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::FocusIn => "FocusIn (Menu Open)",
            Self::NavUpDown => "NAV_UP_DOWN (Scroll)",
            Self::NavLeftRight => "NAV_LEFT_RIGHT (Adjust)",
            Self::Select => "SELECT (Confirm)",
            Self::Back => "BACK (Cancel / Close)",
            Self::TextArrive => "Text_Arrive_Tone (Toast)",
            Self::Error => "ERROR (Denied)",
        }
    }
}

const SAMPLE_RATE: u32 = 44_100;
const CHANNELS: u16 = 2;
const CHUNK_FRAMES: usize = 512; // ~11.6 ms low-latency stereo slice
const NUM_BUFFERS: usize = 4;
const MAX_VOICES: usize = 8;
/// Close the WinMM `waveOut` handle cleanly after 20 seconds of complete silence so idle gameplay
/// carries zero active WinMM/MMCSS audio session overhead (reopens seamlessly on the next chime).
const IDLE_CLOSE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);
/// Subtle 0.72 ms fade-in ramp applied on the first chunk after a fresh `waveOutOpen` so even
/// custom user `.wav` files with a non-zero initial sample never click or pop on lazy reopen.
const REOPEN_FADE_FRAMES: usize = 32;

static SOUND_ENABLED: AtomicBool = AtomicBool::new(true);
/// Master volume scaled 0..=100.
static SOUND_VOLUME: AtomicU32 = AtomicU32::new(75);
/// True strictly while a live WinMM `HWAVEOUT` handle is open on the mixer thread.
static AUDIO_DEVICE_OPEN: AtomicBool = AtomicBool::new(false);

pub fn is_device_open() -> bool {
    AUDIO_DEVICE_OPEN.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    SOUND_ENABLED.store(on, Ordering::Relaxed);
    if !on
        && AUDIO_DEVICE_OPEN.load(Ordering::Relaxed)
        && let Some(engine) = ENGINE.get()
    {
        // Lock `queue` briefly before notifying so `mixer_thread` cannot miss the wake between
        // reading `SOUND_ENABLED` and entering `wait_timeout(IDLE_CLOSE_TIMEOUT)`.
        let _guard = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
        engine.wake.notify_one();
    }
}

pub fn is_enabled() -> bool {
    SOUND_ENABLED.load(Ordering::Relaxed)
}

pub fn set_volume(percent: u32) {
    let clamped = percent.min(100);
    SOUND_VOLUME.store(clamped, Ordering::Relaxed);
    if clamped == 0
        && AUDIO_DEVICE_OPEN.load(Ordering::Relaxed)
        && let Some(engine) = ENGINE.get()
    {
        let _guard = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
        engine.wake.notify_one();
    }
}

pub fn volume() -> u32 {
    SOUND_VOLUME.load(Ordering::Relaxed)
}

/// Triggers a Kirito frontend cue asynchronously on the polyphonic mixer.
pub fn play(sound: MenuSound) {
    if !SOUND_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let vol = SOUND_VOLUME.load(Ordering::Relaxed);
    if vol == 0 {
        return;
    }
    let gain = (vol as f32 / 100.0).clamp(0.0, 1.0);
    let engine = ENGINE.get_or_init(AudioEngine::start);
    engine.trigger(sound, gain);
}

/// Reloads custom `.wav` overrides from `<sounds_dir>` (e.g. `kiritoStuff/Sounds/`).
pub fn load_custom_bank(sounds_dir: &Path) {
    let engine = ENGINE.get_or_init(AudioEngine::start);
    let mut bank = engine.bank.lock().unwrap_or_else(|e| e.into_inner());
    let mut loaded = 0usize;
    for (idx, cue) in [
        MenuSound::FocusIn,
        MenuSound::NavUpDown,
        MenuSound::NavLeftRight,
        MenuSound::Select,
        MenuSound::Back,
        MenuSound::TextArrive,
        MenuSound::Error,
    ]
    .into_iter()
    .enumerate()
    {
        let path = sounds_dir.join(format!("{}.wav", cue.file_stem()));
        if let Ok(bytes) = std::fs::read(&path)
            && let Some(pcm) = decode_wav_stereo_f32(&bytes)
        {
            bank[idx] = pcm;
            loaded += 1;
        }
    }
    if loaded > 0 {
        tracing::info!(
            dir = %sounds_dir.display(),
            count = loaded,
            "Kirito loaded custom WAV frontend sound overrides"
        );
    }
}

struct Voice {
    cue: usize,
    pos: usize,
    gain: f32,
}

struct MixerQueue {
    voices: Vec<Voice>,
}

struct AudioEngine {
    bank: Mutex<[Vec<[f32; 2]>; MenuSound::COUNT]>,
    queue: Mutex<MixerQueue>,
    wake: Condvar,
}

static ENGINE: OnceLock<&'static AudioEngine> = OnceLock::new();

impl AudioEngine {
    fn start() -> &'static AudioEngine {
        let bank = [
            synth_focus_in(),
            synth_nav_up_down(),
            synth_nav_left_right(),
            synth_select(),
            synth_back(),
            synth_text_arrive(),
            synth_error(),
        ];
        let engine: &'static AudioEngine = Box::leak(Box::new(AudioEngine {
            bank: Mutex::new(bank),
            queue: Mutex::new(MixerQueue {
                voices: Vec::with_capacity(MAX_VOICES),
            }),
            wake: Condvar::new(),
        }));
        let _ = std::thread::Builder::new()
            .name("kirito-menu-audio".into())
            .spawn(move || mixer_thread(engine));
        engine
    }

    fn trigger(&self, sound: MenuSound, gain: f32) {
        let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
        if q.voices.len() >= MAX_VOICES {
            q.voices.remove(0);
        }
        q.voices.push(Voice {
            cue: sound as usize,
            pos: 0,
            gain,
        });
        self.wake.notify_one();
    }
}

// ---------------------------------------------------------------------------
// KIRITO soundset (44.1 kHz stereo, fully synthesized): samurai theme.
//   open   -> katana drawn from the saya (rising steel swish + ringing blade)
//   scroll -> bamboo woodblock "tok" (side step: higher tok + tiny steel tick)
//   select -> koto string pluck on the minor pentatonic, with a fifth shimmer
//   back   -> lower, softer koto pluck falling a fourth
//   toast  -> two wind-chime bell notes
//   error  -> muted double taiko hit
// ---------------------------------------------------------------------------

const SR: f32 = SAMPLE_RATE as f32;

/// Deterministic xorshift PRNG (repeatable noise for transients and string excitation).
fn next_noise(seed: &mut u32) -> f32 {
    let mut x = *seed;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *seed = x;
    ((x as i32) as f32) / (i32::MAX as f32)
}

fn silence(secs: f32) -> Vec<[f32; 2]> {
    vec![[0.0, 0.0]; (SR * secs) as usize]
}

/// Mixes `src` into `dst` at `offset_s` with `gain` and stereo `pan` (-1 left .. +1 right).
fn mix_into(dst: &mut [[f32; 2]], src: &[f32], offset_s: f32, gain: f32, pan: f32) {
    let off = (offset_s * SR) as usize;
    let gl = gain * (1.0 - pan.max(0.0));
    let gr = gain * (1.0 + pan.min(0.0));
    for (i, &v) in src.iter().enumerate() {
        if let Some(d) = dst.get_mut(off + i) {
            d[0] += v * gl;
            d[1] += v * gr;
        }
    }
}

/// Soft limiter so stacked layers never clip.
fn finish(mut out: Vec<[f32; 2]>, level: f32) -> Vec<[f32; 2]> {
    let n = out.len().max(1);
    for (i, s) in out.iter_mut().enumerate() {
        // 3 ms fade-out tail guard.
        let tail = ((n - i) as f32 / (SR * 0.003)).min(1.0);
        s[0] = (s[0] * level).tanh() * 0.92 * tail;
        s[1] = (s[1] * level).tanh() * 0.92 * tail;
    }
    out
}

/// Karplus-Strong plucked string (koto-like): bright attack, warm decay.
fn pluck(freq: f32, secs: f32, brightness: f32, decay: f32, seed: u32) -> Vec<f32> {
    let n = (SR * secs) as usize;
    let len = (SR / freq).round().max(2.0) as usize;
    let mut seed = seed;
    let mut line: Vec<f32> = (0..len).map(|_| next_noise(&mut seed)).collect();
    // Pre-filter the excitation: lower brightness = rounder pick.
    for _ in 0..((1.0 - brightness) * 4.0) as usize {
        let first = line[0];
        for i in 0..len - 1 {
            line[i] = 0.5 * (line[i] + line[i + 1]);
        }
        line[len - 1] = 0.5 * (line[len - 1] + first);
    }
    let mut out = Vec::with_capacity(n);
    let mut idx = 0usize;
    let mut prev = 0.0f32;
    for i in 0..n {
        let cur = line[idx];
        let next = line[(idx + 1) % len];
        line[idx] = decay * (0.5 * (cur + next));
        // DC-blocked output with a tiny attack ramp.
        let y = cur - prev * 0.995;
        prev = cur;
        let att = (i as f32 / (SR * 0.0015)).min(1.0);
        out.push(y * att);
        idx = (idx + 1) % len;
    }
    out
}

/// Inharmonic bell / wind-chime partials.
fn bell(freq: f32, secs: f32, decay: f32) -> Vec<f32> {
    const PARTIALS: [(f32, f32, f32); 5] = [
        (1.00, 1.00, 1.0),
        (2.76, 0.45, 1.7),
        (5.40, 0.22, 2.6),
        (8.93, 0.10, 3.8),
        (0.50, 0.18, 0.7),
    ];
    let n = (SR * secs) as usize;
    let mut out = vec![0.0f32; n];
    for &(ratio, amp, dk) in &PARTIALS {
        let mut ph = 0.0f32;
        let step = TAU * freq * ratio / SR;
        for (i, o) in out.iter_mut().enumerate() {
            let t = i as f32 / SR;
            ph += step;
            *o += ph.sin() * amp * (-t * decay * dk).exp();
        }
    }
    for (i, o) in out.iter_mut().enumerate() {
        *o *= (i as f32 / (SR * 0.002)).min(1.0) * 0.45;
    }
    out
}

/// Two-pole resonant band-pass over noise: woodblock / bamboo body.
fn wood_tok(freq: f32, secs: f32, q_decay: f32, seed: u32) -> Vec<f32> {
    let n = (SR * secs) as usize;
    let mut out = Vec::with_capacity(n);
    let mut seed = seed;
    let mut ph = 0.0f32;
    let mut y1 = 0.0f32;
    let mut y2 = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        // Slight pitch drop gives the hollow "tok".
        let f = freq * (1.0 + 0.18 * (-t * 160.0).exp());
        ph += TAU * f / SR;
        let excite = next_noise(&mut seed) * (-t * 900.0).exp();
        let w = TAU * f / SR;
        let r = (-q_decay / SR).exp();
        let y = excite * 0.35 + 2.0 * r * w.cos() * y1 - r * r * y2;
        y2 = y1;
        y1 = y;
        let tone = ph.sin() * (-t * q_decay).exp() * 0.55;
        out.push((y * 0.6 + tone) * (t / 0.0008).min(1.0));
    }
    out
}

/// Menu open: katana drawn from the saya.
fn synth_focus_in() -> Vec<[f32; 2]> {
    let secs = 0.42;
    let mut out = silence(secs);
    let n = out.len();
    let mut seed = 0x6B17_1337u32;
    let (mut lp, mut bp_lo) = (0.0f32, 0.0f32);
    // Rising filtered-noise swish (steel sliding on the mouth of the scabbard).
    let mut swish = vec![0.0f32; n];
    for (i, s) in swish.iter_mut().enumerate() {
        let t = i as f32 / SR;
        let cutoff = 0.04 + 0.55 * (t / 0.16).min(1.0);
        let raw = next_noise(&mut seed);
        lp += cutoff * (raw - lp);
        bp_lo += 0.02 * (lp - bp_lo);
        let env = (t / 0.10).min(1.0).powf(1.5) * (-((t - 0.10).max(0.0)) * 26.0).exp();
        *s = (lp - bp_lo) * env * 0.9;
    }
    mix_into(&mut out, &swish, 0.0, 0.55, -0.25);
    // Ringing blade at the end of the draw: high inharmonic steel partials.
    let ring = bell(1568.0, secs - 0.11, 5.5);
    mix_into(&mut out, &ring, 0.11, 0.55, 0.2);
    let shimmer = bell(3136.0 * 1.003, secs - 0.115, 8.0);
    mix_into(&mut out, &shimmer, 0.115, 0.22, 0.45);
    // Low body pluck to ground it.
    let body = pluck(196.0, secs - 0.10, 0.5, 0.996, 0x51A7_9C31);
    mix_into(&mut out, &body, 0.10, 0.30, 0.0);
    finish(out, 1.15)
}

/// Scroll up/down: bamboo woodblock tok.
fn synth_nav_up_down() -> Vec<[f32; 2]> {
    let secs = 0.045;
    let mut out = silence(secs);
    let tok = wood_tok(1150.0, secs, 210.0, 0x1B87_3593);
    mix_into(&mut out, &tok, 0.0, 0.40, -0.06);
    finish(out, 1.0)
}

/// Slider step: higher tok + tiny steel tick.
fn synth_nav_left_right() -> Vec<[f32; 2]> {
    let secs = 0.045;
    let mut out = silence(secs);
    let tok = wood_tok(1520.0, secs, 240.0, 0x9E37_79B9);
    mix_into(&mut out, &tok, 0.0, 0.52, 0.08);
    let tick = bell(4180.0, secs, 70.0);
    mix_into(&mut out, &tick, 0.0, 0.16, 0.3);
    finish(out, 1.0)
}

/// Confirm / toggle: koto pluck (E5) with a fifth (B5) shimmer.
fn synth_select() -> Vec<[f32; 2]> {
    let secs = 0.24;
    let mut out = silence(secs);
    let main = pluck(659.25, secs, 0.85, 0.993, 0xC2B2_AE35);
    mix_into(&mut out, &main, 0.0, 0.85, -0.1);
    let fifth = pluck(987.77, secs - 0.012, 0.7, 0.990, 0x27D4_EB2F);
    mix_into(&mut out, &fifth, 0.012, 0.42, 0.25);
    finish(out, 1.1)
}

/// Back / close: softer, lower pluck (A4 falling to E4).
fn synth_back() -> Vec<[f32; 2]> {
    let secs = 0.20;
    let mut out = silence(secs);
    let a = pluck(440.0, secs, 0.45, 0.990, 0x85EB_CA6B);
    mix_into(&mut out, &a, 0.0, 0.85, 0.1);
    let e = pluck(329.63, secs - 0.035, 0.40, 0.991, 0x165667B1);
    mix_into(&mut out, &e, 0.035, 0.95, -0.1);
    finish(out, 1.05)
}

/// Notification: two wind-chime bell notes (D6 then A6).
fn synth_text_arrive() -> Vec<[f32; 2]> {
    let secs = 0.55;
    let mut out = silence(secs);
    let d6 = bell(1174.66, secs, 6.0);
    mix_into(&mut out, &d6, 0.0, 0.62, -0.35);
    let a6 = bell(1760.0, secs - 0.085, 6.5);
    mix_into(&mut out, &a6, 0.085, 0.55, 0.35);
    finish(out, 1.0)
}

/// Error: muted double taiko hit.
fn synth_error() -> Vec<[f32; 2]> {
    let secs = 0.26;
    let mut out = silence(secs);
    let hit = |f0: f32, seed: u32| -> Vec<f32> {
        let n = (SR * 0.14) as usize;
        let mut seed = seed;
        let mut ph = 0.0f32;
        let mut lp = 0.0f32;
        (0..n)
            .map(|i| {
                let t = i as f32 / SR;
                ph += TAU * f0 * (1.0 + 0.6 * (-t * 45.0).exp()) / SR;
                lp += 0.12 * (next_noise(&mut seed) - lp);
                let skin = lp * (-t * 70.0).exp() * 0.8;
                ((ph.sin() * 1.3).tanh() * (-t * 22.0).exp() + skin) * (t / 0.001).min(1.0)
            })
            .collect()
    };
    mix_into(&mut out, &hit(92.0, 0x3C6E_F372), 0.0, 0.52, -0.08);
    mix_into(&mut out, &hit(82.0, 0xA54F_F53A), 0.095, 0.48, 0.08);
    finish(out, 1.25)
}

// ---------------------------------------------------------------------------
// Minimal PCM WAV decoder for optional custom `kiritoStuff/Sounds/*.wav`
// ---------------------------------------------------------------------------

fn decode_wav_stereo_f32(bytes: &[u8]) -> Option<Vec<[f32; 2]>> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12usize;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits_per_sample = 0u16;
    let mut audio_fmt = 0u16;
    let mut data: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        pos += 8;
        if pos + size > bytes.len() {
            break;
        }
        let chunk = &bytes[pos..pos + size];
        if id == b"fmt " && chunk.len() >= 16 {
            audio_fmt = u16::from_le_bytes([chunk[0], chunk[1]]);
            channels = u16::from_le_bytes([chunk[2], chunk[3]]);
            sample_rate = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
            bits_per_sample = u16::from_le_bytes([chunk[14], chunk[15]]);
        } else if id == b"data" {
            data = Some(chunk);
        }
        pos += size + (size & 1);
    }

    let raw = data?;
    if sample_rate == 0 || (channels != 1 && channels != 2) {
        return None;
    }
    let ch = channels as usize;
    let frames: Vec<[f32; 2]> = match (audio_fmt, bits_per_sample) {
        (1, 16) => {
            let step = ch * 2;
            raw.chunks_exact(step)
                .map(|f| {
                    let l = i16::from_le_bytes([f[0], f[1]]) as f32 / 32768.0;
                    let r = if ch == 2 {
                        i16::from_le_bytes([f[2], f[3]]) as f32 / 32768.0
                    } else {
                        l
                    };
                    [l, r]
                })
                .collect()
        }
        (1, 8) => raw
            .chunks_exact(ch)
            .map(|f| {
                let l = (f[0] as f32 - 128.0) / 128.0;
                let r = if ch == 2 { (f[1] as f32 - 128.0) / 128.0 } else { l };
                [l, r]
            })
            .collect(),
        (3, 32) => {
            let step = ch * 4;
            raw.chunks_exact(step)
                .map(|f| {
                    let l = f32::from_le_bytes([f[0], f[1], f[2], f[3]]).clamp(-1.0, 1.0);
                    let r = if ch == 2 {
                        f32::from_le_bytes([f[4], f[5], f[6], f[7]]).clamp(-1.0, 1.0)
                    } else {
                        l
                    };
                    [l, r]
                })
                .collect()
        }
        _ => return None,
    };

    if frames.is_empty() {
        return None;
    }
    if sample_rate == SAMPLE_RATE {
        return Some(frames);
    }
    // Linear resample to 44.1 kHz.
    let ratio = sample_rate as f64 / SAMPLE_RATE as f64;
    let out_len = ((frames.len() as f64) / ratio).round().max(1.0) as usize;
    let mut resampled = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src = i as f64 * ratio;
        let idx = (src as usize).min(frames.len() - 1);
        let next = (idx + 1).min(frames.len() - 1);
        let frac = (src - idx as f64) as f32;
        let l = frames[idx][0] + (frames[next][0] - frames[idx][0]) * frac;
        let r = frames[idx][1] + (frames[next][1] - frames[idx][1]) * frac;
        resampled.push([l, r]);
    }
    Some(resampled)
}

// ---------------------------------------------------------------------------
// Pure Win32 `System32\winmm.dll` waveOut polyphonic output thread
// (100% dynamically resolved from System32 — ZERO static `WINMM.dll` PE import
// so third-party `winmm.dll` mods / ASI loaders in `bin\` NEVER break `dxgi.dll`!)
// ---------------------------------------------------------------------------

type HWAVEOUT = *mut c_void;
const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
const WAVE_FORMAT_PCM: u16 = 1;
const WHDR_DONE: u32 = 0x0000_0001;

#[repr(C)]
struct WaveFormatEx {
    format_tag: u16,
    channels: u16,
    samples_per_sec: u32,
    avg_bytes_per_sec: u32,
    block_align: u16,
    bits_per_sample: u16,
    cb_size: u16,
}

#[repr(C)]
struct WaveHdr {
    lp_data: *mut i16,
    dw_buffer_length: u32,
    dw_bytes_recorded: u32,
    dw_user: usize,
    dw_flags: u32,
    dw_loops: u32,
    lp_next: *mut WaveHdr,
    reserved: usize,
}

type WaveOutOpenFn = unsafe extern "system" fn(
    *mut HWAVEOUT,
    u32,
    *const WaveFormatEx,
    usize,
    usize,
    u32,
) -> u32;
type WaveOutHeaderFn = unsafe extern "system" fn(HWAVEOUT, *mut WaveHdr, u32) -> u32;
type WaveOutHandleFn = unsafe extern "system" fn(HWAVEOUT) -> u32;
type GetSystemDirectoryWFn = unsafe extern "system" fn(*mut u16, u32) -> u32;

#[derive(Clone, Copy)]
struct WaveOutApi {
    open: WaveOutOpenFn,
    prepare_header: WaveOutHeaderFn,
    write: WaveOutHeaderFn,
    unprepare_header: WaveOutHeaderFn,
    reset: WaveOutHandleFn,
    close: WaveOutHandleFn,
}

/// Loads genuine `%SystemRoot%\System32\winmm.dll` directly (bypassing any partial third-party
/// `winmm.dll` proxy or ASI loader dropped next to the host `.exe`!) and caches the handle.
pub(crate) fn load_system32_winmm() -> *mut c_void {
    static SYS_WINMM: OnceLock<usize> = OnceLock::new();
    let raw = *SYS_WINMM.get_or_init(|| unsafe {
        use windows_sys::Win32::System::LibraryLoader::{
            GetModuleHandleA, GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
            LoadLibraryW,
        };
        const WINMM_W: &[u16] = &[
            b'w' as u16, b'i' as u16, b'n' as u16, b'm' as u16, b'm' as u16, b'.' as u16,
            b'd' as u16, b'l' as u16, b'l' as u16, 0,
        ];
        let h = LoadLibraryExW(
            WINMM_W.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if !h.is_null() {
            return h as usize;
        }
        // Fallback: build explicit `<System32>\winmm.dll` path via `kernel32!GetSystemDirectoryW`.
        let k32 = GetModuleHandleA(b"kernel32.dll\0".as_ptr());
        if !k32.is_null()
            && let Some(get_sys_dir_raw) = GetProcAddress(k32, b"GetSystemDirectoryW\0".as_ptr())
        {
            let get_sys_dir: GetSystemDirectoryWFn = std::mem::transmute(get_sys_dir_raw);
            let mut sys_buf = [0u16; 512];
            let n = get_sys_dir(sys_buf.as_mut_ptr(), sys_buf.len() as u32) as usize;
            if n > 0 && n < sys_buf.len() - 12 {
                let mut full: Vec<u16> = Vec::with_capacity(n + 12);
                full.extend_from_slice(&sys_buf[..n]);
                if full.last().copied() != Some(b'\\' as u16) {
                    full.push(b'\\' as u16);
                }
                full.extend_from_slice(WINMM_W);
                let fh = LoadLibraryW(full.as_ptr());
                if !fh.is_null() {
                    return fh as usize;
                }
            }
        }
        0
    });
    raw as *mut c_void
}

fn wave_out_api() -> Option<WaveOutApi> {
    static API: OnceLock<Option<WaveOutApi>> = OnceLock::new();
    *API.get_or_init(|| unsafe {
        use windows_sys::Win32::System::LibraryLoader::GetProcAddress;
        let h = load_system32_winmm();
        if h.is_null() {
            return None;
        }
        let open = GetProcAddress(h, b"waveOutOpen\0".as_ptr())?;
        let prepare_header = GetProcAddress(h, b"waveOutPrepareHeader\0".as_ptr())?;
        let write = GetProcAddress(h, b"waveOutWrite\0".as_ptr())?;
        let unprepare_header = GetProcAddress(h, b"waveOutUnprepareHeader\0".as_ptr())?;
        let reset = GetProcAddress(h, b"waveOutReset\0".as_ptr())?;
        let close = GetProcAddress(h, b"waveOutClose\0".as_ptr())?;
        Some(WaveOutApi {
            open: std::mem::transmute::<unsafe extern "system" fn() -> isize, WaveOutOpenFn>(open),
            prepare_header: std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                WaveOutHeaderFn,
            >(prepare_header),
            write: std::mem::transmute::<unsafe extern "system" fn() -> isize, WaveOutHeaderFn>(
                write,
            ),
            unprepare_header: std::mem::transmute::<
                unsafe extern "system" fn() -> isize,
                WaveOutHeaderFn,
            >(unprepare_header),
            reset: std::mem::transmute::<unsafe extern "system" fn() -> isize, WaveOutHandleFn>(
                reset,
            ),
            close: std::mem::transmute::<unsafe extern "system" fn() -> isize, WaveOutHandleFn>(
                close,
            ),
        })
    })
}

#[inline]
fn apply_reopen_fade_in(mix: &mut [[f32; 2]; CHUNK_FRAMES]) {
    let n = REOPEN_FADE_FRAMES.min(CHUNK_FRAMES);
    for (i, frame) in mix.iter_mut().take(n).enumerate() {
        let gain = (i as f32 + 1.0) / (n as f32);
        frame[0] *= gain;
        frame[1] *= gain;
    }
}

fn close_wave_out_clean(
    handle: &mut HWAVEOUT,
    headers: &mut [Box<WaveHdr>],
    prepared: &mut [bool; NUM_BUFFERS],
) {
    if handle.is_null() {
        return;
    }
    // Tail-silence chunks (~23 ms of pure zeros) were already queued after the last active voice;
    // wait briefly for every prepared buffer to finish playback (`WHDR_DONE`) so `waveOutClose`
    // is 100% click/pop-free without cutting off any decaying envelope.
    let mut all_done = true;
    for _ in 0..24 {
        all_done = headers
            .iter()
            .enumerate()
            .all(|(i, h)| !prepared[i] || (h.dw_flags & WHDR_DONE) != 0);
        if all_done {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    // SAFETY: valid open `HWAVEOUT` handle owned exclusively by this mixer thread.
    if let Some(api) = wave_out_api() {
        unsafe {
            if !all_done {
                let _ = (api.reset)(*handle);
            }
            for (i, hdr) in headers.iter_mut().enumerate() {
                if prepared[i] {
                    let _ = (api.unprepare_header)(*handle, &mut **hdr, size_of::<WaveHdr>() as u32);
                    prepared[i] = false;
                }
                hdr.dw_flags = WHDR_DONE;
            }
            let _ = (api.close)(*handle);
        }
    }
    *handle = std::ptr::null_mut();
    AUDIO_DEVICE_OPEN.store(false, Ordering::Release);
}

fn mixer_thread(engine: &'static AudioEngine) {
    let wfx = WaveFormatEx {
        format_tag: WAVE_FORMAT_PCM,
        channels: CHANNELS,
        samples_per_sec: SAMPLE_RATE,
        avg_bytes_per_sec: SAMPLE_RATE * u32::from(CHANNELS) * 2,
        block_align: CHANNELS * 2,
        bits_per_sample: 16,
        cb_size: 0,
    };

    // Lazy device open: keep `handle == null` until the first chime actually fires (zero audio
    // session overhead on boot & after `IDLE_CLOSE_TIMEOUT` of silence!).
    let mut handle: HWAVEOUT = std::ptr::null_mut();
    let mut open_warned = false;

    let mut pcm_bufs: Vec<Box<[i16; CHUNK_FRAMES * 2]>> = (0..NUM_BUFFERS)
        .map(|_| Box::new([0i16; CHUNK_FRAMES * 2]))
        .collect();
    let mut headers: Vec<Box<WaveHdr>> = pcm_bufs
        .iter_mut()
        .map(|buf| {
            Box::new(WaveHdr {
                lp_data: buf.as_mut_ptr(),
                dw_buffer_length: (CHUNK_FRAMES * 2 * size_of::<i16>()) as u32,
                dw_bytes_recorded: 0,
                dw_user: 0,
                dw_flags: WHDR_DONE,
                dw_loops: 0,
                lp_next: std::ptr::null_mut(),
                reserved: 0,
            })
        })
        .collect();
    let mut prepared = [false; NUM_BUFFERS];

    let mut next_slot = 0usize;
    let mut tail_silence = 0u8;
    let mut fresh_open = false;

    loop {
        // Sleep with 0% CPU when idle; if `waveOut` is open, release it cleanly after 20s idle.
        {
            let mut q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
            while q.voices.is_empty() && tail_silence == 0 {
                if handle.is_null() {
                    q = engine.wake.wait(q).unwrap_or_else(|e| e.into_inner());
                } else if !SOUND_ENABLED.load(Ordering::Relaxed)
                    || SOUND_VOLUME.load(Ordering::Relaxed) == 0
                {
                    // Sound disabled or muted: close `HWAVEOUT` immediately instead of waiting 20s!
                    drop(q);
                    close_wave_out_clean(&mut handle, &mut headers, &mut prepared);
                    next_slot = 0;
                    fresh_open = false;
                    q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
                } else {
                    let (next_q, wait_res) = engine
                        .wake
                        .wait_timeout(q, IDLE_CLOSE_TIMEOUT)
                        .unwrap_or_else(|e| e.into_inner());
                    q = next_q;
                    let muted = !SOUND_ENABLED.load(Ordering::Relaxed)
                        || SOUND_VOLUME.load(Ordering::Relaxed) == 0;
                    if (wait_res.timed_out() || muted) && q.voices.is_empty() && tail_silence == 0 {
                        drop(q);
                        close_wave_out_clean(&mut handle, &mut headers, &mut prepared);
                        next_slot = 0;
                        fresh_open = false;
                        q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
                    }
                }
            }
        }

        // Lazily resolve System32\winmm.dll and open `waveOut` on demand (graceful silent no-op if unavailable).
        let Some(api) = wave_out_api() else {
            if !open_warned {
                open_warned = true;
                tracing::warn!("Kirito audio: System32\\winmm.dll unavailable (running in silent mode)");
            }
            let mut q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
            q.voices.clear();
            tail_silence = 0;
            continue;
        };
        if handle.is_null() {
            // SAFETY: standard `waveOutOpen` resolved from System32\winmm.dll with valid PCM format descriptor.
            let res = unsafe { (api.open)(&mut handle, WAVE_MAPPER, &wfx, 0, 0, 0) };
            if res != 0 || handle.is_null() {
                handle = std::ptr::null_mut();
                if !open_warned {
                    open_warned = true;
                    tracing::warn!(
                        code = res,
                        "Kirito audio: waveOutOpen unavailable (silent mode until audio device available)"
                    );
                }
                let mut q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
                q.voices.clear();
                tail_silence = 0;
                continue;
            }
            open_warned = false;
            AUDIO_DEVICE_OPEN.store(true, Ordering::Release);
            next_slot = 0;
            fresh_open = true;
        }

        // Wait briefly for the ring slot to finish playback before refilling.
        let hdr = &mut *headers[next_slot];
        while prepared[next_slot] && (hdr.dw_flags & WHDR_DONE) == 0 {
            std::thread::sleep(std::time::Duration::from_millis(3));
        }
        if prepared[next_slot] {
            // SAFETY: header finished playing (`WHDR_DONE`).
            unsafe {
                let _ = (api.unprepare_header)(handle, hdr, size_of::<WaveHdr>() as u32);
            }
            prepared[next_slot] = false;
        }

        // Mix active polyphonic voices into this stereo chunk.
        let mut mix = [[0.0f32; 2]; CHUNK_FRAMES];
        let active_any = {
            let bank = engine.bank.lock().unwrap_or_else(|e| e.into_inner());
            let mut q = engine.queue.lock().unwrap_or_else(|e| e.into_inner());
            for voice in &mut q.voices {
                let clip = &bank[voice.cue];
                let avail = clip.len().saturating_sub(voice.pos).min(CHUNK_FRAMES);
                for i in 0..avail {
                    let s = clip[voice.pos + i];
                    mix[i][0] += s[0] * voice.gain;
                    mix[i][1] += s[1] * voice.gain;
                }
                voice.pos += avail;
            }
            q.voices.retain(|v| v.pos < bank[v.cue].len());
            !q.voices.is_empty()
        };

        if fresh_open {
            apply_reopen_fade_in(&mut mix);
            fresh_open = false;
        }

        if active_any {
            tail_silence = 2;
        } else {
            tail_silence = tail_silence.saturating_sub(1);
        }

        let buf = &mut *pcm_bufs[next_slot];
        for i in 0..CHUNK_FRAMES {
            // Soft-limit polyphonic peaks so rapid scrolling never clips harshly.
            let l = (mix[i][0].tanh() * 32767.0) as i16;
            let r = (mix[i][1].tanh() * 32767.0) as i16;
            buf[i * 2] = l;
            buf[i * 2 + 1] = r;
        }

        hdr.dw_flags = 0;
        // SAFETY: valid device handle, pinned boxed buffer & header.
        unsafe {
            if (api.prepare_header)(handle, hdr, size_of::<WaveHdr>() as u32) == 0 {
                prepared[next_slot] = true;
                let _ = (api.write)(handle, hdr, size_of::<WaveHdr>() as u32);
            }
        }
        next_slot = (next_slot + 1) % NUM_BUFFERS;
    }

    #[allow(unreachable_code)]
    close_wave_out_clean(&mut handle, &mut headers, &mut prepared);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes the KIRITO soundset as 16-bit WAVs to `KIRITO_SOUND_DIR` and prints stats.
    /// `cargo test --lib kirito_soundset_export -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn kirito_soundset_export() {
        let Ok(dir) = std::env::var("KIRITO_SOUND_DIR") else {
            return;
        };
        std::fs::create_dir_all(&dir).expect("dir");
        let clips = [
            (MenuSound::FocusIn, synth_focus_in()),
            (MenuSound::NavUpDown, synth_nav_up_down()),
            (MenuSound::NavLeftRight, synth_nav_left_right()),
            (MenuSound::Select, synth_select()),
            (MenuSound::Back, synth_back()),
            (MenuSound::TextArrive, synth_text_arrive()),
            (MenuSound::Error, synth_error()),
        ];
        for (cue, clip) in clips {
            let data: Vec<u8> = clip
                .iter()
                .flat_map(|s| s.iter())
                .flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())
                .collect();
            let mut wav = Vec::with_capacity(44 + data.len());
            wav.extend_from_slice(b"RIFF");
            wav.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
            wav.extend_from_slice(b"WAVEfmt ");
            wav.extend_from_slice(&16u32.to_le_bytes());
            wav.extend_from_slice(&1u16.to_le_bytes());
            wav.extend_from_slice(&2u16.to_le_bytes());
            wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
            wav.extend_from_slice(&(SAMPLE_RATE * 4).to_le_bytes());
            wav.extend_from_slice(&4u16.to_le_bytes());
            wav.extend_from_slice(&16u16.to_le_bytes());
            wav.extend_from_slice(b"data");
            wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
            wav.extend_from_slice(&data);
            let path = std::path::Path::new(&dir).join(format!("{}.wav", cue.file_stem()));
            std::fs::write(&path, wav).expect("write wav");
            let peak = clip.iter().flat_map(|s| s.iter()).fold(0.0f32, |m, v| m.max(v.abs()));
            let rms = (clip.iter().map(|s| s[0] * s[0] + s[1] * s[1]).sum::<f32>()
                / (clip.len() as f32 * 2.0))
                .sqrt();
            println!(
                "{:<16} {:>4} ms  peak {:.2}  rms {:.3}",
                cue.file_stem(),
                clip.len() * 1000 / SAMPLE_RATE as usize,
                peak,
                rms
            );
        }
    }

    #[test]
    fn all_synthesized_cues_are_nonempty_and_bounded() {
        let clips = [
            synth_focus_in(),
            synth_nav_up_down(),
            synth_nav_left_right(),
            synth_select(),
            synth_back(),
            synth_text_arrive(),
            synth_error(),
        ];
        for (i, clip) in clips.iter().enumerate() {
            assert!(!clip.is_empty(), "clip {i} empty");
            let peak = clip
                .iter()
                .flat_map(|s| s.iter())
                .fold(0.0f32, |m, &v| m.max(v.abs()));
            assert!(peak > 0.05 && peak <= 1.0, "clip {i} peak out of range: {peak}");
        }
    }

    #[test]
    fn reopen_fade_in_ramps_smoothly_and_preserves_steady_body() {
        let mut mix = [[0.8f32, -0.6f32]; CHUNK_FRAMES];
        apply_reopen_fade_in(&mut mix);
        assert!(mix[0][0].abs() < 0.05 && mix[0][1].abs() < 0.05, "sample 0 starts near zero");
        assert!(mix[REOPEN_FADE_FRAMES / 2][0] > mix[0][0], "ramp increases monotonically");
        assert!((mix[REOPEN_FADE_FRAMES - 1][0] - 0.8).abs() < 1e-6);
        assert!((mix[REOPEN_FADE_FRAMES][0] - 0.8).abs() < 1e-6);
        assert!((mix[CHUNK_FRAMES - 1][1] + 0.6).abs() < 1e-6);
    }

    #[test]
    fn close_wave_out_clean_is_noop_on_null_handle() {
        let mut handle: HWAVEOUT = std::ptr::null_mut();
        let mut headers: Vec<Box<WaveHdr>> = Vec::new();
        let mut prepared = [false; NUM_BUFFERS];
        close_wave_out_clean(&mut handle, &mut headers, &mut prepared);
        assert!(handle.is_null());
        assert_eq!(prepared, [false; NUM_BUFFERS]);
        assert!(IDLE_CLOSE_TIMEOUT >= std::time::Duration::from_secs(10));
        assert!((1..CHUNK_FRAMES).contains(&REOPEN_FADE_FRAMES));
    }

    #[test]
    fn system32_winmm_waveout_resolves_dynamically_without_static_import() {
        let h = load_system32_winmm();
        assert!(!h.is_null(), "System32\\winmm.dll must load dynamically");
        let api = wave_out_api().expect("all 6 waveOut* entrypoints must resolve from System32\\winmm.dll");
        assert_ne!(api.open as usize, 0);
        assert_ne!(api.prepare_header as usize, 0);
        assert_ne!(api.write as usize, 0);
        assert_ne!(api.unprepare_header as usize, 0);
        assert_ne!(api.reset as usize, 0);
        assert_ne!(api.close as usize, 0);
    }
}
