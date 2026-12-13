//! CENÁRIO 4 — **CRIMSON CALDERA** (noite), refeito do zero.
//!
//! Vulcão vivo em pixel-art `480×270` com a técnica do projeto: paleta limitada do **Dusk Patrol**
//! (+ tintas de brasa e noturnas), Bayer 4×4 e a luz em degraus do **AMIX PIXEL SIDE** (rampa fria da lua ×
//! rampa quente da lava, splats esféricos iluminados, transparência screen-door). Ver `dusk_kit.rs`.
//!
//! Composição (referência enviada pelo usuário): noite índigo com estrelas e lua crescente; um
//! estratovulcão dominante de rocha cinza-castanha com estrias verticais profundas (cristas e ravinas
//! como tecido dobrado); **veios** de lava finos que nascem na borda da cratera, se dividem e se juntam
//! encosta abaixo como um delta e desembocam num **lago/leque de lava** na base; nuvem de fumaça enorme
//! cobrindo o topo, com a barriga acesa pela cratera; coníferas escuras, pedras e um rio escuro em
//! primeiro plano refletindo o laranja da lava.
//!
//! Uma camada estática é assada uma vez; a camada viva é recalculada a cada quadro na CPU (≈2–3 ms em
//! release), sempre quantizada na paleta, e enviada como textura:
//! - pulsos de lava descendo pelos veios, lago com placas de crosta derivando e bolhas estourando;
//! - coluna eruptiva que sobe e se espalha em cogumelo, relâmpagos vulcânicos, chafariz e bombas de lava;
//! - brasas flutuando nas encostas, árvores queimando, reflexos ondulando no rio, estrelas piscando,
//!   nuvens derivando, braseiros e ar tremendo de calor sobre o lago.

use std::cell::RefCell;

use macroquad::prelude::*;

use crate::dusk_kit::*;
use crate::stages::VirtualArenaRect;

const W: i32 = KW as i32;
const H: i32 = KH as i32;
const NPX: usize = KW * KH;

// Camadas de profundidade (teste "escreve se depth <= z" na camada viva)
const Z_SKY: u8 = 0;
const Z_CANOPY: u8 = 1;
const Z_FAR: u8 = 2;
const Z_GLOW: u8 = 3;
const Z_PLUME: u8 = 4;
const Z_CONE: u8 = 6;
const Z_SPRAY: u8 = 7;
const Z_MID: u8 = 8;
const Z_HAZE: u8 = 9;
const Z_FG: u8 = 10;
const Z_TOP: u8 = 11;

// Tipos de pixel vivo (recoloridos a cada quadro)
const K_NONE: u8 = 0;
const K_VEIN: u8 = 1;
const K_CRATER: u8 = 2;
const K_LAKE: u8 = 3;
const K_WATER: u8 = 4;
const K_EMBER: u8 = 5;

// ---------------------------------------------------------------------------
// Rampas — todas as tintas vêm de DUSK_PATROL_INKS + EMBER_INKS + NIGHT_INKS (um teste garante)
// ---------------------------------------------------------------------------

const NIGHT_SKY: [[u8; 3]; 7] = ramp([0x15142a, 0x1c1a3a, 0x23204a, 0x2a2550, 0x332d5c, 0x3d3668, 0x4a4478]);
const STAR: [[u8; 3]; 4] = ramp([0x4a4478, 0xb2ccc1, 0xd2deca, 0xfff3cf]);
const MOON: [[u8; 3]; 5] = ramp([0x9a8896, 0xc6b5b4, 0xdeccbf, 0xf3e5cc, 0xfff3cf]);
const CLOUD: [[u8; 3]; 6] = ramp([0x1c1a3a, 0x23204a, 0x2c2836, 0x3c3844, 0x4a4553, 0x5a5560]);
const STREAK: [[u8; 3]; 2] = ramp([0x2a2550, 0x332d5c]);
const HILL_FAR: [[u8; 3]; 4] = ramp([0x1c1a3a, 0x211f2c, 0x23204a, 0x2a2550]);
const HILL_NEAR: [[u8; 3]; 4] = ramp([0x15142a, 0x1c1a3a, 0x211f2c, 0x2c2836]);
const ROCK: [[u8; 3]; 8] = ramp([0x15142a, 0x211f2c, 0x2a2428, 0x3a3236, 0x4a4044, 0x5c5254, 0x6e6466, 0x857585]);
const ROCK_W: [[u8; 3]; 8] = ramp([0x211f2c, 0x2a1420, 0x4a1826, 0x543644, 0x701c28, 0x8c4850, 0x9c2228, 0xc8321f]);
const GROUND: [[u8; 3]; 5] = ramp([0x15142a, 0x1c1a3a, 0x211f2c, 0x2a2428, 0x283948]);
const GROUND_W: [[u8; 3]; 5] = ramp([0x15142a, 0x2a1420, 0x4a1826, 0x701c28, 0x9c2228]);
const SMOKE: [[u8; 3]; 9] = ramp([0x15142a, 0x211f2c, 0x2c2836, 0x3c3844, 0x4a4553, 0x5a5560, 0x6f6371, 0x74707a, 0x857585]);
const SMOKE_W: [[u8; 3]; 9] = ramp([0x211f2c, 0x2a1420, 0x4a1826, 0x701c28, 0x8c4850, 0x9c2228, 0xc8321f, 0xe8501f, 0xf8762a]);
const LAVA: [[u8; 3]; 11] = ramp([
    0x2a1420, 0x4a1826, 0x701c28, 0x9c2228, 0xc8321f, 0xe8501f, 0xf8762a, 0xffa23a, 0xffcb52, 0xffeb8a,
    0xfffbd0,
]);
const FLAME: [[u8; 3]; 8] = ramp([0x9c2228, 0xc8321f, 0xe8501f, 0xf8762a, 0xffa23a, 0xffcb52, 0xffeb8a, 0xfffbd0]);
const FOUNT: [[u8; 3]; 7] = ramp([0xfffbd0, 0xffeb8a, 0xffcb52, 0xffa23a, 0xf8762a, 0xe8501f, 0xc8321f]);
const GLOW: [[u8; 3]; 6] = ramp([0x2a1420, 0x4a1826, 0x701c28, 0x9c2228, 0xc8321f, 0xe8501f]);
const PINE: [[u8; 3]; 6] = ramp([0x15142a, 0x1e3a36, 0x283948, 0x2c4a42, 0x304752, 0x39575d]);
const PINE_W: [[u8; 3]; 6] = ramp([0x15142a, 0x2a1420, 0x4a1826, 0x701c28, 0x9c2228, 0xc8321f]);
const BOULDER: [[u8; 3]; 7] = ramp([0x15142a, 0x211f2c, 0x2a2428, 0x3a3236, 0x674b46, 0x805949, 0x966343]);
const BOULDER_W: [[u8; 3]; 7] = ramp([0x211f2c, 0x2a1420, 0x4a1826, 0x674b46, 0x805949, 0xad7549, 0xc88b4d]);
const WATER: [[u8; 3]; 5] = ramp([0x15142a, 0x1c1a3a, 0x211f2c, 0x23204a, 0x293e58]);
const REFL: [[u8; 3]; 6] = ramp([0x4a1826, 0x701c28, 0x9c2228, 0xc8321f, 0xe8501f, 0xf8762a]);
const ASH: [[u8; 3]; 4] = ramp([0x2c2836, 0x3c3844, 0x4a4553, 0x5a5560]);

const PANO_W: i32 = 960;
const PANO_H: i32 = 180;

/// Luar frio vindo do alto à direita (x → direita, y → baixo, z → espectador).
fn moon_dir() -> [f32; 3] {
    norm3([0.62, -0.50, 0.60])
}

/// Lava derretida: vermelho-laranja na base, amarelo só no calor máximo e nos veios (`glow`).
#[inline]
fn molten(h: f32, glow: f32, x: i32, y: i32) -> [u8; 3] {
    let lv = 3.0 + h * 3.4 + glow * 3.0 + (bayer4(x, y) - 0.5) * 0.5;
    LAVA[lv.floor().clamp(0.0, 10.0) as usize]
}

/// Pulsos de erupção (0 = calmo, 1 = explosão): um ciclo de ~11 s e outro maior de ~27 s.
pub fn erupt(t: f32) -> f32 {
    let a = ((t * 0.55).sin() * 0.5 + 0.5).powf(10.0);
    let b = ((t * 0.23 + 1.7).sin() * 0.5 + 0.5).powf(14.0);
    (a * 0.75 + b).min(1.0)
}

/// Fumaça AMIX: esfera iluminada pelo luar (frio) e por baixo pela cratera (rampa quente).
#[allow(clippy::too_many_arguments)]
#[inline]
fn smoke_color(
    dx: f32,
    dy: f32,
    nz: f32,
    x: i32,
    y: i32,
    moon: [f32; 3],
    crater: (f32, f32),
    pl_k: f32,
    falloff: f32,
    bias: f32,
) -> [u8; 3] {
    let n = [dx, dy, nz];
    let key = dot3(n, moon).max(0.0);
    let amb = 0.24 * (0.72 + 0.28 * (-dy));
    let rim = if key > 0.72 && nz < 0.55 { 0.10 } else { 0.0 };
    let vx = crater.0 - (x as f32 + 0.5);
    let vy = crater.1 - (y as f32 + 0.5);
    let dir = norm3([vx, vy, 4.0]);
    let pl_raw = pl_k / (1.0 + (vx * vx + vy * vy) * falloff) * (dot3(n, dir) * 0.7 + 0.3).max(0.0);
    // só a luz da cratera que realmente chega aquece a fumaça
    let pl = (pl_raw - 0.10).max(0.0) * 1.2;
    let tot = amb + key * 0.58 + rim + pl;
    pick_lit(&SMOKE, &SMOKE_W, tot, pl, 1.4, bias, x, y, 0.5)
}

// ---------------------------------------------------------------------------
// Geometria do cenário
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Geo {
    cx: f32,
    rim_y: f32,
    rim_r: f32,
    a: f32,
    l_left: f32,
    l_right: f32,
    floor_y: i32,
    moon_x: f32,
    moon_y: f32,
    lake_x: f32,
    lake_y: f32,
    lake_rx: f32,
}

impl Geo {
    fn new(floor_y: i32) -> Self {
        Self {
            cx: 248.0,
            rim_y: 66.0,
            rim_r: 24.0,
            a: 150.0,
            l_left: 118.0,
            l_right: 112.0,
            floor_y,
            moon_x: 420.0,
            moon_y: 70.0,
            lake_x: 244.0,
            lake_y: 199.0,
            lake_rx: 104.0,
        }
    }

    /// Topo da silhueta do estratovulcão (perfil côncavo, borda de cratera irregular).
    fn sil_y(&self, x: f32) -> f32 {
        let dx = x - self.cx;
        let adx = dx.abs();
        let mut y = if adx < self.rim_r {
            let tilt = -dx / self.rim_r * 1.2;
            let jag = (fbm(x * 0.45, 0.7, 4001, 2) - 0.5) * 2.4;
            self.rim_y + tilt + jag
        } else {
            let l = if dx < 0.0 { self.l_left } else { self.l_right };
            self.rim_y - dx.signum() * 1.2 + self.a * (1.0 - (-(adx - self.rim_r) / l).exp())
        };
        let alt = ((y - self.rim_y) / self.a).clamp(0.0, 1.0);
        y += (ridge_fbm(x * 0.06, 3.1, 4002, 3) - 0.5) * 3.4 * (1.0 - alt);
        y
    }

    /// Meia-largura do cone na altura `y` (inverso do perfil), usada para as normais e os veios.
    fn half_width(&self, y: f32, left: bool) -> f32 {
        let l = if left { self.l_left } else { self.l_right };
        let dn = ((y - self.rim_y).max(0.0) / self.a).min(0.985);
        self.rim_r + l * (-(1.0 - dn).ln())
    }

    /// Campo das ravinas: alto nas cristas, baixo nos sulcos (estrias verticais "de tecido dobrado").
    fn gully(&self, alpha: f32, d: f32) -> f32 {
        let theta = alpha + (fbm(d * 0.025, alpha * 1.7 + 4.0, 4201, 3) - 0.5) * 0.40;
        ridge_fbm(theta * 9.0 + 11.0, d * 0.012 + 3.0, 4202, 3)
    }

    fn cone_zone(&self, fx: f32, fy: f32) -> f32 {
        (fy - self.rim_y)
            + (fbm(fx * 0.028, fy * 0.04, 4204, 3) - 0.5) * 40.0
            + (fbm(fx * 0.09, fy * 0.1, 4207, 2) - 0.5) * 10.0
    }

    /// Lago/leque de lava na base (> 0 dentro), com dedos que avançam pela floresta.
    fn lake_field(&self, x: f32, y: f32) -> f32 {
        let dx = (x - self.lake_x) / self.lake_rx;
        let ry = if y > self.lake_y { 10.5 } else { 7.0 };
        let dy = (y - self.lake_y) / ry;
        let fingers = (fbm(x * 0.055, y * 0.16, 5101, 3) - 0.5) * 1.1;
        1.0 - (dx * dx + dy * dy) + fingers - dx.abs() * 0.3
    }

    fn river_c(&self, x: f32) -> f32 {
        221.5 + 2.0 * (x * 0.017 + 0.8).sin() + 1.0 * (x * 0.049 + 2.0).sin()
    }

    fn river_hw(&self, x: f32) -> f32 {
        6.0 + 1.2 * (x * 0.013 + 1.3).sin() + 0.5 * (x * 0.071).sin()
    }

    fn river_top(&self, x: f32) -> f32 {
        self.river_c(x) - self.river_hw(x)
    }
}

// ---------------------------------------------------------------------------
// Panorama de nuvens noturnas (porta de `highBank` do Dusk Patrol)
// ---------------------------------------------------------------------------

struct Pano {
    px: Vec<u8>, // 0 = vazio, 1..=6 = faixa da nuvem, 7..=8 = fiapos
}

impl Pano {
    fn new() -> Self {
        Self {
            px: vec![0; (PANO_W * PANO_H) as usize],
        }
    }

    #[inline]
    fn set(&mut self, x: i32, y: i32, v: u8) {
        if (0..PANO_H).contains(&y) {
            self.px[(y * PANO_W + x.rem_euclid(PANO_W)) as usize] = v;
        }
    }

    #[inline]
    fn at(&self, x: i32, y: i32) -> u8 {
        self.px[(y * PANO_W + x.rem_euclid(PANO_W)) as usize]
    }

    /// Banco de nuvem de 14 lóbulos com base achatada e faixas por altura (topo pegando o luar).
    fn high_bank(&mut self, rng: &mut Lcg, cx: f32, cy: f32, r: f32, h: f32) {
        let mut parts = Vec::with_capacity(14);
        for k in 0..14 {
            let u = (k as f32 + rng.next() * 0.6) / 14.0;
            let px = cx + (u * 2.0 - 1.0) * r;
            let env = 0.15 + 0.85 * (u * std::f32::consts::PI).sin().max(0.0).powf(0.8);
            let mass = 0.57 + 0.43 * (2.7 + u * 7.2).sin();
            let rx = r * (0.11 + 0.19 * rng.next()) * (0.48 + 0.57 * env);
            let ry = h * env * (0.52 + 0.52 * rng.next()) * (0.66 + 0.5 * mass);
            let py = cy - (ry * 0.14 + env * h * (0.12 + 0.3 * mass) + rng.next() * h * 0.09);
            parts.push((px, py, rx, ry));
        }
        let span = (r * 1.3).ceil() as i32;
        for ix in -span..=span {
            let x = cx + ix as f32;
            let (mut top, mut bot) = (1e3f32, -1e3f32);
            for &(px, py, rx, ry) in &parts {
                let d = (x - px) / rx;
                if d.abs() >= 1.0 {
                    continue;
                }
                let root = (1.0 - d * d).sqrt();
                top = top.min(py - root * ry);
                bot = bot.max(py + root * ry * 0.64);
            }
            if top > bot {
                continue;
            }
            for y in top.ceil() as i32..=bot.floor() as i32 {
                let fy = y as f32;
                let v = (bot - fy) / (bot - top).max(1.0);
                let w = (x * 0.053 + fy * 0.27).sin() * 0.06 + (x * 0.12 - fy * 0.3).sin() * 0.042;
                let vw = v + w;
                let band = if vw > 0.89 {
                    5
                } else if vw > 0.7 {
                    4
                } else if vw > 0.51 {
                    3
                } else if vw > 0.28 {
                    2
                } else if vw > 0.16 {
                    1
                } else {
                    0
                };
                self.set(x.floor() as i32, y, band + 1);
            }
        }
    }

    fn streaks(&mut self, rng: &mut Lcg, count: usize) {
        for i in 0..count {
            let x = (rng.next() * PANO_W as f32) as i32;
            let y = (40.0 + rng.next() * 130.0) as i32;
            let len = 6 + (rng.next() * 40.0) as i32;
            for j in 0..len {
                let yy = y + (j as f32 * 0.04) as i32;
                if self.at(x + j, yy) == 0 && ((j as f32 / len as f32) * std::f32::consts::PI).sin() > 0.16 {
                    self.set(x + j, yy, if i % 3 == 0 { 8 } else { 7 });
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Assador da camada estática
// ---------------------------------------------------------------------------

#[inline]
fn idx(x: i32, y: i32) -> Option<usize> {
    if (0..W).contains(&x) && (0..H).contains(&y) {
        Some((y * W + x) as usize)
    } else {
        None
    }
}

struct Baker {
    g: Geo,
    inks: Inks,
    rgba: Vec<u8>,
    depth: Vec<u8>,
    kind: Vec<u8>,
    ds: Vec<f32>,
    dwn: Vec<f32>,
    dw: Vec<f32>,
    dheat: Vec<f32>,
    glow: Vec<f32>,
    vd: Vec<f32>,
    vw: Vec<f32>,
    vs: Vec<f32>,
    vheat: Vec<f32>,
    stars: Vec<(u32, u8, f32)>,
    fires: Vec<(i32, i32, f32)>,
    moon: [f32; 3],
}

impl Baker {
    fn new(floor_y: i32) -> Self {
        Self {
            g: Geo::new(floor_y),
            inks: Inks::new(&[&DUSK_PATROL_INKS, &EMBER_INKS, &NIGHT_INKS]),
            rgba: vec![255; NPX * 4],
            depth: vec![Z_SKY; NPX],
            kind: vec![K_NONE; NPX],
            ds: vec![0.0; NPX],
            dwn: vec![0.0; NPX],
            dw: vec![0.0; NPX],
            dheat: vec![0.0; NPX],
            glow: vec![0.0; NPX],
            vd: vec![f32::MAX; NPX],
            vw: vec![0.0; NPX],
            vs: vec![0.0; NPX],
            vheat: vec![0.0; NPX],
            stars: Vec::new(),
            fires: Vec::new(),
            moon: moon_dir(),
        }
    }

    #[inline]
    fn put(&mut self, x: i32, y: i32, c: [u8; 3], z: u8) {
        if let Some(i) = idx(x, y) {
            self.rgba[i * 4..i * 4 + 3].copy_from_slice(&c);
            self.depth[i] = z;
            self.kind[i] = K_NONE;
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn put_dyn(&mut self, x: i32, y: i32, k: u8, s: f32, wn: f32, w: f32, heat: f32, z: u8) {
        if let Some(i) = idx(x, y) {
            self.rgba[i * 4..i * 4 + 3].copy_from_slice(&LAVA[5]);
            self.depth[i] = z;
            self.kind[i] = k;
            self.ds[i] = s;
            self.dwn[i] = wn.clamp(-1.0, 1.0);
            self.dw[i] = w;
            self.dheat[i] = heat;
        }
    }

    /// Coloca apenas sobre a encosta do cone que ainda não é lava (árvores, crosta).
    #[inline]
    fn put_on_cone(&mut self, x: i32, y: i32, c: [u8; 3]) {
        if let Some(i) = idx(x, y) {
            if self.depth[i] == Z_CONE && self.kind[i] == K_NONE {
                self.rgba[i * 4..i * 4 + 3].copy_from_slice(&c);
            }
        }
    }

    /// Perspectiva aérea do Dusk Patrol: mistura com o céu atrás e volta para a paleta pela LUT 3D (`paint()`).
    #[inline]
    fn fogged(&self, c: [u8; 3], x: i32, y: i32, fog: f32) -> [u8; 3] {
        let i = idx(x.clamp(0, W - 1), y.clamp(0, H - 1)).unwrap_or(0);
        let sky = [self.rgba[i * 4], self.rgba[i * 4 + 1], self.rgba[i * 4 + 2]];
        self.inks.paint(mix3(f3(c), f3(sky), fog), x, y, 0.035)
    }

    #[inline]
    fn glow_at(&self, x: i32, y: i32) -> f32 {
        idx(x, y).map(|i| self.glow[i]).unwrap_or(0.0)
    }

    fn stamp_glow(&mut self, cx: f32, cy: f32, radius: f32, heat: f32) {
        let r = radius.ceil() as i32;
        for y in (cy as i32 - r)..=(cy as i32 + r) {
            for x in (cx as i32 - r)..=(cx as i32 + r) {
                if let Some(i) = idx(x, y) {
                    let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                    let g = heat * (1.0 - d / radius).max(0.0).powi(2);
                    if g > self.glow[i] {
                        self.glow[i] = g;
                    }
                }
            }
        }
    }

    /// Splat esférico estático (AMIX) com borda pontilhada por Bayer.
    fn splat<F: Fn(f32, f32, f32, i32, i32) -> [u8; 3]>(&mut self, cx: f32, cy: f32, r: f32, alpha: f32, z: u8, shade: F) {
        let inv = 1.0 / r.max(0.5);
        for y in ((cy - r).floor() as i32).max(0)..=((cy + r).ceil() as i32).min(H - 1) {
            for x in ((cx - r).floor() as i32).max(0)..=((cx + r).ceil() as i32).min(W - 1) {
                let dx = (x as f32 + 0.5 - cx) * inv;
                let dy = (y as f32 + 0.5 - cy) * inv;
                let d2 = dx * dx + dy * dy;
                if d2 > 1.0 {
                    continue;
                }
                let a = alpha * (1.0 - smooth(0.62, 1.0, d2));
                let i = (y * W + x) as usize;
                if a <= bayer4(x, y) || self.depth[i] > z {
                    continue;
                }
                let c = shade(dx, dy, (1.0 - d2).sqrt(), x, y);
                self.put(x, y, c, z);
            }
        }
    }

    /// Contorno de 1 px na cor do Dusk Patrol em volta de uma máscara de objeto de primeiro plano.
    fn outline(&mut self, mask: &[bool], z: u8) {
        let mut edge = Vec::new();
        for y in 0..H {
            for x in 0..W {
                let i = (y * W + x) as usize;
                if mask[i] {
                    continue;
                }
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|&(dx, dy)| idx(x + dx, y + dy).map(|j| mask[j]).unwrap_or(false));
                if near && self.depth[i] <= z {
                    edge.push((x, y));
                }
            }
        }
        for (x, y) in edge {
            self.put(x, y, OUTLINE, z);
        }
    }

    // -----------------------------------------------------------------------
    // 1. Céu índigo com Bayer, lua crescente com halo e estrelas
    // -----------------------------------------------------------------------
    fn sky(&mut self) {
        let g = self.g;
        for y in 0..H {
            for x in 0..W {
                let fx = x as f32 + 0.5;
                let fy = y as f32 + 0.5;
                let md = ((fx - g.moon_x).powi(2) + (fy - g.moon_y).powi(2)).sqrt();
                let gy = (fy / 215.0).clamp(0.0, 1.0);
                let halo = (1.0 - md / 42.0).max(0.0).powf(1.7) * 0.42;
                let v = gy.powf(0.95) * 0.66 + halo + (fbm(fx * 0.02, fy * 0.04, 4011, 3) - 0.5) * 0.06;
                let mut c = pick(&NIGHT_SKY, v, x, y, 0.6);
                if md < 10.5 {
                    let sdx = fx - (g.moon_x + 4.5);
                    let sdy = fy - (g.moon_y - 3.0);
                    let sd = (sdx * sdx + sdy * sdy).sqrt();
                    c = if sd < 9.6 {
                        NIGHT_SKY[5] // lado escuro da lua (luz cinérea)
                    } else {
                        let thick = (sd - 9.6) / 5.0;
                        let limb = -(fx - g.moon_x) / 10.5;
                        pick(&MOON, 0.35 + thick * 0.45 + limb * 0.2, x, y, 0.5)
                    };
                }
                self.put(x, y, c, Z_SKY);
                if md > 22.0 && y < 182 {
                    let h = hash2(x, y, 4012);
                    if h > 0.9952 {
                        let lvl = 1 + (hash2(x, y, 4013) * 2.99) as u8;
                        self.put(x, y, STAR[lvl as usize], Z_SKY);
                        self.stars.push(((y * W + x) as u32, lvl, hash2(x, y, 4014) * 40.0));
                    }
                }
            }
        }
        // algumas estrelas grandes em cruz
        for k in 0..7 {
            let x = (hash1(k, 4015) * W as f32) as i32;
            let y = 8 + (hash1(k, 4016) * 140.0) as i32;
            let md = ((x as f32 - g.moon_x).powi(2) + (y as f32 - g.moon_y).powi(2)).sqrt();
            if md < 30.0 {
                continue;
            }
            self.put(x, y, STAR[3], Z_SKY);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                self.put(x + dx, y + dy, STAR[0], Z_SKY);
            }
            self.stars.push(((y * W + x) as u32, 3, hash1(k, 4017) * 40.0));
        }
    }

    // -----------------------------------------------------------------------
    // 2. Teto de fumaça cobrindo o alto (couve-flor), barriga acesa pela cratera
    // -----------------------------------------------------------------------
    fn canopy(&mut self) {
        let g = self.g;
        let moon = self.moon;
        let crater = (g.cx, g.rim_y - 2.0);
        let mut puffs = Vec::new();
        for k in 0..36 {
            let fk = k as f32;
            let x = -24.0 + fk * 15.0 + (hash1(k, 4101) - 0.5) * 10.0;
            let near = (-((x - g.cx) / 95.0).powi(2)).exp();
            let moon_gap = (-((x - g.moon_x) / 36.0).powi(2)).exp();
            let y = -12.0 + hash1(k, 4102) * 12.0 + near * 14.0 - moon_gap * 12.0;
            let r = 15.0 + hash1(k, 4103) * 13.0 + near * 9.0 - moon_gap * 4.0;
            puffs.push((x, y, r));
            for m in 0..2 {
                let ang = 0.5 + hash1(k * 5 + m, 4104) * 2.1;
                let lr = r * (0.42 + 0.16 * hash1(k * 5 + m, 4105));
                puffs.push((x + ang.cos() * r * 0.62, y + ang.sin() * r * 0.55, lr));
            }
        }
        for (x, y, r) in puffs {
            self.splat(x, y, r, 1.15, Z_CANOPY, |dx, dy, nz, px, py| {
                smoke_color(dx, dy, nz, px, py, moon, crater, 1.25, 0.00035, 0.4)
            });
        }
    }

    // -----------------------------------------------------------------------
    // 3. Colinas escuras distantes (topo pegando o luar)
    // -----------------------------------------------------------------------
    fn hills(&mut self) {
        for (base, h0, amp, freq, seed, ramp_ref, layer_k) in [
            (214.0f32, 20.0f32, 34.0f32, 0.012f32, 4031u32, &HILL_FAR, 0.0f32),
            (216.0, 8.0, 22.0, 0.02, 4034, &HILL_NEAR, 1.0),
        ] {
            let hts: Vec<f32> = (0..W)
                .map(|x| {
                    let fx = x as f32;
                    h0 + ridge_fbm(fx * freq + layer_k * 5.0, 1.3 + layer_k, seed, 4) * amp
                        * (0.6 + 0.4 * (fx * 0.008 + layer_k).cos().abs())
                })
                .collect();
            for x in 0..W {
                let xi = x as usize;
                let slope = (hts[xi.saturating_sub(2)] - hts[(xi + 2).min(W as usize - 1)]) * 0.25;
                let top = (base - hts[xi]).round() as i32;
                for y in top..=base as i32 {
                    let e = (y - top) as f32;
                    let gully = ridge_fbm(x as f32 * 0.05, y as f32 * 0.07, seed + 1, 2);
                    let rim = if e < 1.0 { 0.30 } else { 0.0 };
                    let v = 0.30 + slope * 0.8 + (gully - 0.5) * 0.25 + rim - e * 0.006;
                    let c = pick(ramp_ref, v, x, y, 0.6);
                    let fog = (0.30 - layer_k * 0.22) * (1.0 - e / 40.0).max(0.3);
                    let c = self.fogged(c, x, y, fog);
                    self.put(x, y, c, Z_FAR);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 4. Veios de lava ramificados (delta) + brilho vermelho na rocha
    // -----------------------------------------------------------------------
    fn stamp_vein(&mut self, sx: f32, sy: f32, s: f32, w: f32, heat: f32) {
        let ri = (w + 4.5).ceil() as i32;
        for y in (sy as i32 - ri)..=(sy as i32 + ri) {
            for x in (sx as i32 - ri)..=(sx as i32 + ri) {
                let Some(i) = idx(x, y) else { continue };
                let d = ((x as f32 + 0.5 - sx).powi(2) + (y as f32 + 0.5 - sy).powi(2)).sqrt();
                if d - w < self.vd[i] - self.vw[i] {
                    self.vd[i] = d;
                    self.vw[i] = w;
                    self.vs[i] = s;
                    self.vheat[i] = heat;
                }
                let gl = heat * 0.55 * (1.0 - (d - w).max(0.0) / 4.5).max(0.0).powi(2);
                if gl > self.glow[i] {
                    self.glow[i] = gl;
                }
            }
        }
    }

    fn veins(&mut self) {
        let g = self.g;
        let mut rng = Lcg::new(4242);
        // (u = posição angular relativa à meia-largura, y, s, profundidade, calor, deriva, passos de deriva, limite)
        let mut stack: Vec<(f32, f32, f32, u8, f32, f32, i32, i32)> = Vec::new();
        for k in 0..7 {
            let u0 = -0.60 + k as f32 * (1.20 / 6.0) + (rng.next() - 0.5) * 0.08;
            let y0 = g.sil_y(g.cx + u0 * g.rim_r) + 1.0;
            stack.push((u0, y0, 0.0, 0, 1.0, 0.0, 0, 600));
        }
        let mut vid = 0;
        while let Some((mut u, mut y, mut s, depth, heat0, drift, mut drift_steps, limit)) = stack.pop() {
            vid += 1;
            let phase = rng.next() * 50.0;
            let s_off = vid as f32 * 37.0;
            let mut steps = 0;
            loop {
                let left = u < 0.0;
                let hw = g.half_width(y, left);
                let x = g.cx + u * hw;
                let d = (y - g.rim_y).max(0.0);
                let dn = (d / g.a).clamp(0.0, 1.0);
                let taper = ((limit - steps) as f32 / 20.0).clamp(0.25, 1.0);
                let w = (0.62 + dn * 0.5 + if depth == 0 { 0.25 } else { 0.0 }) * (0.75 + 0.25 * taper);
                let heat = heat0 * (1.0 - dn * 0.15) * (0.6 + 0.4 * taper);
                self.stamp_vein(x, y, s + s_off, w, heat);
                let far_base = dn > 0.80 && (x - g.cx).abs() > 125.0;
                if g.lake_field(x, y) > 0.05 || y >= g.river_top(x) - 5.0 || steps >= limit || far_base {
                    break;
                }
                // a lava escorre ladeira abaixo procurando os sulcos, com leve meandro
                let alpha = u.clamp(-0.999, 0.999).asin();
                let dg = (g.gully(alpha + 0.01, d) - g.gully(alpha - 0.01, d)) / 0.02;
                let pull = (-dg * 0.0025).clamp(-0.004, 0.004);
                let meander = (vnoise(y * 0.05 + phase, depth as f32 * 3.1, 4710) - 0.5) * 0.010;
                let dd = if drift_steps > 0 {
                    drift_steps -= 1;
                    drift
                } else {
                    0.0
                };
                u = (u + pull + meander + dd).clamp(-0.68, 0.68);
                let ny = y + 0.7;
                let nx = g.cx + u * g.half_width(ny, u < 0.0);
                s += ((nx - x).powi(2) + 0.49).sqrt();
                y = ny;
                steps += 1;
                if depth < 2 && d > 14.0 && rng.next() < 0.0065 {
                    let side = if rng.next() < 0.5 { -1.0 } else { 1.0 };
                    let lim = if rng.next() < 0.35 { 50 + (rng.next() * 60.0) as i32 } else { 600 };
                    stack.push((u, y, s, depth + 1, heat * 0.95, side * (0.0015 + rng.next() * 0.0015), 28, lim));
                }
                if steps > 400 {
                    break;
                }
            }
        }
    }

    fn lake_glow(&mut self) {
        let g = self.g;
        for y in (170..216).step_by(2) {
            for x in (100..400).step_by(2) {
                if g.lake_field(x as f32 + 0.5, y as f32 + 0.5) > 0.0 {
                    self.stamp_glow(x as f32 + 0.5, y as f32 + 0.5, 13.0, 0.95);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 5. Estratovulcão: normais de cone + estrias profundas, luar frio × brilho da lava (AMIX)
    // -----------------------------------------------------------------------
    fn cone(&mut self) {
        let g = self.g;
        let moon = self.moon;
        for x in 0..W {
            let fx = x as f32 + 0.5;
            let top = g.sil_y(fx).round() as i32;
            let bottom = g.river_top(fx).round() as i32;
            let l = if fx < g.cx { g.l_left } else { g.l_right };
            for y in top.max(0)..=bottom.min(H - 1) {
                let fy = y as f32 + 0.5;
                let i = (y * W + x) as usize;
                let d = (fy - g.rim_y).max(0.0);
                let dn = (d / g.a).min(0.985);
                let hw = g.rim_r + l * (-(1.0 - dn).ln());
                let u = ((fx - g.cx) / hw).clamp(-0.999, 0.999);
                let alpha = u.asin();
                let beta = ((g.a - d).max(4.0) / l).atan();
                let gk = (1.0 - dn * dn).clamp(0.0, 1.0);
                let g0 = g.gully(alpha, d);
                let dg = (g.gully(alpha + 0.02, d) - g.gully(alpha - 0.02, d)) / 0.04;
                let an = alpha - (dg * 0.20).clamp(-1.1, 1.1) * gk;
                let n = [an.sin() * beta.sin(), -beta.cos(), an.cos() * beta.sin()];
                let key = dot3(n, moon).max(0.0);
                let amb = 0.22 * (0.72 + 0.28 * beta.cos());
                let ao = 0.62 + 0.38 * g0;
                let accent = if g0 > 0.84 {
                    0.12
                } else if g0 < 0.24 {
                    -0.08
                } else {
                    0.0
                };
                let cdx = g.cx - fx;
                let cdy = (g.rim_y - 4.0) - fy;
                let cdir = norm3([cdx, cdy, -8.0]);
                let pl_crater =
                    1.15 / (1.0 + (cdx * cdx + cdy * cdy) * 0.0032) * (dot3(n, cdir) * 0.7 + 0.3).max(0.0);
                let pl = pl_crater + self.glow[i] * 0.9;
                let tex = (hash2(x, y, 4203) - 0.5) * 0.05;
                let tot = (amb + key * 0.55) * ao + accent * gk + pl + tex;
                let zone = g.cone_zone(fx, fy);
                let ground = zone > 106.0 || (zone > 98.0 && (zone - 98.0) / 8.0 > bayer4(x, y));
                let c = if ground {
                    pick_lit(&GROUND, &GROUND_W, tot * 0.85, pl, 1.6, 0.0, x, y, 0.5)
                } else {
                    pick_lit(&ROCK, &ROCK_W, tot, pl, 1.6, 0.0, x, y, 0.55)
                };
                self.put(x, y, c, Z_CONE);
                if self.vd[i] < self.vw[i] {
                    let (s, wn, w, heat) = (self.vs[i], self.vd[i] / self.vw[i], self.vw[i], self.vheat[i]);
                    self.put_dyn(x, y, K_VEIN, s, wn, w, heat, Z_CONE);
                }
                if (fx - g.cx).abs() < g.rim_r - 1.0 && y - top < 2 {
                    self.put_dyn(x, y, K_CRATER, 0.0, (y - top) as f32 / 2.0, 1.0, 1.0, Z_CONE);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 6. Floresta de coníferas na base (silhuetas verde-petróleo, borda acesa pela lava)
    // -----------------------------------------------------------------------
    fn forest(&mut self) {
        let g = self.g;
        let mut gy = 160;
        while gy < 216 {
            let row_scale = ((gy as f32 - 166.0) / 44.0).clamp(0.0, 1.0);
            let step_x = 3 + (row_scale * 1.5) as i32;
            let mut gx = -2;
            while gx < W + 2 {
                let x = gx + (hash2(gx, gy, 4301) * step_x as f32) as i32;
                let y = gy + (hash2(gx, gy, 4302) * 3.0) as i32;
                gx += step_x;
                let Some(i) = idx(x, y) else { continue };
                if self.depth[i] != Z_CONE || self.kind[i] != K_NONE {
                    continue;
                }
                if self.vd[i] < self.vw[i] + 1.5 || g.lake_field(x as f32 + 0.5, y as f32 + 0.5) > -0.06 {
                    continue;
                }
                let zone = g.cone_zone(x as f32 + 0.5, y as f32 + 0.5);
                let dens = ((zone - 96.0) / 26.0).clamp(0.0, 1.0);
                let grove = smooth(0.34, 0.50, fbm(x as f32 * 0.06, y as f32 * 0.1, 4320, 3));
                if hash2(x, y, 4303) > dens * grove * 0.97 {
                    continue;
                }
                let glow = self.glow[i];
                let hgt = (3.0 + row_scale * 6.0 + hash2(x, y, 4304) * 2.5) as i32;
                if glow > 0.45 {
                    continue;
                }
                if glow > 0.22 && hash2(x, y, 4305) > 0.55 {
                    self.tree_burnt(x, y, hgt);
                    continue;
                }
                self.conifer(x, y, hgt, glow);
            }
            gy += 2 + (row_scale * 1.2) as i32;
        }
    }

    fn conifer(&mut self, x: i32, y: i32, hgt: i32, glow: f32) {
        self.put_on_cone(x, y, hx(0x15142a));
        let half_max = (hgt as f32 * 0.42).max(1.0);
        for k in 1..=hgt {
            let yy = y - k;
            let t = k as f32 / hgt as f32;
            let tier = if k % 2 == 0 { 0.82 } else { 1.0 };
            let half = ((1.0 - t) * half_max * tier).round() as i32;
            for dx in -half..=half {
                let side = if dx > 0 && dx == half {
                    0.72
                } else if dx > 0 {
                    0.52
                } else if dx == -half && half > 0 {
                    0.12
                } else {
                    0.34
                };
                let pl = glow * (0.6 + 0.4 * (1.0 - t));
                let c = pick_lit(&PINE, &PINE_W, side * 0.8 + 0.08 + pl, pl, 1.6, 0.0, x + dx, yy, 0.5);
                self.put_on_cone(x + dx, yy, c);
            }
        }
    }

    fn tree_burnt(&mut self, x: i32, y: i32, hgt: i32) {
        for k in 0..hgt {
            let c = if k % 3 == 0 { hx(0x2a2428) } else { hx(0x15142a) };
            self.put_on_cone(x, y - k, c);
        }
        if hgt > 4 {
            self.put_on_cone(x - 1, y - hgt * 2 / 3, hx(0x15142a));
            self.put_on_cone(x + 1, y - hgt / 2 - 1, hx(0x15142a));
        }
        self.fires.push((x, y - hgt, hash2(x, y, 4307) * 6.28));
    }

    // -----------------------------------------------------------------------
    // 7. Lago/leque de lava na base (avança sobre a floresta) + franja de crosta
    // -----------------------------------------------------------------------
    fn lake(&mut self) {
        let g = self.g;
        let (ax, ay) = (g.lake_x, g.lake_y - 16.0);
        for y in 175..218 {
            for x in 110..390 {
                let fx = x as f32 + 0.5;
                let fy = y as f32 + 0.5;
                if fy > g.river_top(fx) - 3.0 {
                    continue;
                }
                let lf = g.lake_field(fx, fy);
                if lf > 0.0 {
                    let wn = (1.0 - lf * 3.0).clamp(0.0, 1.0);
                    let r = ((fx - ax).powi(2) + ((fy - ay) * 2.0).powi(2)).sqrt();
                    let ang = (fx - ax).atan2((fy - ay) * 2.0);
                    self.put_dyn(x, y, K_LAKE, r, wn, ang * 40.0, 0.80, Z_CONE);
                } else if lf > -0.07 {
                    if hash2(x, y, 5102) > 0.86 {
                        self.put_dyn(x, y, K_EMBER, hash2(x, y, 5103) * 6.28, 0.0, 0.0, 0.0, Z_CONE);
                    } else {
                        let c = if bayer4(x, y) < 0.6 { LAVA[1] } else { LAVA[0] };
                        self.put(x, y, c, Z_CONE);
                    }
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 8. Rio escuro em primeiro plano (reflexos vivos) + margens e pedras
    // -----------------------------------------------------------------------
    fn river(&mut self) {
        let g = self.g;
        for x in 0..W {
            let fx = x as f32 + 0.5;
            let yc = g.river_c(fx);
            let hw = g.river_hw(fx);
            let top = (yc - hw).round() as i32;
            let bot = (yc + hw).round() as i32;
            for y in (top - 2)..top {
                let gl = self.glow_at(x, top - 4);
                let c = pick_lit(&ROCK, &ROCK_W, 0.16 + gl * 0.8, gl * 0.8, 1.6, 0.0, x, y, 0.5);
                self.put(x, y, c, Z_MID);
            }
            for y in top..=bot {
                let wn = (y as f32 + 0.5 - yc) / hw;
                self.put_dyn(x, y, K_WATER, 0.0, wn, 0.0, 1.0, Z_MID);
            }
            for y in (bot + 1)..g.floor_y {
                let n = fbm(fx * 0.2, y as f32 * 0.4, 4401, 2);
                let c = pick(&ROCK, 0.06 + n * 0.22, x, y, 0.5);
                self.put(x, y, c, Z_MID);
            }
        }
    }

    fn boulders(&mut self) {
        let g = self.g;
        let moon = self.moon;
        for k in 0..16 {
            let bx = 12.0 + hash1(k, 4501) * 456.0;
            let by = g.river_top(bx) + 0.5;
            let rx = 3.0 + hash1(k, 4502) * 4.5;
            let ry = rx * 0.62;
            let gl = self.glow_at(bx as i32, by as i32 - 6).max(self.glow_at(bx as i32, by as i32 - 12));
            let ldir = norm3([g.lake_x - bx, g.lake_y - by, 6.0]);
            for y in (by - ry).floor() as i32..=by as i32 {
                for x in (bx - rx).floor() as i32..=(bx + rx).ceil() as i32 {
                    let dx = (x as f32 + 0.5 - bx) / rx;
                    let dy = (y as f32 + 0.5 - by) / ry;
                    let d2 = dx * dx + dy * dy;
                    if d2 > 1.0 {
                        continue;
                    }
                    let n = norm3([dx, dy, (1.0 - d2).max(0.0).sqrt()]);
                    let key = dot3(n, moon).max(0.0);
                    let pl = gl * (dot3(n, ldir) * 0.7 + 0.3).max(0.0);
                    let c = pick_lit(&BOULDER, &BOULDER_W, 0.12 + key * 0.45 + pl, pl, 1.5, 0.0, x, y, 0.5);
                    self.put(x, y, c, Z_MID);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 9. Coníferas grandes nas laterais (primeiro plano, com contorno Dusk Patrol)
    // -----------------------------------------------------------------------
    fn fg_trees(&mut self) {
        let base = self.g.floor_y - 2;
        let mut mask = vec![false; NPX];
        for &(x, h, warm_side) in &[
            (4, 76, 1.0f32),
            (22, 56, 1.0),
            (36, 40, 1.0),
            (446, 42, -1.0),
            (462, 60, -1.0),
            (477, 78, -1.0),
        ] {
            self.big_pine(x, base, h, warm_side, &mut mask);
        }
        self.outline(&mask, Z_FG);
    }

    fn big_pine(&mut self, cx: i32, base: i32, h: i32, warm_side: f32, mask: &mut [bool]) {
        let trunk_h = (h / 6).max(4);
        for k in 0..trunk_h {
            for dx in 0..2 {
                let c = if dx == 0 { hx(0x2a2428) } else { hx(0x15142a) };
                self.put(cx + dx, base - k, c, Z_FG);
                mask[((base - k) * W + cx + dx) as usize] = true;
            }
        }
        let crown_bot = base - trunk_h + 2;
        let crown_h = h - trunk_h + 2;
        let tiers = (crown_h / 7).max(3) as f32;
        let half_max = h as f32 * 0.23;
        for k in 0..crown_h {
            let y = crown_bot - k;
            if y < 0 {
                break;
            }
            let t = k as f32 / crown_h as f32;
            let tier_phase = (t * tiers).fract();
            let profile = (1.0 - t).powf(0.92) * half_max * (1.0 - tier_phase * 0.45);
            let jitter = (hash2(cx, y, 4801) - 0.5) * 1.6;
            let half = (profile + jitter).max(0.5).round() as i32;
            for dx in -half..=half {
                let x = cx + dx;
                let fdx = dx as f32 / (half as f32 + 0.5);
                let moonlit = if dx >= half - 1 && dx > 0 { 0.30 } else { 0.0 };
                let tier_top = (1.0 - tier_phase) * 0.12;
                let warm = if fdx * warm_side > 0.55 { 0.32 * (1.0 - t * 0.5) } else { 0.05 };
                let tot = 0.14 + moonlit + tier_top + (fdx * 0.08) + warm + (hash2(x, y, 4802) - 0.5) * 0.06;
                let c = pick_lit(&PINE, &PINE_W, tot, warm, 1.4, 0.0, x, y, 0.5);
                self.put(x, y, c, Z_FG);
                if let Some(i) = idx(x, y) {
                    mask[i] = true;
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 10. Ponte de basalto com arcos sobre o rio + postes com braseiros
    // -----------------------------------------------------------------------
    fn bridge(&mut self) {
        let fy0 = self.g.floor_y;
        let braz = [22.0f32, 458.0];
        let bglow = |x: f32, y: f32| -> f32 {
            braz.iter()
                .map(|&bx| 0.65 / (1.0 + ((x - bx).powi(2) + (y - (fy0 as f32 - 20.0)).powi(2)) * 0.0030))
                .sum()
        };
        let mut mask = vec![false; NPX];
        for x in 0..W {
            let fx = x as f32 + 0.5;
            let slab = (x + 3).div_euclid(16);
            let seam = (x + 3).rem_euclid(16) == 0;
            for (k, y) in [fy0 - 1, fy0, fy0 + 1].into_iter().enumerate() {
                let base = [0.74, 0.62, 0.55][k];
                let pl = bglow(fx, y as f32);
                let tot = base + (hash1(slab, 4701) - 0.5) * 0.08 - if seam { 0.22 } else { 0.0 } + pl * 0.4;
                let c = pick_lit(&ROCK, &ROCK_W, tot, pl * 0.4, 1.3, 0.0, x, y, 0.5);
                self.put(x, y, c, Z_FG);
                mask[(y * W + x) as usize] = true;
            }
            for y in (fy0 + 2)..=(fy0 + 9) {
                let r = y - (fy0 + 2);
                let course = r / 4;
                let row_in = r % 4;
                let off = course * 6;
                let bx = (x + off).div_euclid(12);
                let bxi = (x + off).rem_euclid(12);
                let mortar = row_in == 3 || bxi == 0;
                let pl = bglow(fx, y as f32) * 0.35;
                let tot = if mortar {
                    0.10 + pl
                } else {
                    let bevel = if row_in == 0 {
                        0.12
                    } else if bxi == 11 {
                        0.06
                    } else if bxi == 1 {
                        -0.06
                    } else {
                        0.0
                    };
                    0.40 + (hash2(bx, course, 4702) - 0.5) * 0.10 - course as f32 * 0.06 + bevel + pl
                };
                let c = pick_lit(&ROCK, &ROCK_W, tot, pl, 1.3, 0.0, x, y, 0.5);
                self.put(x, y, c, Z_FG);
                mask[(y * W + x) as usize] = true;
            }
            let pier_c = 40 + ((x - 40) as f32 / 80.0).round() as i32 * 80;
            let in_pier = (x - pier_c).abs() <= 7;
            for y in (fy0 + 10)..H {
                let fy = y as f32 + 0.5;
                if in_pier {
                    let dxp = x - pier_c;
                    let edge = if dxp == 7 {
                        0.12
                    } else if dxp == -7 {
                        -0.08
                    } else {
                        0.0
                    };
                    let course_seam = (y - fy0 - 10).rem_euclid(5) == 4;
                    let tot = 0.28 + edge - if course_seam { 0.10 } else { 0.0 } - (y - fy0 - 10) as f32 * 0.004;
                    let c = pick(&ROCK, tot, x, y, 0.5);
                    self.put(x, y, c, Z_FG);
                    mask[(y * W + x) as usize] = true;
                } else {
                    let left_pier = if x < pier_c { pier_c - 80 } else { pier_c };
                    let mid = left_pier as f32 + 40.0;
                    let u = (fx - mid) / 33.0;
                    let ya = fy0 as f32 + 10.0 + 7.0 * u * u;
                    if fy < ya {
                        let ring = ya - fy < 2.5;
                        let vseam = ring && ((fx - mid).atan2(ya - fy0 as f32) * 9.0).fract().abs() < 0.12;
                        let tot = if ring { 0.30 } else { 0.18 } - if vseam { 0.14 } else { 0.0 };
                        let c = pick(&ROCK, tot, x, y, 0.5);
                        self.put(x, y, c, Z_FG);
                        mask[(y * W + x) as usize] = true;
                    } else {
                        self.put_dyn(x, y, K_WATER, 0.0, 0.3, 0.0, 0.45, Z_FG);
                    }
                }
            }
        }
        for &bx in &braz {
            let px = bx as i32;
            for y in (fy0 - 12)..=(fy0 - 2) {
                for dx in -4..=4 {
                    let side = if dx > 2 {
                        0.14
                    } else if dx < -2 {
                        -0.10
                    } else {
                        0.0
                    };
                    let cap = if y == fy0 - 12 { 0.22 } else { 0.0 };
                    let pl = 0.5 + (1.0 - (y - (fy0 - 12)) as f32 / 10.0) * 0.3;
                    let tot = 0.34 + side + cap + pl * 0.5;
                    let c = pick_lit(&ROCK, &ROCK_W, tot, pl, 1.3, 0.0, px + dx, y, 0.5);
                    self.put(px + dx, y, c, Z_FG);
                    mask[((y * W) + px + dx) as usize] = true;
                }
            }
            for (row, half) in [(fy0 - 16, 6i32), (fy0 - 15, 5), (fy0 - 14, 4), (fy0 - 13, 3)] {
                for dx in -half..=half {
                    let c = if row == fy0 - 16 {
                        if dx.abs() < 4 {
                            LAVA[7]
                        } else {
                            LAVA[5]
                        }
                    } else if dx == -half {
                        hx(0x3a3236)
                    } else {
                        hx(0x15142a)
                    };
                    self.put(px + dx, row, c, Z_FG);
                    mask[((row * W) + px + dx) as usize] = true;
                }
            }
        }
        self.outline(&mask, Z_FG);
    }
}

// ---------------------------------------------------------------------------
// Arte completa (CPU): camada estática + desenho da camada viva por quadro
// ---------------------------------------------------------------------------

struct DynPx {
    i: u32,
    x: i16,
    y: i16,
    k: u8,
    s: f32,
    wn: f32,
    w: f32,
    heat: f32,
}

pub struct VolcanoArt {
    g: Geo,
    base: Vec<u8>,
    depth: Vec<u8>,
    kind: Vec<u8>,
    sky_idx: Vec<u32>,
    stars: Vec<(u32, u8, f32)>,
    dyn_px: Vec<DynPx>,
    fires: Vec<(i32, i32, f32)>,
    ember_src: Vec<(i16, i16)>,
    refl: Vec<f32>,
    sil: Vec<f32>,
    pano_near: Pano,
    pano_far: Pano,
    nz_a: TileNoise,
    nz_b: TileNoise,
    cells: CellNoise,
    moon: [f32; 3],
    lake_y0: i32,
    lake_y1: i32,
}

struct Fx<'a> {
    buf: &'a mut [u8],
    depth: &'a [u8],
}

impl Fx<'_> {
    #[inline]
    fn plot(&mut self, x: i32, y: i32, c: [u8; 3], z: u8) {
        if let Some(i) = idx(x, y) {
            if self.depth[i] <= z {
                self.buf[i * 4..i * 4 + 3].copy_from_slice(&c);
            }
        }
    }

    #[inline]
    fn plotf(&mut self, x: f32, y: f32, c: [u8; 3], z: u8) {
        self.plot(x.floor() as i32, y.floor() as i32, c, z);
    }

    /// Splat esférico AMIX desenhado da frente para trás com máscara de cobertura:
    /// cada pixel é sombreado no máximo uma vez (mesmo resultado do pintor, sem overdraw).
    #[allow(clippy::too_many_arguments)]
    fn splat_front<F: Fn(f32, f32, f32, i32, i32) -> [u8; 3]>(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        alpha: f32,
        z: u8,
        cover: &mut [u64],
        shade: F,
    ) {
        if r < 0.4 || alpha <= 0.0 {
            return;
        }
        let inv = 1.0 / r;
        for y in ((cy - r).floor() as i32).max(0)..=((cy + r).ceil() as i32).min(H - 1) {
            for x in ((cx - r).floor() as i32).max(0)..=((cx + r).ceil() as i32).min(W - 1) {
                let i = (y * W + x) as usize;
                if (cover[i >> 6] >> (i & 63)) & 1 != 0 {
                    continue;
                }
                let dx = (x as f32 + 0.5 - cx) * inv;
                let dy = (y as f32 + 0.5 - cy) * inv;
                let d2 = dx * dx + dy * dy;
                if d2 > 1.0 {
                    continue;
                }
                let a = alpha * (1.0 - smooth(0.62, 1.0, d2));
                if a <= bayer4(x, y) || self.depth[i] > z {
                    continue;
                }
                cover[i >> 6] |= 1u64 << (i & 63);
                let c = shade(dx, dy, (1.0 - d2).sqrt(), x, y);
                self.buf[i * 4..i * 4 + 3].copy_from_slice(&c);
            }
        }
    }

    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: [u8; 3], z: u8) {
        let n = ((x1 - x0).abs().max((y1 - y0).abs())).ceil().max(1.0) as i32;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            self.plotf(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, c, z);
        }
    }
}

impl VolcanoArt {
    pub fn bake(floor_y: i32) -> Self {
        let mut b = Baker::new(floor_y);
        b.sky();
        b.canopy();
        b.hills();
        b.veins();
        b.lake_glow();
        b.cone();
        b.forest();
        b.lake();
        b.river();
        b.boulders();
        b.fg_trees();
        b.bridge();

        let g = b.g;
        let mut sky_idx = Vec::new();
        let mut dyn_px = Vec::new();
        let mut ember_src = Vec::new();
        let (mut lake_y0, mut lake_y1) = (H, 0);
        for i in 0..NPX {
            let x = (i % KW) as i32;
            let y = (i / KW) as i32;
            if b.depth[i] == Z_SKY && y < PANO_H {
                sky_idx.push(i as u32);
            }
            if b.kind[i] != K_NONE {
                if (b.kind[i] == K_VEIN && i % 7 == 0) || (b.kind[i] == K_LAKE && i % 23 == 0) {
                    ember_src.push((x as i16, y as i16));
                }
                if b.kind[i] == K_LAKE {
                    lake_y0 = lake_y0.min(y);
                    lake_y1 = lake_y1.max(y);
                }
                dyn_px.push(DynPx {
                    i: i as u32,
                    x: x as i16,
                    y: y as i16,
                    k: b.kind[i],
                    s: b.ds[i],
                    wn: b.dwn[i],
                    w: b.dw[i],
                    heat: b.dheat[i],
                });
            }
        }

        // intensidade do reflexo da lava em cada coluna do rio (lago, veios e brilho logo acima)
        let mut refl_raw = vec![0.0f32; KW];
        for (x, r) in refl_raw.iter_mut().enumerate() {
            let top = g.river_top(x as f32 + 0.5) as i32;
            for y in (top - 34).max(0)..top {
                let i = y as usize * KW + x;
                let v = match b.kind[i] {
                    K_LAKE => 1.0,
                    K_VEIN => 0.8,
                    _ => b.glow[i] * 0.9,
                };
                *r = r.max(v);
            }
        }
        let refl = (0..KW)
            .map(|x| {
                let lo = x.saturating_sub(3);
                let hi = (x + 3).min(KW - 1);
                refl_raw[lo..=hi].iter().sum::<f32>() / (hi - lo + 1) as f32
            })
            .collect();

        let mut rng = Lcg::new(104_733);
        let mut near = Pano::new();
        for &(cx, cy, r, h) in &[
            (70.0, 104.0, 46.0, 9.0),
            (230.0, 128.0, 52.0, 8.0),
            (420.0, 116.0, 50.0, 9.0),
            (590.0, 96.0, 60.0, 11.0),
            (760.0, 132.0, 44.0, 8.0),
            (900.0, 110.0, 54.0, 9.0),
        ] {
            near.high_bank(&mut rng, cx, cy, r, h);
        }
        for _ in 0..6 {
            let x = rng.next() * PANO_W as f32;
            let y = 80.0 + rng.next() * 80.0;
            let r = 16.0 + rng.next() * 30.0;
            let h = 3.0 + rng.next() * 6.0;
            near.high_bank(&mut rng, x, y, r, h);
        }
        let mut far = Pano::new();
        far.streaks(&mut rng, 70);

        let sil = (0..W).map(|x| g.sil_y(x as f32 + 0.5)).collect();

        Self {
            g,
            base: b.rgba,
            depth: b.depth,
            kind: b.kind,
            sky_idx,
            stars: b.stars,
            dyn_px,
            fires: b.fires,
            ember_src,
            refl,
            sil,
            pano_near: near,
            pano_far: far,
            nz_a: TileNoise::new(9101),
            nz_b: TileNoise::new(9202),
            cells: CellNoise::new(777),
            moon: moon_dir(),
            lake_y0,
            lake_y1,
        }
    }

    #[inline]
    fn sil_at(&self, x: f32) -> f32 {
        self.sil[(x as i32).clamp(0, W - 1) as usize]
    }

    /// Desenha o quadro completo do cenário no instante `t` (segundos) em `buf` (RGBA 480×270).
    pub fn render(&self, t: f32, buf: &mut [u8]) {
        buf.copy_from_slice(&self.base);
        let e = erupt(t);
        let mut fx = Fx {
            buf,
            depth: &self.depth,
        };
        self.draw_sky(&mut fx, t);
        self.draw_crater_glow(&mut fx, t, e);
        let bolt = self.bolt_state(t, e);
        self.draw_plume(&mut fx, t, e, bolt.is_some());
        if let Some(seed) = bolt {
            self.draw_bolt(&mut fx, seed);
        }
        self.draw_lava(&mut fx, t, e);
        self.draw_fires(&mut fx, t);
        self.draw_fountain(&mut fx, t, e);
        self.draw_bombs(&mut fx, t);
        self.draw_slope_embers(&mut fx, t);
        self.draw_ash(&mut fx, t);
        self.draw_braziers(&mut fx, t);
        self.draw_bubbles(&mut fx, t);
        drop(fx);
        self.heat_shimmer(buf, t);
    }

    fn draw_sky(&self, fx: &mut Fx, t: f32) {
        let off_far = (t * 0.8).floor() as i32 + 517;
        let off_near = (t * 2.0).floor() as i32;
        let cloud_at = |x: i32, y: i32| {
            if y >= PANO_H {
                return 0;
            }
            let v = self.pano_near.at(x + off_near, y);
            if v != 0 {
                v
            } else {
                self.pano_far.at(x + off_far, y)
            }
        };
        for &i in &self.sky_idx {
            let i = i as usize;
            let x = (i % KW) as i32;
            let y = (i / KW) as i32;
            let v = cloud_at(x, y);
            if v == 0 {
                continue;
            }
            let c = match v {
                1..=6 => CLOUD[(v - 1) as usize],
                7 => STREAK[0],
                _ => STREAK[1],
            };
            fx.buf[i * 4..i * 4 + 3].copy_from_slice(&c);
        }
        for &(i, lvl, ph) in &self.stars {
            let iu = i as usize;
            let x = (iu % KW) as i32;
            let y = (iu / KW) as i32;
            if self.depth[iu] != Z_SKY || cloud_at(x, y) != 0 {
                continue;
            }
            let tw = (t * 2.3 + ph).sin() + (t * 3.7 + ph * 0.7).sin() * 0.5;
            let c = if tw > 1.1 {
                STAR[3]
            } else if tw < -1.0 {
                STAR[0]
            } else {
                STAR[lvl as usize]
            };
            fx.buf[iu * 4..iu * 4 + 3].copy_from_slice(&c);
        }
    }

    fn draw_crater_glow(&self, fx: &mut Fx, t: f32, e: f32) {
        let g = self.g;
        let k = 0.78 + 0.35 * e + 0.08 * (t * 7.0).sin() + 0.05 * (t * 12.7).sin();
        let (rx, ry) = (48.0 + 14.0 * e, 22.0 + 7.0 * e);
        let cy = g.rim_y - 4.0;
        for y in (cy - ry) as i32..=(cy + ry) as i32 {
            for x in (g.cx - rx) as i32..=(g.cx + rx) as i32 {
                let dx = (x as f32 + 0.5 - g.cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let d = (dx * dx + dy * dy).sqrt();
                if d >= 1.0 {
                    continue;
                }
                let v = (1.0 - d).powf(1.35) * k;
                if v > bayer4(x, y) * 0.85 {
                    fx.plot(x, y, pick(&GLOW, v, x, y, 0.5), Z_GLOW);
                }
            }
        }
    }

    fn bolt_state(&self, t: f32, e: f32) -> Option<i32> {
        let cyc = (t * 0.9).floor() as i32;
        let ph = (t * 0.9).fract();
        let hh = hash1(cyc, 7101);
        if e > 0.45 && hh > 0.35 && (ph < 0.05 || (0.09..0.13).contains(&ph)) {
            Some(cyc)
        } else {
            None
        }
    }

    /// Coluna eruptiva: sobe da cratera e se abre em cogumelo para os dois lados.
    fn draw_plume(&self, fx: &mut Fx, t: f32, e: f32, flash: bool) {
        const PUFFS: usize = 48;
        const LIFE: f32 = 18.0;
        let g = self.g;
        let moon = self.moon;
        let mut order: [(f32, usize); PUFFS] = [(0.0, 0); PUFFS];
        for (i, o) in order.iter_mut().enumerate() {
            let a = (t / LIFE + i as f32 / PUFFS as f32 + hash1(i as i32, 61) * 0.012).fract();
            *o = (a, i);
        }
        order.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap_or(std::cmp::Ordering::Equal));
        let flash_bias = if flash { 2.0 } else { 0.0 };
        let crater = (g.cx, g.rim_y - 2.0);
        let pl_k = 1.1 + 1.4 * e;

        struct Sp {
            x: f32,
            y: f32,
            r: f32,
            alpha: f32,
            bias: f32,
        }
        let mut sps: Vec<Sp> = Vec::with_capacity(PUFFS * 6);
        for &(a, i) in &order {
            let fi = i as f32;
            let ii = i as i32;
            let hi = hash1(ii, 62);
            let birth = erupt(t - a * LIFE);
            let dir = if hash1(ii, 66) < 0.5 { -1.0 } else { 1.0 };
            let spread = (0.35 + 0.65 * hash1(ii, 67)) * 170.0;
            let rise = 74.0 * (1.0 - (1.0 - a).powf(2.4));
            let lateral = dir * spread * smooth(0.18, 1.0, a).powf(1.3);
            let px = g.cx + lateral + (t * 0.3 + fi * 1.3).sin() * 4.0 * a + (hi - 0.5) * 8.0;
            let py = g.rim_y - 5.0 - rise + smooth(0.5, 1.0, a) * 6.0;
            let r = (9.0 + 28.0 * a.powf(0.7) + hi * 4.0) * (1.0 + 0.22 * birth);
            let alpha = smooth(0.0, 0.03, a) * (1.0 - smooth(0.82, 1.0, a)) * 1.2;
            let bias = -0.8 * (1.0 - smooth(0.0, 0.25, a)) + flash_bias;
            sps.push(Sp { x: px, y: py, r, alpha, bias });
            for k in 1..6 {
                let fk = k as f32;
                let ki = ii * 7 + k;
                let ang = fi * 2.39 + fk * 1.2566 + t * 0.08 * (fk - 3.0) + hash1(ki, 63) * 0.6;
                let off = r * (0.50 + 0.12 * hash1(ki, 64));
                let lx = px + ang.cos() * off;
                let ly = py + ang.sin() * off * 0.75 - r * 0.10;
                let lr = r * (0.46 + 0.07 * hash1(ki, 65) + 0.03 * fk);
                sps.push(Sp { x: lx, y: ly, r: lr, alpha, bias });
            }
        }

        let mut cover = vec![0u64; NPX.div_ceil(64)];
        for sp in sps.iter().rev() {
            let bias = sp.bias;
            fx.splat_front(sp.x, sp.y, sp.r, sp.alpha, Z_PLUME, &mut cover, |dx, dy, nz, x, y| {
                smoke_color(dx, dy, nz, x, y, moon, crater, pl_k, 0.0009, bias)
            });
        }
    }

    fn draw_bolt(&self, fx: &mut Fx, seed: i32) {
        let g = self.g;
        let side = if hash1(seed, 7107) < 0.5 { -1.0 } else { 1.0 };
        let mut x = g.cx + side * (14.0 + hash1(seed, 7102) * 40.0);
        let mut y = g.rim_y - 50.0 - hash1(seed, 7103) * 14.0;
        let hot = hx(0xfffbd0);
        let halo = hx(0xd2deca);
        for k in 0..12 {
            let nx = x + (hash1(seed * 31 + k, 7104) - 0.5) * 9.0;
            let ny = y + 2.5 + hash1(seed * 31 + k, 7105) * 3.5;
            fx.line(x + 1.0, y, nx + 1.0, ny, halo, Z_PLUME);
            fx.line(x, y, nx, ny, hot, Z_PLUME);
            if k == 5 {
                let bx = nx + 8.0 * (hash1(seed, 7106) - 0.5).signum();
                fx.line(nx, ny, bx, ny + 6.0, hot, Z_PLUME);
            }
            x = nx;
            y = ny;
        }
    }

    fn draw_lava(&self, fx: &mut Fx, t: f32, e: f32) {
        for p in &self.dyn_px {
            let c = self.lava_color(p, t, e);
            let i = p.i as usize;
            fx.buf[i * 4..i * 4 + 3].copy_from_slice(&c);
        }
    }

    /// Superfície de lava: placas de crosta (Worley) separadas por rachaduras incandescentes que derivam
    /// com o fluxo; entre elas, lava derretida com veios amarelos. `bank` = 1 na margem (esfria primeiro).
    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn lava_surface(&self, u: f32, v: f32, ku: f32, kv: f32, heat: f32, bank: f32, x: i32, y: i32) -> [u8; 3] {
        let n = self.nz_a.sample(u * 0.35, v * 0.35 + 30.0);
        let h = heat - bank * bank * 0.38 + (n - 0.5) * 0.30;
        let (_f1, edge, cell) = self.cells.sample(u * ku, v * kv);
        let crust_frac = ((0.93 - h) * 1.6).clamp(0.0, 0.92);
        if cell < crust_frac {
            let crack = 0.07 + h.max(0.0) * 0.09;
            return if edge < crack * 0.55 {
                if h > 0.72 {
                    LAVA[8]
                } else {
                    LAVA[7]
                }
            } else if edge < crack {
                if h > 0.6 {
                    LAVA[6]
                } else {
                    LAVA[5]
                }
            } else if edge < crack + 0.10 {
                LAVA[3]
            } else if h < 0.35 {
                if hash2(x, y, 7301) > 0.85 {
                    LAVA[1]
                } else {
                    LAVA[0]
                }
            } else if hash2(x, y, 7302) > 0.8 {
                LAVA[2]
            } else {
                LAVA[1]
            };
        }
        let s1 = self.nz_b.sample(u * 0.55, v * 2.2 + 9.0);
        let streak = smooth(0.58, 0.86, s1);
        let seam = if edge < 0.06 { 0.45 } else { 0.0 };
        molten(h, streak + seam, x, y)
    }

    fn lava_color(&self, p: &DynPx, t: f32, e: f32) -> [u8; 3] {
        let (x, y) = (p.x as i32, p.y as i32);
        match p.k {
            K_VEIN => {
                // pulsos incandescentes descendo pelo veio; núcleo amarelo só nos veios grossos
                let u = p.s - t * 11.0;
                let n = self.nz_b.sample(u * 0.9, 13.0 + p.s * 0.003);
                let pulse = smooth(0.60, 0.85, n);
                let flow = self.nz_a.sample(u * 2.2, 5.0 + p.wn * 2.0);
                let core = if p.w > 0.95 { (1.0 - p.wn / 0.55).max(0.0) } else { 0.0 };
                let lv = 3.3 + p.heat * 1.3 + core * 1.8 + pulse * 2.2 + (flow - 0.5) * 1.5 - p.wn * 0.6
                    + (bayer4(x, y) - 0.5) * 0.5;
                LAVA[lv.floor().clamp(2.0, 10.0) as usize]
            }
            K_CRATER => {
                let n = self.nz_a.sample(x as f32 * 1.2 + t * 3.0, y as f32 * 1.5 - t * 6.0);
                let h = 0.80 * p.heat + 0.2 * e + (n - 0.5) * 0.4 - p.wn.abs() * 0.3;
                molten(h, smooth(0.6, 0.85, n), x, y)
            }
            K_LAKE => {
                let u = p.s - t * 3.0;
                self.lava_surface(u, p.w, 0.13, 0.13, p.heat, p.wn, x, y)
            }
            K_WATER => {
                let r0 = self.refl[x as usize] * p.heat;
                let rip = self.nz_b.sample(x as f32 * 0.18 + t * 0.5, y as f32 * 2.1 + t * 1.4);
                let rip2 = self.nz_a.sample(x as f32 * 0.45 - t * 0.8, y as f32 * 2.8 + 7.0);
                let r = r0 * smooth(0.40, 0.80, rip) * (0.7 + 0.3 * (1.0 - p.wn.abs()));
                if r > 0.10 {
                    let l = (r * 6.5 + (bayer4(x, y) - 0.5) * 0.6).floor().clamp(0.0, 5.0) as usize;
                    return REFL[l];
                }
                let mx = (x as f32 + 0.5 - self.g.moon_x).abs();
                if p.heat > 0.9 && mx < 5.0 && rip2 > 0.64 + mx * 0.02 {
                    return if rip2 > 0.8 { MOON[1] } else { MOON[0] };
                }
                let lv = 1.2 + (1.0 - p.wn.abs()) * 1.4 + (rip2 - 0.5) * 1.4 + (bayer4(x, y) - 0.5) * 0.5;
                WATER[lv.floor().clamp(0.0, 4.0) as usize]
            }
            K_EMBER => {
                let s = (t * 2.6 + p.s * 17.0).sin();
                if s > 0.86 {
                    LAVA[7]
                } else if s > 0.55 {
                    LAVA[4]
                } else {
                    LAVA[1]
                }
            }
            _ => LAVA[5],
        }
    }

    fn draw_fires(&self, fx: &mut Fx, t: f32) {
        for &(x, y, ph) in &self.fires {
            let f = (t * 9.0 + ph * 13.0).sin() + (t * 14.3 + ph * 5.0).sin() * 0.7;
            let hgt = if f > 0.6 {
                3
            } else if f > -0.4 {
                2
            } else {
                1
            };
            let sway = if (t * 6.0 + ph).sin() > 0.3 { 1 } else { 0 };
            fx.plot(x, y, LAVA[7], Z_SPRAY);
            if hgt >= 2 {
                fx.plot(x + sway, y - 1, LAVA[6], Z_SPRAY);
            }
            if hgt >= 3 {
                fx.plot(x + sway, y - 2, LAVA[4], Z_SPRAY);
            }
        }
    }

    fn draw_fountain(&self, fx: &mut Fx, t: f32, e: f32) {
        let g = self.g;
        if e > 0.12 {
            let hj = 6.0 + 38.0 * e;
            let base = g.rim_y - 1.0;
            for k in 0..hj as i32 {
                let fk = k as f32 / hj;
                let hw = 2.0 + fk * 3.0 + (t * 13.0 + k as f32 * 0.6).sin() * 0.8;
                let cxk = g.cx - 1.0 + (t * 5.0 + k as f32 * 0.3).sin() * fk * 2.0;
                let y = (base - k as f32) as i32;
                for x in (cxk - hw).floor() as i32..=(cxk + hw).ceil() as i32 {
                    let dx = ((x as f32 + 0.5 - cxk) / hw).abs();
                    if dx > 1.0 {
                        continue;
                    }
                    let n = self.nz_a.sample(x as f32 * 1.4, y as f32 * 1.1 + t * 30.0);
                    let h = 1.0 - fk * 0.55 - dx * 0.45 + (n - 0.5) * 0.6;
                    if h < 0.25 || (fk > 0.75 && n < 0.5) {
                        continue;
                    }
                    fx.plot(x, y, molten(h - 0.1, (h - 0.6).max(0.0), x, y), Z_SPRAY);
                }
            }
        }
        for j in 0..110 {
            let per = 1.0 + hash1(j, 8001) * 1.2;
            let tt = t + hash1(j, 8002) * per * 7.0;
            let cyc = (tt / per).floor() as i32;
            let tau = tt - cyc as f32 * per;
            if hash2(j, cyc, 8003) > 0.5 + 0.5 * e {
                continue;
            }
            let x0 = g.cx - 1.0 + (hash2(j, cyc, 8004) - 0.5) * 18.0;
            let y0 = g.rim_y - 1.0;
            let vx = (hash2(j, cyc, 8005) - 0.5) * 46.0 * (1.0 + 0.5 * e);
            let vy = -(36.0 + hash2(j, cyc, 8006) * 42.0) * (0.85 + 0.45 * e);
            let x = x0 + vx * tau;
            let y = y0 + vy * tau + 36.0 * tau * tau;
            if y > self.sil_at(x) + 5.0 {
                continue;
            }
            let life = (tau / per).clamp(0.0, 0.999);
            let c = FOUNT[(life * FOUNT.len() as f32) as usize];
            fx.plotf(x, y, c, Z_SPRAY);
            if hash1(j, 8007) > 0.55 {
                fx.plotf(x, y + 1.0, c, Z_SPRAY);
            }
            if hash1(j, 8008) > 0.8 {
                fx.plotf(x + 1.0, y, c, Z_SPRAY);
            }
        }
    }

    fn draw_bombs(&self, fx: &mut Fx, t: f32) {
        let g = self.g;
        for j in 0..8 {
            let per = 3.2 + hash1(j, 9001) * 2.6;
            let tt = t + hash1(j, 9002) * 20.0;
            let cyc = (tt / per).floor() as i32;
            let tau = tt - cyc as f32 * per;
            let e_launch = erupt(t - tau);
            if hash2(j, cyc, 9003) > 0.25 + 0.75 * e_launch {
                continue;
            }
            let side = if hash2(j, cyc, 9004) < 0.5 { -1.0 } else { 1.0 };
            let vx = side * (24.0 + hash2(j, cyc, 9005) * 58.0);
            let vy = -(50.0 + hash2(j, cyc, 9006) * 42.0);
            let x0 = g.cx + side * 3.0;
            let y0 = g.rim_y - 2.0;
            let land_extra = 6.0 + hash2(j, cyc, 9007) * 26.0;
            let pos = |s: f32| (x0 + vx * s, y0 + vy * s + 31.0 * s * s);
            let mut tl = per;
            let mut s = 0.25;
            while s < per {
                let (bx, by) = pos(s);
                if by > self.sil_at(bx) + land_extra {
                    tl = s;
                    break;
                }
                s += 0.04;
            }
            if tau < tl {
                for k in (1..=6).rev() {
                    let (tx, ty) = pos((tau - k as f32 * 0.035).max(0.0));
                    let c = if k <= 1 {
                        LAVA[6]
                    } else if k <= 3 {
                        hx(0x5a5560)
                    } else {
                        hx(0x3c3844)
                    };
                    if k > 4 && bayer4(tx as i32, ty as i32) > 0.5 {
                        continue;
                    }
                    fx.plotf(tx, ty, c, Z_SPRAY);
                }
                let (bx, by) = pos(tau);
                fx.plotf(bx, by, LAVA[8], Z_SPRAY);
                fx.plotf(bx + 1.0, by, LAVA[7], Z_SPRAY);
                fx.plotf(bx, by + 1.0, LAVA[6], Z_SPRAY);
                fx.plotf(bx + 1.0, by + 1.0, LAVA[5], Z_SPRAY);
            } else if tau - tl < 2.4 {
                let a = tau - tl;
                let (lx, ly) = pos(tl);
                let c = if a < 0.3 {
                    LAVA[8]
                } else if a < 0.7 {
                    LAVA[6]
                } else if a < 1.2 {
                    LAVA[4]
                } else if a < 1.8 {
                    LAVA[2]
                } else {
                    LAVA[1]
                };
                fx.plotf(lx, ly, c, Z_SPRAY);
                if a < 1.2 {
                    fx.plotf(lx - 1.0, ly, c, Z_SPRAY);
                    fx.plotf(lx + 1.0, ly, c, Z_SPRAY);
                    fx.plotf(lx, ly - 1.0, c, Z_SPRAY);
                }
                if a < 0.5 {
                    let dust = hx(0x5a5560);
                    fx.plotf(lx - 1.0, ly - 2.0 - a * 8.0, dust, Z_SPRAY);
                    fx.plotf(lx + 2.0, ly - 3.0 - a * 10.0, dust, Z_SPRAY);
                    fx.plotf(lx, ly - 4.0 - a * 12.0, hx(0x3c3844), Z_SPRAY);
                }
            }
        }
    }

    /// Brasas flutuando sobre os veios e o lago.
    fn draw_slope_embers(&self, fx: &mut Fx, t: f32) {
        if self.ember_src.is_empty() {
            return;
        }
        for j in 0..48 {
            let per = 2.2 + hash1(j, 9101) * 1.6;
            let tt = t + hash1(j, 9102) * per * 9.0;
            let cyc = (tt / per).floor() as i32;
            let tau = tt - cyc as f32 * per;
            let k = (hash2(j, cyc, 9103) * self.ember_src.len() as f32) as usize % self.ember_src.len();
            let (sx, sy) = self.ember_src[k];
            let x = sx as f32 + (t * 1.7 + j as f32).sin() * 2.0 * tau + (hash2(j, cyc, 9104) - 0.5) * 6.0 * tau;
            let y = sy as f32 - 2.0 - tau * (7.0 + hash1(j, 9105) * 6.0);
            let life = tau / per;
            if (t * 9.0 + j as f32 * 1.3).sin() < -0.6 {
                continue;
            }
            let c = if life < 0.3 {
                LAVA[8]
            } else if life < 0.65 {
                LAVA[6]
            } else {
                LAVA[4]
            };
            fx.plotf(x, y, c, Z_SPRAY);
        }
    }

    fn draw_ash(&self, fx: &mut Fx, t: f32) {
        for j in 0..60 {
            let h1 = hash1(j, 9201);
            let sx = 5.0 + hash1(j, 9202) * 6.0;
            let sy = 5.0 + hash1(j, 9203) * 6.0;
            let span_x = W as f32 + 60.0;
            let x = (h1 * span_x + t * sx + (t * 0.8 + j as f32).sin() * 4.0).rem_euclid(span_x) - 30.0;
            let y = (hash1(j, 9204) * 210.0 + t * sy).rem_euclid(210.0);
            fx.plotf(x, y, ASH[(j % 4) as usize], Z_HAZE);
        }
    }

    fn draw_braziers(&self, fx: &mut Fx, t: f32) {
        let fy0 = self.g.floor_y;
        for (bi, &bx) in [22.5f32, 458.5].iter().enumerate() {
            let base_y = fy0 - 17;
            for k in 0..12 {
                let yk = base_y - k;
                let fk = k as f32 / 12.0;
                let wob = (t * 11.0 + k as f32 * 0.7 + bi as f32 * 3.0).sin() * 0.6
                    + (t * 17.0 + k as f32 * 1.3).sin() * 0.4;
                let half = 4.6 * (1.0 - fk).powf(0.9) * (0.85 + 0.15 * wob);
                let cxk = bx + wob * fk * 2.2;
                for x in (cxk - half).floor() as i32..=(cxk + half).ceil() as i32 {
                    let dx = ((x as f32 + 0.5 - cxk) / half.max(0.5)).abs();
                    if dx > 1.0 {
                        continue;
                    }
                    let n = self.nz_a.sample(x as f32 * 0.9, yk as f32 * 0.9 + t * 22.0);
                    let heat = 1.05 - fk * 0.9 - dx * 0.45 + (n - 0.5) * 0.5;
                    if heat < 0.08 {
                        continue;
                    }
                    fx.plot(x, yk, pick(&FLAME, heat, x, yk, 0.5), Z_TOP);
                }
            }
            for s in 0..3 {
                let per = 1.1 + s as f32 * 0.3;
                let tau = ((t + s as f32 * 0.41 + bi as f32 * 0.7) / per).fract();
                let x = bx + (t * 3.0 + s as f32 * 2.0).sin() * 3.0 * tau;
                let y = base_y as f32 - 9.0 - tau * 22.0;
                fx.plotf(x, y, if tau < 0.5 { LAVA[8] } else { LAVA[6] }, Z_TOP);
            }
        }
    }

    fn draw_bubbles(&self, fx: &mut Fx, t: f32) {
        let g = self.g;
        for j in 0..9 {
            let per = 1.8 + hash1(j, 9401) * 2.0;
            let tt = t + hash1(j, 9402) * per * 5.0;
            let cyc = (tt / per).floor() as i32;
            let p = tt / per - cyc as f32;
            let bx = (g.lake_x + (hash2(j, cyc, 9403) - 0.5) * g.lake_rx * 1.5) as i32;
            let by = self.lake_y0 + 2 + (hash2(j, cyc, 9404) * (self.lake_y1 - self.lake_y0 - 2).max(1) as f32) as i32;
            self.bubble(fx, bx, by, p, K_LAKE);
        }
    }

    /// Bolha de lava: domo que cresce, estoura em gotas e deixa um anel que esfria.
    fn bubble(&self, fx: &mut Fx, bx: i32, by: i32, p: f32, kind: u8) {
        let on = |x: i32, y: i32| idx(x, y).map(|i| self.kind[i] == kind).unwrap_or(false);
        if !on(bx, by) {
            return;
        }
        let put = |fx: &mut Fx, x: i32, y: i32, c: [u8; 3]| {
            if on(x, y) {
                let i = (y * W + x) as usize;
                fx.buf[i * 4..i * 4 + 3].copy_from_slice(&c);
            }
        };
        if p < 0.65 {
            let rr = 0.6 + p / 0.65 * 2.4;
            let ri = rr.ceil() as i32;
            for dy in -ri..=0 {
                for dx in -ri..=ri {
                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                    if d > rr + 0.3 {
                        continue;
                    }
                    let c = if d > rr - 0.8 { LAVA[8] } else { LAVA[6] };
                    put(fx, bx + dx, by + dy, c);
                }
            }
            put(fx, bx - 1, by - ri + 1, LAVA[10]);
        } else if p < 0.78 {
            let q = (p - 0.65) / 0.13;
            for &(dx, dy) in &[(-1.0f32, -1.0f32), (1.0, -1.2), (-0.6, -1.8), (0.7, -2.0)] {
                let x = bx + (dx * (1.0 + q * 3.0)).round() as i32;
                let y = by + (dy * (1.0 + q * 2.5)).round() as i32;
                fx.plot(x, y, LAVA[8], Z_SPRAY);
            }
        } else if p < 0.95 {
            let c = if p < 0.86 { LAVA[4] } else { LAVA[3] };
            for dx in -3..=3 {
                put(fx, bx + dx, by, c);
            }
            put(fx, bx - 2, by - 1, c);
            put(fx, bx + 2, by - 1, c);
        }
    }

    /// Ar tremendo de calor sobre o lago de lava (deslocamento de ±1 px por linha, só na lava).
    fn heat_shimmer(&self, buf: &mut [u8], t: f32) {
        let mut row = [0u8; KW * 4];
        for y in self.lake_y0.max(0)..=self.lake_y1.min(H - 1) {
            let off = ((y as f32 * 1.1 + t * 6.0).sin() * 0.9).round().clamp(-1.0, 1.0) as i32;
            if off == 0 {
                continue;
            }
            let r0 = (y * W) as usize * 4;
            row.copy_from_slice(&buf[r0..r0 + KW * 4]);
            for x in 0..W {
                let i = (y * W + x) as usize;
                let sx = (x - off).clamp(0, W - 1);
                let si = (y * W + sx) as usize;
                if self.kind[i] == K_LAKE && self.kind[si] == K_LAKE {
                    buf[i * 4..i * 4 + 3].copy_from_slice(&row[sx as usize * 4..sx as usize * 4 + 3]);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Integração com o renderizador (textura viva atualizada a cada quadro)
// ---------------------------------------------------------------------------

pub struct VolcanoStage {
    art: VolcanoArt,
    frame: RefCell<Vec<u8>>,
    tex: Texture2D,
    still: Texture2D,
}

impl VolcanoStage {
    pub fn new(rect: &VirtualArenaRect) -> Self {
        let art = VolcanoArt::bake(rect.y_floor.round() as i32);
        let mut frame = vec![0u8; NPX * 4];
        art.render(6.0, &mut frame);
        let tex = Texture2D::from_rgba8(KW as u16, KH as u16, &frame);
        tex.set_filter(FilterMode::Nearest);
        let still = Texture2D::from_rgba8(KW as u16, KH as u16, &frame);
        still.set_filter(FilterMode::Nearest);
        Self {
            art,
            frame: RefCell::new(frame),
            tex,
            still,
        }
    }

    /// Quadro parado (miniaturas / fallback).
    pub fn still_texture(&self) -> Texture2D {
        self.still.clone()
    }

    /// Recalcula a camada viva no instante `t`, sobe a textura e desenha o cenário inteiro.
    pub fn draw(&self, t: f32) {
        let mut f = self.frame.borrow_mut();
        self.art.render(t, &mut f);
        self.tex.update_from_bytes(KW as u32, KH as u32, &f);
        draw_texture_ex(
            &self.tex,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(KW as f32, KH as f32)),
                ..Default::default()
            },
        );
    }
}

/// Brasas e cinzas na frente dos lutadores (sempre em cores da paleta, sem mistura alfa).
pub fn draw_volcano_foreground(_rect: &VirtualArenaRect, t: f32) {
    let to_col = |c: [u8; 3]| Color::from_rgba(c[0], c[1], c[2], 255);
    let e = erupt(t);
    let count = 18 + (e * 14.0) as i32;
    for i in 0..count {
        let fi = i as f32;
        let h1 = hash1(i, 9501);
        let h2 = hash1(i, 9502);
        let speed = 14.0 + h2 * 18.0;
        let span = KH as f32 * 0.8;
        let y = KH as f32 - (t * speed + hash1(i, 9503) * span).rem_euclid(span) - 6.0;
        let x = (h1 * KW as f32 + (t * 0.9 + fi).sin() * 10.0 + (t * 2.3 + fi * 0.7).sin() * 3.0).rem_euclid(KW as f32);
        let flick = ((t * 8.0 + fi * 1.7).floor() as i32).rem_euclid(4) as usize;
        let c = [LAVA[9], LAVA[8], LAVA[7], LAVA[6]][flick];
        let tall = if h2 > 0.7 { 2.0 } else { 1.0 };
        draw_rectangle(x.floor(), y.floor(), 1.0, tall, to_col(c));
    }
    for i in 0..10 {
        let fi = i as f32;
        let x = (hash1(i, 9601) * (KW as f32 + 40.0) + t * (9.0 + hash1(i, 9602) * 6.0)).rem_euclid(KW as f32 + 40.0)
            - 20.0;
        let y = (hash1(i, 9603) * KH as f32 + t * (7.0 + hash1(i, 9604) * 5.0) + (t + fi).sin() * 3.0)
            .rem_euclid(KH as f32 * 0.86);
        draw_rectangle(x.floor(), y.floor(), 1.0, 1.0, to_col(ASH[2 + (i % 2) as usize]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volcano_frames_are_opaque_and_animated() {
        let art = VolcanoArt::bake(234);
        let mut a = vec![0u8; NPX * 4];
        let mut b = vec![0u8; NPX * 4];
        art.render(1.0, &mut a);
        art.render(2.5, &mut b);
        assert!(a.chunks(4).all(|p| p[3] == 255));
        let changed = a.chunks(4).zip(b.chunks(4)).filter(|(p, q)| p[..3] != q[..3]).count();
        assert!(changed > 4_000, "a camada viva mudou só {changed} pixels");
        assert!(art.dyn_px.len() > 8_000, "poucos pixels vivos: {}", art.dyn_px.len());
    }

    /// A técnica exige paleta limitada: todo pixel do quadro tem que ser uma tinta conhecida.
    #[test]
    fn every_pixel_is_a_palette_ink() {
        let inks: std::collections::HashSet<[u8; 3]> = DUSK_PATROL_INKS
            .iter()
            .chain(EMBER_INKS.iter())
            .chain(NIGHT_INKS.iter())
            .map(|&h| hx(h))
            .collect();
        let art = VolcanoArt::bake(234);
        let mut f = vec![0u8; NPX * 4];
        for t in [0.5f32, 7.3, 11.45] {
            art.render(t, &mut f);
            for (i, p) in f.chunks(4).enumerate() {
                let c = [p[0], p[1], p[2]];
                assert!(inks.contains(&c), "pixel ({}, {}) fora da paleta: {c:02x?}", i % KW, i / KW);
            }
        }
    }

    /// Os veios de lava pulsam: boa parte dos pixels de veio muda em meio segundo.
    #[test]
    fn veins_pulse_over_time() {
        let art = VolcanoArt::bake(234);
        let mut a = vec![0u8; NPX * 4];
        let mut b = vec![0u8; NPX * 4];
        art.render(4.0, &mut a);
        art.render(4.5, &mut b);
        let veins: Vec<usize> = art.dyn_px.iter().filter(|p| p.k == K_VEIN).map(|p| p.i as usize).collect();
        assert!(veins.len() > 1_000, "poucos pixels de veio: {}", veins.len());
        let changed = veins.iter().filter(|&&i| a[i * 4..i * 4 + 3] != b[i * 4..i * 4 + 3]).count();
        assert!(changed * 5 > veins.len(), "só {changed} de {} pixels de veio mudaram", veins.len());
    }

    /// `cargo test --release volcano_profile -- --ignored --nocapture`: custo de cada camada viva.
    #[test]
    #[ignore]
    fn volcano_profile() {
        let art = VolcanoArt::bake(234);
        let mut f = vec![0u8; NPX * 4];
        const N: u32 = 120;
        let time = |name: &str, f: &mut Vec<u8>, step: &dyn Fn(&mut Fx, f32)| {
            let t0 = std::time::Instant::now();
            for k in 0..N {
                let mut fx = Fx {
                    buf: f,
                    depth: &art.depth,
                };
                step(&mut fx, 3.0 + k as f32 / 60.0);
            }
            println!("{name:>12}: {:?}/quadro", t0.elapsed() / N);
        };
        f.copy_from_slice(&art.base);
        time("sky", &mut f, &|fx, t| art.draw_sky(fx, t));
        time("plume", &mut f, &|fx, t| art.draw_plume(fx, t, erupt(t), false));
        time("lava", &mut f, &|fx, t| art.draw_lava(fx, t, erupt(t)));
        time("fountain", &mut f, &|fx, t| art.draw_fountain(fx, t, erupt(t)));
        time("glow", &mut f, &|fx, t| art.draw_crater_glow(fx, t, erupt(t)));
        time("small fx", &mut f, &|fx, t| {
            art.draw_bombs(fx, t);
            art.draw_slope_embers(fx, t);
            art.draw_ash(fx, t);
            art.draw_braziers(fx, t);
            art.draw_bubbles(fx, t);
            art.draw_fires(fx, t);
        });
        let t0 = std::time::Instant::now();
        for k in 0..N {
            art.heat_shimmer(&mut f, k as f32 / 60.0);
        }
        println!("{:>12}: {:?}/quadro", "shimmer", t0.elapsed() / N);
    }

    /// `cargo test --release volcano_preview -- --ignored --nocapture`
    /// Exporta quadros ampliados 3× para revisão visual em `VOLCANO_PREVIEW_DIR` (padrão `target/volcano_preview`).
    #[test]
    #[ignore]
    fn volcano_preview() {
        let dir = std::env::var("VOLCANO_PREVIEW_DIR").unwrap_or_else(|_| "target/volcano_preview".into());
        std::fs::create_dir_all(&dir).unwrap();
        let t0 = std::time::Instant::now();
        let art = VolcanoArt::bake(234);
        println!("bake: {:?}", t0.elapsed());
        let mut f = vec![0u8; NPX * 4];
        let t1 = std::time::Instant::now();
        for k in 0..60 {
            art.render(k as f32 / 60.0, &mut f);
        }
        println!("render médio: {:?}/quadro", t1.elapsed() / 60);
        for (n, t) in [(0, 2.0f32), (1, 8.6), (2, 11.45), (3, 17.3)] {
            art.render(t, &mut f);
            let s = 3usize;
            let mut big = vec![0u8; NPX * 4 * s * s];
            for y in 0..KH * s {
                for x in 0..KW * s {
                    let src = ((KH - 1 - y / s) * KW + x / s) * 4;
                    let dst = (y * KW * s + x) * 4;
                    big[dst..dst + 4].copy_from_slice(&f[src..src + 4]);
                }
            }
            let img = Image {
                bytes: big,
                width: (KW * s) as u16,
                height: (KH * s) as u16,
            };
            img.export_png(&format!("{dir}/volcano_{n}.png"));
        }
    }
}
