//! KIRITO animated assets: samurai header banner and katana -> K logo.
//!
//! The `.kanim` files are produced by `tools/make-kirito-assets.ps1` and embedded in the DLL.
//! Each frame is BGRA (straight alpha), XOR-ed with the previous frame and raw-deflated, so the
//! static parts of the animation cost almost nothing. Playback decodes at most ONE frame per call
//! (a single ~1 ms inflate), so reopening the menu after a long pause never causes a hitch.

use std::time::{Duration, Instant};

pub static BANNER_KANIM: &[u8] = include_bytes!("../assets/kirito/banner.kanim");
pub static LOGO_KANIM: &[u8] = include_bytes!("../assets/kirito/logo.kanim");

struct FrameRef {
    delay: Duration,
    off: usize,
    len: usize,
}

pub struct KAnim {
    data: &'static [u8],
    w: usize,
    h: usize,
    frames: Vec<FrameRef>,
    /// Index of the frame currently held in `bgra` / `argb`.
    cur: Option<usize>,
    next_due: Option<Instant>,
    bgra: Vec<u8>,
    delta: Vec<u8>,
    argb: Vec<u32>,
    broken: bool,
}

impl KAnim {
    pub fn parse(data: &'static [u8]) -> Option<Self> {
        if data.len() < 12 || &data[..4] != b"KAN1" {
            return None;
        }
        let rd16 = |o: usize| u16::from_le_bytes([data[o], data[o + 1]]) as usize;
        let w = rd16(4);
        let h = rd16(6);
        let count = rd16(8);
        if w == 0 || h == 0 || count == 0 || w > 4096 || h > 4096 {
            return None;
        }
        let mut frames = Vec::with_capacity(count);
        let mut pos = 12usize;
        for _ in 0..count {
            if pos + 8 > data.len() {
                return None;
            }
            let delay_ms = rd16(pos).max(10) as u64;
            let len = u32::from_le_bytes(data[pos + 4..pos + 8].try_into().ok()?) as usize;
            let off = pos + 8;
            if off.checked_add(len)? > data.len() {
                return None;
            }
            frames.push(FrameRef { delay: Duration::from_millis(delay_ms), off, len });
            pos = off + len;
        }
        Some(Self {
            data,
            w,
            h,
            frames,
            cur: None,
            next_due: None,
            bgra: vec![0u8; w * h * 4],
            delta: vec![0u8; w * h * 4],
            argb: vec![0u32; w * h],
            broken: false,
        })
    }

    pub fn width(&self) -> usize {
        self.w
    }

    pub fn height(&self) -> usize {
        self.h
    }

    /// Indice del fotogramma decodificato adesso.
    pub fn current(&self) -> Option<usize> {
        self.cur
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// Decodifica il fotogramma `idx` (per esportazioni, es. l'icona dell'installer).
    pub fn frame_at(&mut self, idx: usize) -> Option<&[u32]> {
        let idx = idx.min(self.frames.len().saturating_sub(1));
        if self.cur != Some(idx) && !self.apply(idx) {
            return None;
        }
        Some(&self.argb)
    }

    /// Returns the frame to show at `now` as `0xAA_RR_GG_BB` straight-alpha pixels.
    /// With `animate == false` the first frame is shown and held.
    pub fn frame(&mut self, now: Instant, animate: bool) -> Option<&[u32]> {
        if self.broken {
            return None;
        }
        let target = match self.cur {
            None => 0,
            Some(c) if !animate => {
                if c == 0 {
                    return Some(&self.argb);
                }
                0
            }
            Some(c) => {
                let due = self.next_due.unwrap_or(now);
                if now < due {
                    return Some(&self.argb);
                }
                (c + 1) % self.frames.len()
            }
        };
        if !self.apply(target) {
            self.broken = true;
            return None;
        }
        let delay = self.frames[target].delay;
        // Re-anchor to `now` after long gaps (menu closed) instead of fast-forwarding.
        self.next_due = Some(match self.next_due {
            Some(prev) if now.saturating_duration_since(prev) < delay => prev + delay,
            _ => now + delay,
        });
        Some(&self.argb)
    }

    /// Moves the decoded buffer to frame `idx` (either the next frame, or frame 0 from scratch).
    fn apply(&mut self, idx: usize) -> bool {
        if idx == 0 {
            self.bgra.fill(0);
        } else if self.cur != Some(idx - 1) {
            // Only sequential stepping is supported; restart from the key frame.
            return self.apply(0) && (1..=idx).all(|i| self.apply_delta(i));
        }
        if !self.apply_delta(idx) {
            return false;
        }
        true
    }

    fn apply_delta(&mut self, idx: usize) -> bool {
        if idx == 0 {
            self.bgra.fill(0);
        }
        let f = &self.frames[idx];
        let src = &self.data[f.off..f.off + f.len];
        if !inflate_raw(src, &mut self.delta) {
            return false;
        }
        for (d, x) in self.bgra.iter_mut().zip(self.delta.iter()) {
            *d ^= *x;
        }
        for (px, c) in self.argb.iter_mut().zip(self.bgra.chunks_exact(4)) {
            *px = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        }
        self.cur = Some(idx);
        true
    }
}

/// Inflates a raw deflate stream that must fill `out` exactly.
fn inflate_raw(src: &[u8], out: &mut [u8]) -> bool {
    let mut inflate = zlib_rs::Inflate::new(false, 15);
    let mut in_pos = 0usize;
    let mut out_pos = 0usize;
    loop {
        match inflate.decompress(&src[in_pos..], &mut out[out_pos..], zlib_rs::InflateFlush::NoFlush) {
            Ok(zlib_rs::Status::StreamEnd) => {
                return inflate.total_out() as usize == out.len();
            }
            Ok(zlib_rs::Status::Ok) => {
                let ni = inflate.total_in() as usize;
                let no = inflate.total_out() as usize;
                if ni == in_pos && no == out_pos {
                    return false;
                }
                in_pos = ni;
                out_pos = no;
            }
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_assets_decode_every_frame() {
        for (name, data) in [("banner", BANNER_KANIM), ("logo", LOGO_KANIM)] {
            let mut a = KAnim::parse(data).unwrap_or_else(|| panic!("{name}: parse"));
            let n = a.frames.len();
            assert!(n > 10, "{name}: too few frames");
            let mut t = Instant::now();
            for _ in 0..n + 2 {
                assert!(a.frame(t, true).is_some(), "{name}: decode");
                t += Duration::from_secs(1);
            }
            // Wrapped back to frame 1 after n+2 steps.
            assert_eq!(a.cur, Some(1), "{name}: wrap");
            let opaque = a.argb.iter().filter(|p| (**p >> 24) == 0xFF).count();
            assert!(opaque > 0, "{name}: empty frame");
        }
    }
}
