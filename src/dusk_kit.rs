//! Kit de pixel-art reutilizável para refazer os cenários com qualidade profissional.
//!
//! Junta as duas técnicas de referência do projeto:
//!
//! - **Dusk Patrol**: paleta limitada de
//!   tintas (`paletteHex`), LUT 3D de "tinta mais próxima" com pesos `0.93 / 1.23 / 0.84` e jitter Bayer 4×4
//!   antes de quantizar (`paint()`), nuvens desenhadas em faixas de cor (`highBank`) e perspectiva aérea.
//! - **AMIX PIXEL SIDE** (`splat.js`): a luz contínua vira **níveis inteiros** de uma rampa
//!   (`floor(lf + (bayer - .5) * dith)`), uma **rampa quente** substitui a fria quando a luz pontual
//!   (lava/fogo) domina, transparência por Bayer ("screen-door", sem mistura alfa) e "splats" esféricos
//!   iluminados para fumaça e copas de árvores.
//!
//! Tudo trabalha na resolução virtual `480×270`; as cores finais saem sempre da paleta.

pub const KW: usize = 480;
pub const KH: usize = 270;

// ---------------------------------------------------------------------------
// Paleta
// ---------------------------------------------------------------------------

#[inline]
pub const fn hx(h: u32) -> [u8; 3] {
    [((h >> 16) & 0xFF) as u8, ((h >> 8) & 0xFF) as u8, (h & 0xFF) as u8]
}

/// Converte uma lista de hexadecimais em rampa de cores (avaliado em tempo de compilação).
pub const fn ramp<const N: usize>(h: [u32; N]) -> [[u8; 3]; N] {
    let mut out = [[0u8; 3]; N];
    let mut i = 0;
    while i < N {
        out[i] = hx(h[i]);
        i += 1;
    }
    out
}

/// As 101 tintas do Dusk Patrol, na ordem original das rampas (`paletteHex`).
pub const DUSK_PATROL_INKS: [u32; 101] = [
    // malva-rocha → pêssego
    0x211f2c, 0x2c2836, 0x373142, 0x44384a, 0x514255, 0x604759, 0x725165, 0x855e70, 0x9a6d7d, 0xaf8091,
    0xc7969f, 0xdbabb0, 0xecc3bd, 0xf5d6bc,
    // lavanda-cinza → creme
    0x393745, 0x4a4553, 0x5b5262, 0x6f6371, 0x857585, 0x9a8896, 0xb1a0a9, 0xc6b5b4, 0xdeccbf, 0xf3e5cc,
    0xfff3cf,
    // violeta do céu
    0x50405a, 0x68546c, 0x7d627b, 0x916e87, 0xa17c92, 0xb48c9e, 0xc59aa8, 0xd7acb3, 0xe2b9bc,
    // vermelho quente → creme
    0x543644, 0x714051, 0x8c4850, 0xa64e4d, 0xbb5b4d, 0xce6b50, 0xe17b51, 0xec915c, 0xf4a568, 0xf8b775,
    0xfbc784, 0xffd791, 0xffe3a5, 0xffedb6,
    // ocre / castanho
    0x674b46, 0x805949, 0x966343, 0xad7549, 0xc88b4d, 0xd99e55, 0xe7b864, 0xf2cb7c, 0xf7d897,
    // oliva
    0x474a49, 0x5a5a4a, 0x6e684f, 0x867952, 0xa18e59, 0xb7a367, 0xc9b574, 0xdec68b, 0xe9d39e,
    // verde
    0x283948, 0x304752, 0x39575d, 0x426865, 0x537967, 0x698768, 0x7e935e, 0x97a16c,
    // azul
    0x293e58, 0x354d67, 0x415f77, 0x4d7386, 0x5d8794, 0x76a0a7, 0x95b7b5, 0xb2ccc1, 0xd2deca,
    // azul-petróleo
    0x254c62, 0x2f6474, 0x3c7b86, 0x48939a, 0x60a9a7, 0x7fbdb3, 0xa1cfc1, 0xc5ddc9,
    // rosa-pêssego
    0x615060, 0x826170, 0xa27878, 0xbc8882, 0xd99b87, 0xe7ac91, 0xf1bb9c, 0xf8c9a7, 0xffdbb3, 0xffe5be,
];

/// Tintas emissivas extras para lava/fogo + a cor de contorno do Dusk Patrol (`.161,.148,.195`).
pub const EMBER_INKS: [u32; 12] = [
    0x2a1420, 0x4a1826, 0x701c28, 0x9c2228, 0xc8321f, 0xe8501f, 0xf8762a, 0xffa23a, 0xffcb52, 0xffeb8a,
    0xfffbd0, 0x292632,
];

/// Tintas noturnas: céu índigo, rocha vulcânica cinza-castanha, fumaça e coníferas verde-petróleo.
pub const NIGHT_INKS: [u32; 17] = [
    // céu índigo (topo → horizonte) e halo da lua
    0x15142a, 0x1c1a3a, 0x23204a, 0x2a2550, 0x332d5c, 0x3d3668, 0x4a4478,
    // rocha vulcânica quente-acinzentada
    0x2a2428, 0x3a3236, 0x4a4044, 0x5c5254, 0x6e6466,
    // fumaça
    0x3c3844, 0x5a5560, 0x74707a,
    // coníferas
    0x1e3a36, 0x2c4a42,
];

/// Cor de contorno de objetos do Dusk Patrol (`drawMesh` desenha 4× deslocado ±1 px nesta cor).
pub const OUTLINE: [u8; 3] = hx(0x292632);

const LN: usize = 32;

/// Paleta limitada + LUT 3D (`makePalette` do Dusk Patrol, aqui com 32³ entradas).
pub struct Inks {
    cols: Vec<[u8; 3]>,
    lut: Vec<u8>,
}

impl Inks {
    pub fn new(sets: &[&[u32]]) -> Self {
        let mut cols: Vec<[u8; 3]> = Vec::new();
        for set in sets {
            for &h in set.iter() {
                let c = hx(h);
                if !cols.contains(&c) {
                    cols.push(c);
                }
            }
        }
        assert!(cols.len() <= 256, "paleta limitada a 256 tintas");
        let colf: Vec<[f32; 3]> = cols.iter().map(|&c| f3(c)).collect();
        let mut lut = vec![0u8; LN * LN * LN];
        let k = 1.0 / (LN - 1) as f32;
        for b in 0..LN {
            for g in 0..LN {
                for r in 0..LN {
                    let (fr, fg, fb) = (r as f32 * k, g as f32 * k, b as f32 * k);
                    let mut best = f32::MAX;
                    let mut bi = 0usize;
                    for (i, p) in colf.iter().enumerate() {
                        let dr = fr - p[0];
                        let dg = fg - p[1];
                        let db = fb - p[2];
                        let d = dr * dr * 0.93 + dg * dg * 1.23 + db * db * 0.84;
                        if d < best {
                            best = d;
                            bi = i;
                        }
                    }
                    lut[r + LN * (g + LN * b)] = bi as u8;
                }
            }
        }
        Self { cols, lut }
    }

    /// Tinta mais próxima (sem dithering).
    #[inline]
    pub fn snap(&self, c: [f32; 3]) -> [u8; 3] {
        let q = |v: f32| ((v.clamp(0.0, 1.0) * (LN - 1) as f32) + 0.5) as usize;
        self.cols[self.lut[q(c[0]) + LN * (q(c[1]) + LN * q(c[2]))] as usize]
    }

    /// `paint()` do Dusk Patrol: soma o jitter Bayer e quantiza na paleta.
    #[inline]
    pub fn paint(&self, c: [f32; 3], x: i32, y: i32, jitter: f32) -> [u8; 3] {
        let j = (bayer4(x, y) - 0.5) * jitter;
        self.snap([c[0] + j, c[1] + j, c[2] + j])
    }
}

#[inline]
pub fn f3(c: [u8; 3]) -> [f32; 3] {
    [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]
}

#[inline]
pub fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

// ---------------------------------------------------------------------------
// Bayer, rampas e luz em degraus (AMIX)
// ---------------------------------------------------------------------------

#[inline]
pub fn bayer4(x: i32, y: i32) -> f32 {
    const M: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let idx = ((y & 3) as usize) << 2 | (x & 3) as usize;
    (M[idx] as f32 + 0.5) / 16.0
}

/// Nível inteiro de uma rampa com `n` tons: `floor(v·n + (bayer − ½)·dith)`.
/// `dith = 0` dá faixas limpas; `dith ≈ 0.5` (AMIX) só pontilha a fronteira entre dois tons.
#[inline]
pub fn level(v: f32, n: usize, x: i32, y: i32, dith: f32) -> usize {
    let lf = v * n as f32 + (bayer4(x, y) - 0.5) * dith;
    (lf.floor().max(0.0) as usize).min(n - 1)
}

#[inline]
pub fn pick(ramp: &[[u8; 3]], v: f32, x: i32, y: i32, dith: f32) -> [u8; 3] {
    ramp[level(v, ramp.len(), x, y, dith)]
}

/// Iluminação em degraus do AMIX: `tot` = ambiente + sol + luz pontual, `pl` = parcela da luz pontual.
/// Quando a luz pontual domina (`warm_k·pl/tot` acima de ½, com ruído Bayer), usa a rampa quente.
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn pick_lit(
    cool: &[[u8; 3]],
    warm: &[[u8; 3]],
    tot: f32,
    pl: f32,
    warm_k: f32,
    bias: f32,
    x: i32,
    y: i32,
    dith: f32,
) -> [u8; 3] {
    let n = cool.len();
    let th = bayer4(x, y);
    let lf = tot * n as f32 + bias + (th - 0.5) * dith;
    let l = (lf.floor().max(0.0) as usize).min(n - 1);
    if warm_k * pl / (tot + 0.001) + (th - 0.5) * 0.4 > 0.5 {
        warm[l.min(warm.len() - 1)]
    } else {
        cool[l]
    }
}

#[inline]
pub fn smooth(e0: f32, e1: f32, v: f32) -> f32 {
    let t = ((v - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}

#[inline]
pub fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// ---------------------------------------------------------------------------
// Ruído
// ---------------------------------------------------------------------------

#[inline]
pub fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(1_442_695_041);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}

#[inline]
pub fn hash1(i: i32, seed: u32) -> f32 {
    hash2(i, 0x5bd1, seed)
}

#[inline]
pub fn vnoise(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(ix, iy, seed);
    let b = hash2(ix + 1, iy, seed);
    let c = hash2(ix, iy + 1, seed);
    let d = hash2(ix + 1, iy + 1, seed);
    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uy
}

pub fn fbm(x: f32, y: f32, seed: u32, octaves: usize) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 0.5, 1.0, 0.0);
    for o in 0..octaves {
        sum += vnoise(x * freq, y * freq, seed.wrapping_add(o as u32 * 97)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

/// Ruído de cristas (vales esculpidos e cumes afiados).
pub fn ridge_fbm(x: f32, y: f32, seed: u32, octaves: usize) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 0.55, 1.0, 0.0);
    for o in 0..octaves {
        let n = vnoise(x * freq, y * freq, seed.wrapping_add(o as u32 * 131));
        let r = 1.0 - (n * 2.0 - 1.0).abs();
        sum += r * r * amp;
        norm += amp;
        amp *= 0.48;
        freq *= 2.12;
    }
    sum / norm
}

const CN: usize = 64;

/// Ruído celular (Worley) com os pontos pré-sorteados num toro 64×64 (barato o bastante para cada quadro).
/// `F2 − F1` ≈ 0 na fronteira entre células → rachaduras entre placas de crosta de lava.
pub struct CellNoise {
    pts: Vec<(f32, f32, f32)>,
}

impl CellNoise {
    pub fn new(seed: u32) -> Self {
        let mut pts = Vec::with_capacity(CN * CN);
        for cy in 0..CN as i32 {
            for cx in 0..CN as i32 {
                pts.push((
                    0.15 + 0.7 * hash2(cx, cy, seed),
                    0.15 + 0.7 * hash2(cx, cy, seed.wrapping_add(1)),
                    hash2(cx, cy, seed.wrapping_add(2)),
                ));
            }
        }
        Self { pts }
    }

    /// Devolve `(F1, F2 − F1, hash da célula)`.
    #[inline]
    pub fn sample(&self, u: f32, v: f32) -> (f32, f32, f32) {
        let iu = u.floor() as i32;
        let iv = v.floor() as i32;
        let fu = u - iu as f32;
        let fv = v - iv as f32;
        let (mut f1, mut f2, mut id) = (9.0f32, 9.0f32, 0.0f32);
        for dj in -1..=1i32 {
            let row = ((iv + dj) & (CN as i32 - 1)) as usize * CN;
            for di in -1..=1i32 {
                let (ox, oy, h) = self.pts[row + ((iu + di) & (CN as i32 - 1)) as usize];
                let dx = fu - (di as f32 + ox);
                let dy = fv - (dj as f32 + oy);
                let d = dx * dx + dy * dy;
                if d < f1 {
                    f2 = f1;
                    f1 = d;
                    id = h;
                } else if d < f2 {
                    f2 = d;
                }
            }
        }
        let (f1, f2) = (f1.sqrt(), f2.sqrt());
        (f1, f2 - f1, id)
    }
}

const TN: usize = 64;

/// Ruído periódico 64×64 pré-calculado: amostragem barata a cada quadro para o "color cycling" da lava.
pub struct TileNoise {
    v: Vec<f32>,
}

impl TileNoise {
    pub fn new(seed: u32) -> Self {
        let mut v = vec![0.0f32; TN * TN];
        let octaves: [(i32, f32); 4] = [(4, 0.50), (8, 0.27), (16, 0.15), (32, 0.08)];
        for y in 0..TN {
            for x in 0..TN {
                let mut s = 0.0;
                for (o, &(p, amp)) in octaves.iter().enumerate() {
                    let fx = x as f32 * p as f32 / TN as f32;
                    let fy = y as f32 * p as f32 / TN as f32;
                    s += periodic_vnoise(fx, fy, p, seed.wrapping_add(o as u32 * 71)) * amp;
                }
                v[y * TN + x] = s;
            }
        }
        let (lo, hi) = v
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &a| (lo.min(a), hi.max(a)));
        let k = 1.0 / (hi - lo).max(1e-6);
        for a in v.iter_mut() {
            *a = (*a - lo) * k;
        }
        Self { v }
    }

    /// Amostra bilinear com repetição; `u`, `v` em texels (período 64).
    #[inline]
    pub fn sample(&self, u: f32, v: f32) -> f32 {
        let fu = u.floor();
        let fv = v.floor();
        let tu = u - fu;
        let tv = v - fv;
        let x0 = (fu as i32).rem_euclid(TN as i32) as usize;
        let y0 = (fv as i32).rem_euclid(TN as i32) as usize;
        let x1 = (x0 + 1) & (TN - 1);
        let y1 = (y0 + 1) & (TN - 1);
        let a = self.v[y0 * TN + x0];
        let b = self.v[y0 * TN + x1];
        let c = self.v[y1 * TN + x0];
        let d = self.v[y1 * TN + x1];
        let top = a + (b - a) * tu;
        let bot = c + (d - c) * tu;
        top + (bot - top) * tv
    }
}

fn periodic_vnoise(x: f32, y: f32, p: i32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let h = |i: i32, j: i32| hash2(i.rem_euclid(p), j.rem_euclid(p), seed);
    let top = h(ix, iy) + (h(ix + 1, iy) - h(ix, iy)) * ux;
    let bot = h(ix, iy + 1) + (h(ix + 1, iy + 1) - h(ix, iy + 1)) * ux;
    top + (bot - top) * uy
}

/// Gerador linear congruente idêntico ao `rand()` do worker do Dusk Patrol.
pub struct Lcg(u32);

impl Lcg {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 as f32 / 4_294_967_296.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inks_snap_returns_exact_palette_entries() {
        let inks = Inks::new(&[&DUSK_PATROL_INKS, &EMBER_INKS]);
        for &h in DUSK_PATROL_INKS.iter().chain(EMBER_INKS.iter()) {
            let c = inks.snap(f3(hx(h)));
            let d: i32 = (0..3).map(|k| (c[k] as i32 - hx(h)[k] as i32).abs()).sum();
            assert!(d < 40, "tinta {h:06x} quantizou longe demais: {c:?}");
        }
    }

    #[test]
    fn levels_are_bounded() {
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(level(-3.0, 9, x, y, 0.5), 0);
                assert_eq!(level(7.0, 9, x, y, 0.5), 8);
            }
        }
    }

    #[test]
    fn tile_noise_is_periodic_and_normalized() {
        let n = TileNoise::new(7);
        assert!((n.sample(3.25, 9.5) - n.sample(3.25 + 64.0, 9.5 - 128.0)).abs() < 1e-5);
        for i in 0..200 {
            let v = n.sample(i as f32 * 0.37, i as f32 * 0.91);
            assert!((0.0..=1.0).contains(&v));
        }
    }
}
