//! Áudio procedural nativo no Windows via `winmm.dll` (`PlaySoundA` em memória).
//! Zero dependências externas e zero arquivos WAV soltos.

use std::f32::consts::TAU;

#[cfg(target_os = "windows")]
#[link(name = "winmm")]
extern "system" {
    fn PlaySoundA(psz_sound: *const u8, hmod: *const core::ffi::c_void, fdw_sound: u32) -> i32;
}

#[cfg(target_os = "windows")]
const SND_ASYNC: u32 = 0x0001;
#[cfg(target_os = "windows")]
const SND_NODEFAULT: u32 = 0x0002;
#[cfg(target_os = "windows")]
const SND_MEMORY: u32 = 0x0004;

pub struct SoundBank {
    pub enabled: bool,
    hit_head: Vec<u8>,
    hit_body: Vec<u8>,
    clash: Vec<u8>,
    ko_gong: Vec<u8>,
    relic: Vec<u8>,
    focus_until: std::cell::Cell<Option<std::time::Instant>>,
    ui_move: Vec<u8>,
    ui_confirm: Vec<u8>,
    ui_back: Vec<u8>,
}

impl SoundBank {
    pub fn new() -> Self {
        Self {
            enabled: true,
            hit_head: synth_wav(0.16, |t| {
                // Golpe grave com estalo agudo inicial
                let env = (-t * 22.0).exp();
                let freq = 155.0 * (-t * 10.0).exp() + 48.0;
                let punch = (t * freq * TAU).sin() * 0.75;
                let snap = pseudo_noise(t * 22050.0) * (-t * 70.0).exp() * 0.45;
                (punch + snap) * env
            }),
            hit_body: synth_wav(0.11, |t| {
                let env = (-t * 30.0).exp();
                let freq = 110.0 * (-t * 14.0).exp() + 40.0;
                let thud = (t * freq * TAU).sin() * 0.65;
                let brush = pseudo_noise(t * 18000.0) * (-t * 55.0).exp() * 0.25;
                (thud + brush) * env
            }),
            clash: synth_wav(0.14, |t| {
                let env = (-t * 26.0).exp();
                let s1 = (t * 940.0 * TAU).sin() * 0.35;
                let s2 = (t * 1480.0 * TAU).sin() * 0.28;
                let s3 = (t * 2210.0 * TAU).sin() * 0.18;
                let ping = pseudo_noise(t * 24000.0) * (-t * 95.0).exp() * 0.3;
                (s1 + s2 + s3 + ping) * env
            }),
            focus_until: std::cell::Cell::new(None),
            relic: synth_wav(0.88, |t| {
                let mut sum = 0.;
                for (start, hz) in [(0., 440.), (0.09, 659.25), (0.18, 880.), (0.29, 1318.51)] {
                    let u = t - start;
                    if u < 0. {
                        continue;
                    }
                    let a = u * hz * TAU;
                    let env = (u * 180.).min(1.) * (-u * 6.).exp() * ((0.88 - t) * 16.).min(1.);
                    sum += env * (a.sin() * 0.31 + (a * 2.01).sin() * 0.12);
                }
                sum
            }),
            ko_gong: synth_wav(0.55, |t| {
                let env = (-t * 4.5).exp();
                let base = (t * 130.0 * TAU).sin() * 0.45
                    + (t * 196.0 * TAU).sin() * 0.30
                    + (t * 311.0 * TAU).sin() * 0.18;
                let shimmer = (t * 520.0 * TAU).sin() * (-t * 12.0).exp() * 0.20;
                (base + shimmer) * env
            }),
            ui_move: synth_wav(0.04, |t| {
                let env = (-t * 85.0).exp();
                let tick = (t * 680.0 * TAU).sin() * 0.32 + (t * 1020.0 * TAU).sin() * 0.16;
                tick * env
            }),
            ui_confirm: synth_wav(0.09, |t| {
                let env = (-t * 38.0).exp();
                let f = if t < 0.035 { 560.0 } else { 880.0 };
                let tone = (t * f * TAU).sin() * 0.38 + (t * f * 1.5 * TAU).sin() * 0.18;
                tone * env
            }),
            ui_back: synth_wav(0.07, |t| {
                let env = (-t * 46.0).exp();
                let f = 440.0 - t * 1800.0;
                (t * f.max(180.0) * TAU).sin() * 0.34 * env
            }),
        }
    }

    pub fn play_relic(&self) {
        self.play_buf(&self.relic);
        // PlaySound has one voice. Protect the opening notes from impact sounds.
        self.focus_until.set(Some(
            std::time::Instant::now() + std::time::Duration::from_millis(480),
        ));
    }

    fn impact(&self, buf: &[u8]) {
        if !self
            .focus_until
            .get()
            .is_some_and(|t| t > std::time::Instant::now())
        {
            self.play_buf(buf);
        }
    }

    pub fn play_head_hit(&self) {
        self.impact(&self.hit_head);
    }

    pub fn play_body_hit(&self) {
        self.impact(&self.hit_body);
    }

    pub fn play_clash(&self) {
        self.impact(&self.clash);
    }

    pub fn play_ko(&self) {
        self.play_buf(&self.ko_gong);
    }

    pub fn play_ui_move(&self) {
        self.play_buf(&self.ui_move);
    }

    pub fn play_ui_confirm(&self) {
        self.play_buf(&self.ui_confirm);
    }

    pub fn play_ui_back(&self) {
        self.play_buf(&self.ui_back);
    }

    fn play_buf(&self, buf: &[u8]) {
        if !self.enabled || buf.is_empty() {
            return;
        }
        #[cfg(target_os = "windows")]
        unsafe {
            PlaySoundA(
                buf.as_ptr(),
                core::ptr::null(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            );
        }
    }
}

#[inline]
fn pseudo_noise(n: f32) -> f32 {
    let x = (n as u32).wrapping_mul(1664525).wrapping_add(1013904223);
    let f = ((x >> 9) & 0xFFFF) as f32 / 32768.0;
    f - 1.0
}

fn synth_wav<F: Fn(f32) -> f32>(duration_secs: f32, sample_fn: F) -> Vec<u8> {
    let sample_rate: u32 = 22050;
    let num_samples = (duration_secs * sample_rate as f32) as usize;
    let data_bytes = (num_samples * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);

    // RIFF header
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    // fmt chunk
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    // data chunk
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        let s = sample_fn(t).clamp(-0.95, 0.95);
        let q = (s * 32767.0) as i16;
        out.extend_from_slice(&q.to_le_bytes());
    }
    out
}
