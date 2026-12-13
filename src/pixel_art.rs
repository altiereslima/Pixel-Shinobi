//! Gerador procedural pixel-a-pixel de cenários realistas em `480×270`
//! — estética **PIXEL SHINOBI × DUSK PATROL**:
//! - Cordilheiras alpinas esculpidas por `ridge_fbm` com faces de luz/sombra, neve e floresta pontilhada
//! - Nuvens cumulostratus alongadas com topo creme-pêssego e base violeta-ardósia (Bayer 4×4)
//! - Pinheiros coníferos detalhados, bordos frondosos assimétricos e cerejeiras Sakura retorcidas
//! - Água em perspectiva com reflexo ondulado e cintilações especulares pixel-a-pixel (`glints`)
//! - Arquitetura japonesa realista (telhados curvos, pagodes, Torii, lanternas Tōrō, pontes de tábuas).

use macroquad::prelude::*;

use crate::stages::{StageTheme, VirtualArenaRect, VIRT_H, VIRT_W};

const W: usize = VIRT_W as usize; // 480
const H: usize = VIRT_H as usize; // 270

struct PixelCanvas {
    data: Vec<[f32; 3]>,
}

impl PixelCanvas {
    fn new(bg: [f32; 3]) -> Self {
        Self {
            data: vec![bg; W * H],
        }
    }

    #[inline]
    fn set(&mut self, x: i32, y: i32, c: [f32; 3]) {
        if x >= 0 && x < W as i32 && y >= 0 && y < H as i32 {
            self.data[y as usize * W + x as usize] = c;
        }
    }

    #[inline]
    fn get(&self, x: i32, y: i32) -> [f32; 3] {
        let cx = x.clamp(0, W as i32 - 1) as usize;
        let cy = y.clamp(0, H as i32 - 1) as usize;
        self.data[cy * W + cx]
    }

    #[inline]
    fn blend(&mut self, x: i32, y: i32, c: [f32; 3], a: f32) {
        if x >= 0 && x < W as i32 && y >= 0 && y < H as i32 {
            let idx = y as usize * W + x as usize;
            let dst = self.data[idx];
            let a = a.clamp(0.0, 1.0);
            let inv = 1.0 - a;
            self.data[idx] = [
                dst[0] * inv + c[0] * a,
                dst[1] * inv + c[1] * a,
                dst[2] * inv + c[2] * a,
            ];
        }
    }

    fn into_texture(self) -> Texture2D {
        let mut bytes = vec![255u8; W * H * 4];
        for y in 0..H {
            for x in 0..W {
                let c = self.data[y * W + x];
                let o = (y * W + x) * 4;
                bytes[o] = (c[0].clamp(0.0, 1.0) * 255.0) as u8;
                bytes[o + 1] = (c[1].clamp(0.0, 1.0) * 255.0) as u8;
                bytes[o + 2] = (c[2].clamp(0.0, 1.0) * 255.0) as u8;
                bytes[o + 3] = 255;
            }
        }
        let img = Image {
            bytes,
            width: W as u16,
            height: H as u16,
        };
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        tex
    }
}

#[inline]
fn rgb_hex(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
    ]
}

#[inline]
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[inline]
fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393)
        ^ (y as u32).wrapping_mul(668265263)
        ^ seed.wrapping_mul(1442695041);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65535.0
}

#[inline]
fn vnoise(x: f32, y: f32, seed: u32) -> f32 {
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
    (a + (b - a) * ux) + ((c + (d - c) * ux) - (a + (b - a) * ux)) * uy
}

fn fbm(x: f32, y: f32, seed: u32, octaves: usize) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut norm = 0.0;
    for o in 0..octaves {
        sum += vnoise(x * freq, y * freq, seed.wrapping_add(o as u32 * 97)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }
    sum / norm
}

/// Ruído de cristas alpinas realistas (picos afiados e vales esculpidos, estilo Dusk Patrol!).
fn ridge_fbm(x: f32, y: f32, seed: u32, octaves: usize) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.55;
    let mut freq = 1.0;
    let mut norm = 0.0;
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

#[inline]
fn bayer4(x: i32, y: i32) -> f32 {
    const M: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let idx = ((y.rem_euclid(4) as usize) << 2) | (x.rem_euclid(4) as usize);
    (M[idx] as f32 + 0.5) / 16.0
}

#[inline]
fn ramp_dither(ramp: &[[f32; 3]], val: f32, x: i32, y: i32) -> [f32; 3] {
    let max_i = (ramp.len() - 1) as f32;
    let scaled = val.clamp(0.0, 1.0) * max_i;
    let lo = scaled.floor() as usize;
    let hi = (lo + 1).min(ramp.len() - 1);
    let frac = scaled - lo as f32;
    if frac > bayer4(x, y) {
        ramp[hi]
    } else {
        ramp[lo]
    }
}

/// Gera a textura pixel-art realista `480×270` para o cenário escolhido.
pub fn bake_stage_texture(stage: StageTheme, rect: &VirtualArenaRect) -> Texture2D {
    let mut cv = PixelCanvas::new([0.04, 0.05, 0.09]);
    match stage {
        StageTheme::SanctuaryIsle => paint_sanctuary_peak(&mut cv, rect),
        StageTheme::AutumnLake => paint_autumn_lake_dusk(&mut cv, rect),
        StageTheme::MoonlitDojo => paint_moonlit_dojo_kyoto(&mut cv, rect),
        // Cenário 4 refeito do zero com camada viva: ver `stage_volcano.rs`.
        StageTheme::CrimsonAbyss => return crate::stage_volcano::VolcanoStage::new(rect).still_texture(),
        StageTheme::EmeraldFalls => paint_emerald_falls_fjord(&mut cv, rect),
    }
    cv.into_texture()
}

// ===========================================================================
// PINCÉIS REALISTAS ESTILO DUSK PATROL (Nuvens, Cordilheiras, Pinheiros, Água, Pontes)
// ===========================================================================

/// Pinta bancos de nuvens cumulostratus realistas (base plana na sombra + topo volumoso iluminado).
fn paint_dusk_cloud_bank(
    cv: &mut PixelCanvas,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    seed: u32,
    ramp: &[[f32; 3]],
    light_x: f32,
) {
    // 5 lóbulos sobrepostos com base alinhada (cumulus real, não oval simétrico!)
    let lobes: [(f32, f32, f32, f32); 5] = [
        (0.00, -0.05, 0.62, 0.88),
        (-0.46, 0.14, 0.44, 0.56),
        (0.48, 0.16, 0.46, 0.54),
        (-0.22, -0.22, 0.42, 0.68),
        (0.24, -0.18, 0.44, 0.64),
    ];

    let x0 = (cx - rx * 1.15).max(0.0) as i32;
    let x1 = (cx + rx * 1.15).min((W - 1) as f32) as i32;
    let y0 = (cy - ry * 1.25).max(0.0) as i32;
    let y1 = (cy + ry * 0.72).min((H - 1) as f32) as i32;

    for y in y0..=y1 {
        let ny = (y as f32 - cy) / ry;
        for x in x0..=x1 {
            let nx = (x as f32 - cx) / rx;
            let mut best = 99.0f32;
            let mut best_ny = ny;
            for &(ox, oy, lrx, lry) in &lobes {
                let dx = (nx - ox) / lrx;
                let dy = (ny - oy) / lry;
                // Achatamento realista na base da nuvem
                let dy_flat = if dy > 0.12 { dy * 1.75 } else { dy };
                let n = (fbm(x as f32 * 0.065, y as f32 * 0.085, seed, 3) - 0.5) * 0.36;
                let d = (dx * dx + dy_flat * dy_flat).sqrt() + n;
                if d < best {
                    best = d;
                    best_ny = dy;
                }
            }
            if best < 1.0 {
                // Iluminação vindo da direção do sol (`light_x`) + topo iluminado + base em sombra ardósia
                let sun_side = ((light_x - x as f32) / 160.0).clamp(-1.0, 1.0);
                let rim = if best > 0.74 && ny < 0.0 { 0.24 } else { 0.0 };
                let under = if ny > 0.22 { -0.34 } else { 0.0 };
                let puff = (fbm(x as f32 * 0.11, y as f32 * 0.13, seed + 17, 2) - 0.5) * 0.24;
                let lum = (0.58 - best_ny * 0.42 + sun_side * 0.12 + rim + under + puff)
                    .clamp(0.0, 1.0);
                let col = ramp_dither(ramp, lum, x, y);
                // Borda suavemente ditherizada no céu
                if best < 0.86 || (1.0 - best) / 0.14 > bayer4(x, y) {
                    cv.set(x, y, col);
                }
            }
        }
    }
}

/// Pinta uma cordilheira alpina realista com cristas `ridge_fbm`, calotas de neve,
/// floresta pontilhada nas encostas (estilo Dusk Patrol!) e névoa atmosférica na base.
#[allow(clippy::too_many_arguments)]
fn paint_dusk_mountain_range(
    cv: &mut PixelCanvas,
    base_y: i32,
    max_height: f32,
    freq: f32,
    seed: u32,
    light_dir_x: f32, // +1 = luz vindo da direita, -1 = da esquerda
    rock_ramp: &[[f32; 3]],
    haze_col: [f32; 3],
    haze_strength: f32,
    snow_line: Option<(f32, [f32; 3], [f32; 3])>, // (altura 0..1, sombra neve, luz neve)
    forest_dapple: Option<(&[[f32; 3]], f32)>,   // (paleta folhagem encosta, teto 0..1)
) {
    let mut heights = vec![0.0f32; W];
    for x in 0..W {
        let fx = x as f32;
        let macro_shape = ridge_fbm(fx * freq, 1.7, seed, 4);
        let valley = 0.55 + 0.45 * (fx * 0.011 + seed as f32 * 0.3).sin().abs();
        let detail = (fbm(fx * freq * 3.8, 5.2, seed + 41, 2) - 0.5) * 0.12;
        heights[x] = ((macro_shape * 0.86 + detail) * valley * max_height).max(4.0);
    }

    for x in 0..W {
        let h = heights[x];
        let h_prev = heights[x.saturating_sub(2)];
        let h_next = heights[(x + 2).min(W - 1)];
        let slope = (h_next - h_prev) * 0.25;
        let top_y = (base_y as f32 - h).round() as i32;

        for y in top_y.max(0)..=base_y.min(H as i32 - 1) {
            let depth_from_peak = ((y - top_y) as f32 / h.max(1.0)).clamp(0.0, 1.0);
            let alt = 1.0 - depth_from_peak; // 1 = cume, 0 = base

            // Relevo interno da face da montanha (sulcos e ravinas realistas!)
            let gully = ridge_fbm(x as f32 * 0.045, y as f32 * 0.065, seed + 77, 3);
            let gully_next = ridge_fbm((x as f32 + 2.0) * 0.045, y as f32 * 0.065, seed + 77, 3);
            let face_n = (slope * 0.55 + (gully_next - gully) * 3.2) * light_dir_x;

            let rock_lum = (0.44 + face_n * 0.48 + alt * 0.18 + (gully - 0.5) * 0.22).clamp(0.0, 1.0);
            let mut col = ramp_dither(rock_ramp, rock_lum, x as i32, y);

            // Calotas de neve/gelo nos cumes altos (igual ao pico azul-gelo esquerdo do Dusk Patrol!)
            if let Some((s_line, snow_sh, snow_hi)) = snow_line {
                let snow_noise = (fbm(x as f32 * 0.08, y as f32 * 0.08, seed + 91, 2) - 0.5) * 0.16;
                if alt + snow_noise > s_line && (h / max_height) > 0.55 {
                    let s_col = if face_n > -0.05 { snow_hi } else { snow_sh };
                    let s_blend = ((alt + snow_noise - s_line) * 4.5).clamp(0.0, 1.0);
                    if s_blend > bayer4(x as i32, y) * 0.85 {
                        col = s_col;
                    }
                }
            }

            // Floresta pontilhada nas encostas inferiores (marca registrada das montanhas do Dusk Patrol!)
            if let Some((pal, tree_ceil)) = forest_dapple {
                let tree_n = (fbm(x as f32 * 0.09, y as f32 * 0.11, seed + 123, 2) - 0.5) * 0.18;
                if alt + tree_n < tree_ceil {
                    let dapple = hash2(x as i32 / 2, y / 2, seed + 211);
                    let cluster = fbm(x as f32 * 0.18, y as f32 * 0.22, seed + 222, 2);
                    if cluster > 0.34 {
                        let pick = ((dapple * pal.len() as f32) as usize).min(pal.len() - 1);
                        let lit_boost = if face_n > 0.05 { 1.12 } else { 0.80 };
                        let mut tc = pal[pick];
                        tc = [
                            (tc[0] * lit_boost).clamp(0.0, 1.0),
                            (tc[1] * lit_boost).clamp(0.0, 1.0),
                            (tc[2] * lit_boost).clamp(0.0, 1.0),
                        ];
                        if cluster > 0.44 || bayer4(x as i32, y) < 0.65 {
                            col = tc;
                        }
                    }
                }
            }

            // Perspectiva aérea realista (névoa atmosférica mais forte na base da montanha!)
            let fog = (depth_from_peak * 0.58 + 0.18) * haze_strength;
            if fog > 0.01 {
                col = lerp3(col, haze_col, fog.clamp(0.0, 0.85));
            }
            cv.set(x as i32, y, col);
        }
    }
}

/// Pinta um pinheiro conífero realista em camadas escalonadas de galhos (estilo Dusk Patrol & Mockup!).
fn paint_realistic_pine(
    cv: &mut PixelCanvas,
    cx: i32,
    base_y: i32,
    height: i32,
    half_w: f32,
    seed: u32,
    pal: &[[f32; 3]],
    light_dir_x: f32,
) {
    let trunk_h = (height / 5).max(4);
    let bark_dark = rgb_hex(0x281814);
    let bark_lit = rgb_hex(0x5a3626);
    for ty in 0..trunk_h {
        let y = base_y - ty;
        cv.set(cx - 1, y, if light_dir_x < 0.0 { bark_lit } else { bark_dark });
        cv.set(cx, y, bark_lit);
        cv.set(cx + 1, y, if light_dir_x > 0.0 { bark_lit } else { bark_dark });
    }

    let crown_bot = base_y - trunk_h + 2;
    let crown_h = (height - trunk_h + 2).max(8);
    let tiers = (crown_h / 5).max(4);

    for dy in 0..crown_h {
        let y = crown_bot - dy;
        let t = dy as f32 / crown_h as f32; // 0 = base, 1 = ponta
        // Serrilhado natural de galhos de pinheiro em degraus!
        let tier_phase = (t * tiers as f32).fract();
        let tier_flare = 1.0 - tier_phase * 0.48;
        let profile = (1.0 - t * 0.92).powf(0.88) * half_w * tier_flare;
        let jitter = (hash2(cx, y, seed) - 0.5) * 2.2;
        let span = (profile + jitter).max(0.6).round() as i32;

        for dx in -span..=span {
            let x = cx + dx;
            let nx = dx as f32 / (span as f32 + 1.0);
            let is_edge = dx.abs() == span && (hash2(x, y, seed + 5) > 0.45);
            if is_edge && span > 2 {
                // Contorno escuro fino só nas pontinhas sombreadas
                cv.set(x, y, pal[0]);
                continue;
            }
            let side = nx * light_dir_x * 0.45;
            let top_tier = (1.0 - tier_phase) * 0.25;
            let tex = (hash2(x, y, seed + 19) - 0.5) * 0.22;
            let lum = (0.46 + side + t * 0.22 + top_tier + tex).clamp(0.0, 1.0);
            cv.set(x, y, ramp_dither(pal, lum, x, y));
        }
    }
    cv.set(cx, crown_bot - crown_h, pal[pal.len() - 1]);
}

/// Pinta uma árvore folhosa realista e assimétrica (nada de bolinha redonda!) com galhos visíveis.
fn paint_realistic_broadleaf(
    cv: &mut PixelCanvas,
    cx: i32,
    base_y: i32,
    scale: f32,
    seed: u32,
    pal: &[[f32; 3]],
    light_dir: (f32, f32),
) {
    let trunk_h = (scale * 1.15).max(8.0) as i32;
    let trunk_w = (scale * 0.16).max(1.5) as i32;
    let bark = [rgb_hex(0x281713), rgb_hex(0x4a2a1e), rgb_hex(0x764730)];

    // Tronco levemente curvado + 2 galhos principais
    for ty in 0..=trunk_h {
        let y = base_y - ty;
        let lean = ((ty as f32 / trunk_h as f32) * (hash2(cx, 1, seed) - 0.5) * 4.0) as i32;
        let flare = if ty < 3 { 1 } else { 0 };
        for dx in -(trunk_w + flare)..=(trunk_w + flare) {
            let shade = if (dx as f32) * light_dir.0 > 0.0 { 0.85 } else { 0.22 };
            cv.set(cx + lean + dx, y, ramp_dither(&bark, shade, cx + dx, y));
        }
        // Galhos saindo no topo do tronco
        if ty > trunk_h * 2 / 3 {
            let b = ty - trunk_h * 2 / 3;
            cv.set(cx + lean - b, y, bark[0]);
            cv.set(cx + lean + b, y, bark[1]);
        }
    }

    // 7 tufos assimétricos de folhagem em camadas (silhueta recortada realista!)
    let crown_y = base_y as f32 - trunk_h as f32 * 0.92;
    let lean_top = ((hash2(cx, 1, seed) - 0.5) * 4.0) as i32;
    let clusters: [(f32, f32, f32, f32); 7] = [
        (-0.56, 0.10, 0.52, 0.44),
        (0.58, 0.14, 0.50, 0.42),
        (-0.32, -0.34, 0.52, 0.46),
        (0.36, -0.28, 0.48, 0.44),
        (0.02, -0.52, 0.46, 0.40),
        (0.00, 0.06, 0.58, 0.46),
        (-0.14, -0.14, 0.48, 0.44),
    ];

    let rx = (scale * 1.35) as i32;
    let ry = (scale * 1.15) as i32;
    for dy in -ry..=ry {
        for dx in -rx..=rx {
            let x = cx + lean_top + dx;
            let y = crown_y as i32 + dy;
            let px = dx as f32 / scale;
            let py = dy as f32 / scale;

            let mut best = 99.0f32;
            let mut bnx = 0.0f32;
            let mut bny = 0.0f32;
            for &(ox, oy, crx, cry) in &clusters {
                let lx = (px - ox) / crx;
                let ly = (py - oy) / cry;
                let leaf_edge = (fbm(x as f32 * 0.34, y as f32 * 0.34, seed, 2) - 0.5) * 0.46;
                let d = (lx * lx + ly * ly).sqrt() + leaf_edge;
                if d < best {
                    best = d;
                    bnx = lx;
                    bny = ly;
                }
            }
            if best < 1.0 {
                // Pequenas aberturas naturais deixando ver o céu/galhos
                if best > 0.86 && hash2(x, y, seed + 33) < 0.32 {
                    continue;
                }
                let nx = (px * 0.45 + bnx * 0.55).clamp(-1.0, 1.0);
                let ny = (py * 0.45 + bny * 0.55).clamp(-1.0, 1.0);
                let ndl = nx * light_dir.0 + ny * light_dir.1;
                let tex = (fbm(x as f32 * 0.48, y as f32 * 0.48, seed + 51, 2) - 0.5) * 0.40;
                let base_ao = if py > 0.22 { -0.24 } else { 0.0 };
                let lum = (0.50 + ndl * 0.48 + tex + base_ao).clamp(0.0, 1.0);
                cv.set(x, y, ramp_dither(pal, lum, x, y));
            }
        }
    }
}

/// Pinta uma cerejeira Sakura japonesa realista com tronco inclinado e nuvens horizontais de flores.
fn paint_realistic_sakura(
    cv: &mut PixelCanvas,
    base_x: i32,
    base_y: i32,
    lean_dir: f32, // +1 inclina p/ direita, -1 p/ esquerda
    scale: f32,
    seed: u32,
    pal: &[[f32; 3]],
) {
    let bark_lo = rgb_hex(0x140e18);
    let bark_hi = rgb_hex(0x362436);
    let h = (scale * 1.8) as i32;
    let mut top_x = base_x;
    for ty in 0..=h {
        let u = ty as f32 / h.max(1) as f32;
        let x = base_x + (u.powf(1.3) * lean_dir * scale * 0.95) as i32;
        let y = base_y - ty;
        let thick = ((1.0 - u * 0.65) * 2.6).max(1.0) as i32;
        for dx in -thick..=thick {
            cv.set(x + dx, y, if dx == 0 { bark_hi } else { bark_lo });
        }
        top_x = x;
    }

    // 4 bancos horizontais de flores Sakura em camadas elegantes (estética japonesa autêntica!)
    let boughs: [(f32, f32, f32, f32); 4] = [
        (0.0, 0.0, scale * 1.15, scale * 0.42),
        (lean_dir * scale * 0.72, -scale * 0.24, scale * 0.95, scale * 0.36),
        (-lean_dir * scale * 0.46, -scale * 0.16, scale * 0.72, scale * 0.32),
        (lean_dir * scale * 0.22, -scale * 0.52, scale * 0.82, scale * 0.34),
    ];
    let crown_y = base_y - h;
    for &(ox, oy, rx, ry) in &boughs {
        let cx = top_x as f32 + ox;
        let cy = crown_y as f32 + oy;
        for y in (cy - ry - 4.0) as i32..=(cy + ry + 4.0) as i32 {
            for x in (cx - rx - 4.0) as i32..=(cx + rx + 4.0) as i32 {
                let nx = (x as f32 - cx) / rx;
                let ny = (y as f32 - cy) / ry;
                let n = (fbm(x as f32 * 0.28, y as f32 * 0.32, seed, 2) - 0.5) * 0.48;
                let d = (nx * nx + ny * ny).sqrt() + n;
                if d < 1.0 {
                    if d > 0.85 && hash2(x, y, seed + 7) < 0.35 {
                        continue;
                    }
                    let lum = (0.58 - ny * 0.42 + (hash2(x, y, seed + 13) - 0.5) * 0.24).clamp(0.0, 1.0);
                    cv.set(x, y, ramp_dither(pal, lum, x, y));
                }
            }
        }
    }
}

/// Pinta água realista com reflexo ondulado, variação de cor em perspectiva e micro-cintilações (`glints`)!
#[allow(clippy::too_many_arguments)]
fn paint_realistic_water(
    cv: &mut PixelCanvas,
    water_top: i32,
    water_bot: i32,
    light_x: f32,
    near_col: [f32; 3],
    far_col: [f32; 3],
    glint_col: [f32; 3],
    refl_strength: f32,
    seed: u32,
) {
    let span = (water_bot - water_top).max(1) as f32;
    for y in water_top..water_bot.min(H as i32) {
        let depth = ((y - water_top) as f32 / span).clamp(0.0, 1.0);
        // Perspectiva: ondas mais finas perto do horizonte, mais largas no primeiro plano
        let wave_freq = 0.65 - depth * 0.38;
        for x in 0..W as i32 {
            let ripple = ((y as f32 * wave_freq
                + fbm(x as f32 * 0.06, y as f32 * 0.22, seed, 2) * 5.2)
                .sin()
                * (1.2 + depth * 2.6)) as i32;
            let src_y = (water_top - 1 - ((y - water_top) as f32 * 0.85) as i32).max(0);
            let refl = cv.get(x + ripple, src_y);

            let base_water = lerp3(far_col, near_col, depth.powf(0.82));
            // Ligeira variação horizontal de correnteza (como na água azul-petróleo -> prata do Dusk Patrol!)
            let sun_prox = (1.0 - ((x as f32 - light_x).abs() / (W as f32 * 0.55))).clamp(0.0, 1.0);
            let tinted_water = lerp3(base_water, lerp3(base_water, glint_col, 0.24), sun_prox * 0.45);
            let mut col = lerp3(tinted_water, refl, refl_strength * (1.0 - depth * 0.42));

            // Micro-linhas sutis de marola
            let marola = fbm(x as f32 * 0.08, y as f32 * 0.55, seed + 23, 2);
            if marola > 0.68 {
                col = lerp3(col, glint_col, 0.14 * (1.0 - depth * 0.3));
            } else if marola < 0.30 {
                col = lerp3(col, [col[0] * 0.72, col[1] * 0.75, col[2] * 0.82], 0.38);
            }

            // Cone de cintilações especulares pixel-a-pixel sob o sol/lua (ASSINATURA DUSK PATROL!)
            let cone_w = 14.0 + depth * 86.0;
            let dx = (x as f32 - light_x).abs();
            if dx < cone_w {
                let falloff = (1.0 - dx / cone_w).powf(1.4);
                let sparkle = hash2(x / 2, y, seed + 99);
                let band = fbm(x as f32 * 0.16, y as f32 * 0.65, seed + 71, 2);
                if sparkle < falloff * 0.44 && band > 0.48 {
                    col = lerp3(col, glint_col, (0.55 + falloff * 0.45).clamp(0.0, 1.0));
                }
            }

            cv.set(x, y, col);
        }
    }
}

/// Pinta ponte artesanal de madeira em perspectiva (tábuas detalhadas, postes, cordas duplas e juncos!).
fn paint_realistic_bridge(
    cv: &mut PixelCanvas,
    x0: i32,
    x1: i32,
    floor_y: i32,
    wood_pal: &[[f32; 3]],
    rope_hi: [f32; 3],
    rope_lo: [f32; 3],
    draw_reeds: bool,
    seed: u32,
) {
    let ink = rgb_hex(0x160e10);

    // 1. Estacas submersas com sombra e espuma branca na linha d'água
    let span = (x1 - x0).max(1);
    let pilings = [
        x0 + 22,
        x0 + span / 4,
        x0 + span / 2,
        x0 + (span * 3) / 4,
        x1 - 22,
    ];
    for &px in &pilings {
        for y in (floor_y + 10)..H as i32 {
            let water_fade = ((y - (floor_y + 10)) as f32 / 26.0).clamp(0.0, 1.0);
            for dx in -3..=3 {
                let shade = if dx == -3 || dx == 3 {
                    ink
                } else if dx < 0 {
                    wood_pal[2]
                } else if dx == 0 {
                    wood_pal[1]
                } else {
                    wood_pal[0]
                };
                cv.set(px + dx, y, lerp3(shade, rgb_hex(0x142230), water_fade * 0.45));
            }
        }
        // Espuma discreta na base da estaca
        for dx in -5..=5 {
            if hash2(px + dx, floor_y + 24, seed + 8) > 0.42 {
                cv.blend(px + dx, (floor_y + 24).min(H as i32 - 2), rgb_hex(0xdce8f0), 0.35);
            }
        }
    }

    // 2. Postes do corrimão e cordas duplas em catenária (estilo mockup!)
    let post_step = 54;
    let mut posts = Vec::new();
    let mut px = x0 + 18;
    while px <= x1 - 16 {
        posts.push(px);
        px += post_step;
    }
    if let Some(&last) = posts.last() {
        if x1 - 18 - last > 24 {
            posts.push(x1 - 18);
        }
    }

    // Cordas duplas entre postes (atrás dos lutadores, acima do piso!)
    for pair in posts.windows(2) {
        let p0 = pair[0];
        let p1 = pair[1];
        let dist = (p1 - p0).max(1) as f32;
        for rx in p0..=p1 {
            let u = (rx - p0) as f32 / dist;
            let sag1 = (u * (1.0 - u)) * 18.0;
            let sag2 = (u * (1.0 - u)) * 11.0;
            let ry1 = (floor_y as f32 - 14.0 + sag1).round() as i32;
            let ry2 = (floor_y as f32 - 6.0 + sag2).round() as i32;
            cv.set(rx, ry1, rope_hi);
            cv.set(rx, ry1 + 1, rope_lo);
            cv.set(rx, ry2, rope_lo);
        }
    }

    // Postes torneados com destaque e contorno escuro
    for &p in &posts {
        for dy in -18..=2 {
            let y = floor_y + dy;
            let is_cap = dy == -18 || dy == -17;
            let hw: i32 = if is_cap { 3 } else { 2 };
            for dx in -hw..=hw {
                let col = if dx.abs() == hw || dy == -18 {
                    ink
                } else if dx < 0 {
                    wood_pal[3]
                } else if dx == 0 {
                    wood_pal[2]
                } else {
                    wood_pal[0]
                };
                cv.set(p + dx, y, col);
            }
        }
    }

    // 3. Tablado principal em perspectiva (superfície superior com tábuas + viga lateral sombreada)
    for y in (floor_y - 2)..=(floor_y + 11) {
        let dy = y - (floor_y - 2);
        for x in x0..=x1 {
            // Inclinação leve de perspectiva nas frestas das tábuas (convergem para o centro!)
            let persp = ((x - W as i32 / 2) as f32 / (W as f32 * 0.5)) * (dy as f32 * 0.55);
            let px_p = (x as f32 - persp).round() as i32;
            let plank_id = px_p.div_euclid(9);
            let is_gap = px_p.rem_euclid(9) == 0;
            let plank_var = (hash2(plank_id, 3, seed) - 0.5) * 0.18;
            let grain = (fbm(x as f32 * 0.14, y as f32 * 0.55, seed + 11, 2) - 0.5) * 0.16;

            let col = if dy == 0 {
                // Borda superior iluminada pelo sol/lua
                if is_gap { ink } else { ramp_dither(wood_pal, (0.86 + plank_var).clamp(0.0, 1.0), x, y) }
            } else if dy <= 6 {
                // Tábuas superiores
                if is_gap {
                    ink
                } else {
                    let lum = (0.72 - dy as f32 * 0.055 + plank_var + grain).clamp(0.0, 1.0);
                    ramp_dither(wood_pal, lum, x, y)
                }
            } else if dy == 7 {
                // Linha de sombra forte da borda da ponte
                ink
            } else if dy <= 10 {
                // Viga frontal longitudinal
                let nail = (x % 18 == 0) && dy == 9;
                if nail {
                    ink
                } else {
                    ramp_dither(wood_pal, (0.34 - (dy - 8) as f32 * 0.08 + grain).clamp(0.0, 1.0), x, y)
                }
            } else {
                ink
            };
            cv.set(x, y, col);
        }
    }

    // 4. Juncos e capim das margens nas extremidades (dá profundidade realista igual ao mockup!)
    if draw_reeds {
        let reed_hi = rgb_hex(0x9a8c46);
        let reed_lo = rgb_hex(0x4a4c28);
        for &(base_rx, dir) in &[(x0 + 6, 1), (x0 + 18, 1), (x1 - 6, -1), (x1 - 18, -1)] {
            for k in 0..7 {
                let rx = base_rx + k * 3 * dir;
                let rh = 10 + ((k * 5 + seed as i32) % 9);
                for dy in 0..rh {
                    let bend = (dy * dy) / (rh * 3) * dir;
                    let col = if dy > rh * 2 / 3 { reed_hi } else { reed_lo };
                    cv.set(rx + bend, floor_y - 2 - dy, col);
                }
            }
        }
    }
}

/// Pinta uma lanterna de pedra japonesa Tōrō detalhada pixel-a-pixel.
fn paint_stone_lantern(cv: &mut PixelCanvas, cx: i32, base_y: i32) {
    let dark = rgb_hex(0x1f2634);
    let mid = rgb_hex(0x465266);
    let lit = rgb_hex(0x7c8ca0);
    let roof = rgb_hex(0x2d3748);
    let glow = rgb_hex(0xffe682);

    for y in (base_y - 20)..=base_y {
        let dy = base_y - y;
        let hw = if dy <= 2 || dy == 9 || dy == 17 { 5 } else { 3 };
        for dx in -hw..=hw {
            let col = if dx < 0 { lit } else if dx == 0 { mid } else { dark };
            cv.set(cx + dx, y, col);
        }
    }
    for y in (base_y - 16)..=(base_y - 11) {
        for dx in -2i32..=2 {
            let col = if dx.abs() == 2 { dark } else { glow };
            cv.set(cx + dx, y, col);
        }
    }
    for row in 0..6 {
        let y = base_y - 18 - row;
        let hw = (7 - row).max(1);
        for dx in -hw..=hw {
            let col = if dx < 0 { lit } else if row >= 4 { mid } else { roof };
            cv.set(cx + dx, y, col);
        }
    }
    cv.set(cx, base_y - 24, lit);
}

// ===========================================================================
// CENÁRIO 1: AUTUMN LAKE (Lago do Crepúsculo — Assinatura Dusk Patrol × Ponte!)
// ===========================================================================
fn paint_autumn_lake_dusk(cv: &mut PixelCanvas, rect: &VirtualArenaRect) {
    let floor_y = rect.y_floor.round() as i32;
    let water_top = floor_y - 54;
    let sun_x = (W as f32 * 0.74) as i32;
    let sun_y = water_top - 48;

    // 1. Céu crepuscular autêntico do Dusk Patrol (lavanda -> malva -> pêssego -> ouro-creme!)
    let sky_ramp = [
        rgb_hex(0x6c5978),
        rgb_hex(0x8e6b82),
        rgb_hex(0xb68186),
        rgb_hex(0xdc9d7e),
        rgb_hex(0xf0be86),
        rgb_hex(0xfad99c),
        rgb_hex(0xfff1c4),
    ];
    for y in 0..=(water_top + 4) {
        let grad = (y as f32 / (water_top as f32)).clamp(0.0, 1.0);
        for x in 0..W as i32 {
            let dx = (x - sun_x) as f32;
            let dy = (y - sun_y) as f32;
            let sd = (dx * dx + dy * dy).sqrt();
            let halo = (1.0 - sd / 108.0).max(0.0).powf(2.0) * 0.44;
            let col = if sd < 18.0 {
                rgb_hex(0xfff6cf)
            } else if sd < 22.0 && (1.0 - (sd - 18.0) / 4.0) > bayer4(x, y) {
                rgb_hex(0xffe8a8)
            } else {
                ramp_dither(&sky_ramp, (grad * 0.84 + halo).clamp(0.0, 1.0), x, y)
            };
            cv.set(x, y, col);
        }
    }

    // 2. Bancos de nuvens cumulostratus Dusk Patrol (topo creme-pêssego, base violeta-ardósia)
    let cloud_ramp = [
        rgb_hex(0x705875),
        rgb_hex(0xa47a84),
        rgb_hex(0xd69d82),
        rgb_hex(0xf4c896),
        rgb_hex(0xffefd0),
    ];
    for &(cx, cy, rx, ry, seed) in &[
        (68.0, 32.0, 48.0, 14.0, 11u32),
        (202.0, 38.0, 56.0, 15.0, 22),
        (338.0, 34.0, 46.0, 13.0, 33),
        (430.0, 56.0, 42.0, 12.0, 44),
        (114.0, 74.0, 44.0, 11.0, 55),
    ] {
        paint_dusk_cloud_bank(cv, cx, cy, rx, ry, seed, &cloud_ramp, sun_x as f32);
    }

    // 3. Cordilheiras alpinas realistas em 3 planos (pico nevado à esquerda + encostas com floresta!)
    let far_mtn = [rgb_hex(0x7b637c), rgb_hex(0x9a7582), rgb_hex(0xc4948a), rgb_hex(0xe4b594)];
    paint_dusk_mountain_range(
        cv,
        water_top + 2,
        66.0,
        0.0085,
        301,
        1.0,
        &far_mtn,
        rgb_hex(0xdca88a),
        0.50,
        None,
        None,
    );

    let mid_mtn = [rgb_hex(0x463d58), rgb_hex(0x635068), rgb_hex(0x886872), rgb_hex(0xb0827a)];
    let slope_forest = [
        rgb_hex(0x3a4946),
        rgb_hex(0x526146),
        rgb_hex(0x8d4c42),
        rgb_hex(0xb86644),
        rgb_hex(0xd8964c),
        rgb_hex(0x755248),
    ];
    paint_dusk_mountain_range(
        cv,
        water_top + 4,
        54.0,
        0.0115,
        307,
        1.0,
        &mid_mtn,
        rgb_hex(0xc08a7e),
        0.26,
        Some((0.76, rgb_hex(0x7daeb8), rgb_hex(0xdceef0))),
        Some((&slope_forest, 0.54)),
    );

    // 4. Margem arborizada variada: mistura realista de PINHEIROS cônicos + BORDOS de outono!
    let pine_pal = [
        rgb_hex(0x1b292c),
        rgb_hex(0x283e3a),
        rgb_hex(0x3b5944),
        rgb_hex(0x5a764c),
        rgb_hex(0x8a9c5a),
    ];
    let autumn_red = [
        rgb_hex(0x4c222a),
        rgb_hex(0x7e2d2e),
        rgb_hex(0xb24632),
        rgb_hex(0xd86b3a),
        rgb_hex(0xf49d4c),
    ];
    let autumn_gold = [
        rgb_hex(0x5c3724),
        rgb_hex(0x8e5628),
        rgb_hex(0xc27e30),
        rgb_hex(0xe4a83e),
        rgb_hex(0xfcd66a),
    ];
    let autumn_olive = [
        rgb_hex(0x26352e),
        rgb_hex(0x3e5236),
        rgb_hex(0x61733c),
        rgb_hex(0x8b9644),
        rgb_hex(0xb8b558),
    ];

    // Faixa de terra/margem escura ancorando as árvores na beira do lago
    for x in 0..W as i32 {
        let bank_h = 4 + (fbm(x as f32 * 0.04, 1.0, 410, 2) * 5.0) as i32;
        for dy in 0..bank_h {
            cv.set(x, water_top + 4 - dy, if dy == 0 { rgb_hex(0x22262c) } else { rgb_hex(0x3a3630) });
        }
    }

    // Árvores em composição assimétrica (mais densas nas laterais enquadrando o sol e o centro!)
    let tree_layout: [(i32, i32, bool, usize, f32); 20] = [
        (16, water_top + 4, true, 0, 42.0),
        (38, water_top + 3, false, 1, 18.0),
        (60, water_top + 4, true, 0, 34.0),
        (82, water_top + 4, false, 2, 16.0),
        (106, water_top + 3, true, 0, 28.0),
        (128, water_top + 4, false, 3, 12.0),
        (152, water_top + 3, true, 0, 22.0),
        (178, water_top + 4, false, 2, 10.5),
        (212, water_top + 4, true, 0, 18.0),
        (252, water_top + 4, false, 1, 9.5),
        (294, water_top + 4, true, 0, 20.0),
        (324, water_top + 3, false, 2, 12.0),
        (348, water_top + 4, true, 0, 27.0),
        (372, water_top + 3, false, 1, 15.5),
        (396, water_top + 4, true, 0, 36.0),
        (418, water_top + 3, false, 2, 17.0),
        (440, water_top + 4, true, 0, 44.0),
        (462, water_top + 3, false, 3, 18.5),
        (50, water_top + 5, false, 1, 12.0),
        (428, water_top + 5, false, 2, 13.0),
    ];
    for (idx, &(tx, ty, is_pine, pal_id, sz)) in tree_layout.iter().enumerate() {
        let seed = 420 + idx as u32 * 13;
        if is_pine {
            paint_realistic_pine(cv, tx, ty, sz as i32, sz * 0.30, seed, &pine_pal, 1.0);
        } else {
            let pal: &[[f32; 3]] = match pal_id {
                1 => &autumn_red,
                2 => &autumn_gold,
                _ => &autumn_olive,
            };
            paint_realistic_broadleaf(cv, tx, ty, sz, seed, pal, (0.62, -0.64));
        }
    }

    // 5. Lago realista Dusk Patrol (azul-petróleo -> prata-lavanda + chuva de cintilações douradas!)
    paint_realistic_water(
        cv,
        water_top + 4,
        H as i32,
        sun_x as f32,
        rgb_hex(0x1f4860),
        rgb_hex(0x4b6a82),
        rgb_hex(0xffe6a0),
        0.46,
        509,
    );

    // 6. Ponte de madeira artesanal em perspectiva atravessando o lago
    let wood_pal = [
        rgb_hex(0x3a2016),
        rgb_hex(0x633824),
        rgb_hex(0x8e5434),
        rgb_hex(0xc4824c),
    ];
    paint_realistic_bridge(
        cv,
        0,
        W as i32 - 1,
        floor_y,
        &wood_pal,
        rgb_hex(0xc8925c),
        rgb_hex(0x5c3a24),
        true,
        601,
    );
}

// ===========================================================================
// CENÁRIO 2: SANCTUARY PEAK (Santuário nas Nuvens ao Amanhecer Alpino!)
// ===========================================================================
fn paint_sanctuary_peak(cv: &mut PixelCanvas, rect: &VirtualArenaRect) {
    let floor_y = rect.y_floor.round() as i32;
    let cx = W as i32 / 2;
    let horizon_y = floor_y - 34;
    let sun_x = (W as f32 * 0.28) as i32;
    let sun_y = horizon_y - 54;

    // 1. Céu de alvorecer alpino (índigo-ardósia -> azul-gelo -> ouro-pêssego suave!)
    let sky_ramp = [
        rgb_hex(0x21304a),
        rgb_hex(0x354d6e),
        rgb_hex(0x547392),
        rgb_hex(0x859db2),
        rgb_hex(0xc4b7ae),
        rgb_hex(0xebd2b0),
        rgb_hex(0xfdf0cf),
    ];
    for y in 0..H as i32 {
        let grad = (y as f32 / (horizon_y + 20) as f32).clamp(0.0, 1.0);
        for x in 0..W as i32 {
            let dx = (x - sun_x) as f32;
            let dy = (y - sun_y) as f32;
            let sd = (dx * dx + dy * dy).sqrt();
            let halo = (1.0 - sd / 95.0).max(0.0).powf(2.0) * 0.36;
            let col = if sd < 14.0 {
                rgb_hex(0xfff8dc)
            } else {
                ramp_dither(&sky_ramp, (grad * 0.85 + halo).clamp(0.0, 1.0), x, y)
            };
            cv.set(x, y, col);
        }
    }

    // 2. Nuvens matinais iluminadas
    let dawn_clouds = [
        rgb_hex(0x637690),
        rgb_hex(0x90a0b4),
        rgb_hex(0xc9c1bc),
        rgb_hex(0xf0d8bc),
        rgb_hex(0xfff4dc),
    ];
    for &(nx, ny, rx, ry, seed) in &[
        (82.0, 36.0, 52.0, 13.0, 101u32),
        (238.0, 28.0, 62.0, 14.0, 102),
        (392.0, 44.0, 56.0, 14.0, 103),
    ] {
        paint_dusk_cloud_bank(cv, nx, ny, rx, ry, seed, &dawn_clouds, sun_x as f32);
    }

    // 3. Cordilheiras japonesas nevadas ao fundo com perspectiva aérea + cachoeira distante
    let far_peaks = [rgb_hex(0x465c78), rgb_hex(0x68809c), rgb_hex(0x90a4b8), rgb_hex(0xc2cad2)];
    paint_dusk_mountain_range(
        cv,
        horizon_y + 18,
        88.0,
        0.0080,
        120,
        -1.0,
        &far_peaks,
        rgb_hex(0xd6d2cc),
        0.48,
        Some((0.64, rgb_hex(0x9eb8cc), rgb_hex(0xf6f6f2))),
        None,
    );

    let near_peaks = [rgb_hex(0x283a4e), rgb_hex(0x3f5468), rgb_hex(0x5c7282), rgb_hex(0x8899a4)];
    let alpine_forest = [
        rgb_hex(0x203838),
        rgb_hex(0x2e4e44),
        rgb_hex(0x43664c),
        rgb_hex(0x628056),
    ];
    paint_dusk_mountain_range(
        cv,
        horizon_y + 24,
        62.0,
        0.0125,
        130,
        -1.0,
        &near_peaks,
        rgb_hex(0xbbc4cc),
        0.24,
        Some((0.80, rgb_hex(0x98b4c8), rgb_hex(0xeef4f6))),
        Some((&alpine_forest, 0.56)),
    );

    // Cachoeira prateada nascendo dentro da encosta rochosa à esquerda (com espuma na base!)
    let wf_x = (W as f32 * 0.14) as i32;
    for y in (floor_y - 48)..(floor_y - 16) {
        for dx in -2..=2 {
            let n = hash2(wf_x + dx, y / 2, 144);
            let col = if dx.abs() <= 1 && n > 0.25 {
                rgb_hex(0xe6f2f8)
            } else {
                rgb_hex(0x8eb4cc)
            };
            cv.blend(wf_x + dx, y, col, 0.72);
        }
    }
    for dx in -5..=5 {
        for dy in -2..=2 {
            if dx * dx + dy * dy * 3 <= 24 {
                cv.blend(wf_x + dx, floor_y - 16 + dy, rgb_hex(0xeef6fa), 0.55);
            }
        }
    }

    // 4. Mar de nuvens estratificadas abaixo do penhasco do santuário!
    for y in (floor_y + 2)..H as i32 {
        let t = ((y - floor_y) as f32 / (H as i32 - floor_y).max(1) as f32).clamp(0.0, 1.0);
        for x in 0..W as i32 {
            let n = fbm(x as f32 * 0.032, y as f32 * 0.085, 160, 3);
            let v = (0.72 - t * 0.42 + (n - 0.5) * 0.44).clamp(0.0, 1.0);
            cv.set(x, y, ramp_dither(&dawn_clouds, v, x, y));
        }
    }

    // 5. Silhueta arquitetônica do Templo/Santuário antigo ao fundo do platô
    let t_base = floor_y - 24;
    let roof_pal = [rgb_hex(0x1a2638), rgb_hex(0x2c3f58), rgb_hex(0x4c6580), rgb_hex(0x7c96b0)];
    // Parede e colunas do pavilhão central
    for y in (t_base - 24)..=t_base {
        for dx in -44i32..=44 {
            let is_col = dx.abs() == 42 || dx.abs() == 22 || dx.abs() == 8;
            let col = if is_col {
                rgb_hex(0x522826)
            } else if y > t_base - 18 && dx.abs() < 40 {
                if (dx.abs() % 8) < 5 && y < t_base - 4 {
                    rgb_hex(0xd8c6a0) // painel shoji suave
                } else {
                    rgb_hex(0x2c2428)
                }
            } else {
                rgb_hex(0x242834)
            };
            cv.set(cx + dx, y, col);
        }
    }
    // Telhado curvo japonês em 2 andares com telhas detalhadas
    for &(ry_bot, half_w, h_roof) in &[(t_base - 22, 60, 14), (t_base - 38, 42, 12)] {
        for row in 0..h_roof {
            let u = row as f32 / h_roof as f32;
            let hw = ((half_w as f32) * (1.0 - u * 0.72)) as i32;
            for dx in -hw..=hw {
                let edge_u = (dx.abs() as f32 / hw.max(1) as f32).powf(2.2);
                let lift = (edge_u * 4.5) as i32;
                let tile = if (dx.abs() % 4) == 0 { -0.14 } else { 0.08 };
                let lum = (0.58 - (dx as f32 / half_w as f32) * 0.35 + u * 0.20 + tile).clamp(0.0, 1.0);
                cv.set(cx + dx, ry_bot - row - lift, ramp_dither(&roof_pal, lum, cx + dx, ry_bot - row));
            }
        }
        // Cumeeira dourada no topo do telhado
        for dx in -(half_w / 3)..=(half_w / 3) {
            cv.set(cx + dx, ry_bot - h_roof, rgb_hex(0xdab254));
        }
    }

    // 6. Pinheiros japoneses (`matsu`), lanternas Tōrō e Espada Lendária no altar central!
    let pine_pal = [
        rgb_hex(0x162b26),
        rgb_hex(0x244638),
        rgb_hex(0x3a6a48),
        rgb_hex(0x5c9058),
        rgb_hex(0x94ba6e),
    ];
    for &(px, py, h, hw, s) in &[
        (36, floor_y - 4, 58, 17.0, 171u32),
        (76, floor_y - 10, 44, 13.0, 172),
        (114, floor_y - 14, 34, 10.0, 173),
        (366, floor_y - 14, 36, 11.0, 174),
        (404, floor_y - 10, 48, 14.0, 175),
        (444, floor_y - 4, 60, 18.0, 176),
    ] {
        paint_realistic_pine(cv, px, py, h, hw, s, &pine_pal, -1.0);
    }

    paint_stone_lantern(cv, cx - 86, floor_y - 4);
    paint_stone_lantern(cv, cx + 86, floor_y - 4);

    // Espada antiga cravada no pedestal de pedra musgosa ao centro
    let stone_pal = [
        rgb_hex(0x242e3c),
        rgb_hex(0x415064),
        rgb_hex(0x66788c),
        rgb_hex(0x94a4b4),
        rgb_hex(0xc4d0da),
    ];
    for dy in 0..10 {
        let hw = 14 - dy / 2;
        for dx in -hw..=hw {
            let lum = (0.55 - dx as f32 * 0.02 + (hash2(cx + dx, floor_y - dy, 180) - 0.5) * 0.16).clamp(0.0, 1.0);
            cv.set(cx + dx, floor_y - 3 - dy, ramp_dither(&stone_pal, lum, cx + dx, floor_y - dy));
        }
    }
    for s in 0..20 {
        cv.set(cx - 1, floor_y - 13 - s, rgb_hex(0x7c92a8));
        cv.set(cx, floor_y - 13 - s, rgb_hex(0xe8f2fa));
        cv.set(cx + 1, floor_y - 13 - s, rgb_hex(0xffffff));
    }
    for dx in -5..=5 {
        cv.set(cx + dx, floor_y - 33, rgb_hex(0xf2c852));
        cv.set(cx + dx, floor_y - 32, rgb_hex(0xa67422));
    }
    for s in 1..=5 {
        cv.set(cx, floor_y - 33 - s, rgb_hex(0xc6382c));
    }

    // 7. Grande terraço de pedra talhada do Santuário (piso de combate + parede de penhasco!)
    let ax0 = (rect.x0 as i32 - 14).max(0);
    let ax1 = (rect.x1 as i32 + 14).min(W as i32 - 1);
    let ink = rgb_hex(0x161c26);
    for y in (floor_y - 2)..=(floor_y + 18).min(H as i32 - 1) {
        let dy = y - (floor_y - 2);
        for x in ax0..=ax1 {
            let block_w = 18;
            let row_shift = if dy > 7 { 9 } else { 0 };
            let bx = x + row_shift;
            let bid = bx.div_euclid(block_w);
            let seam_x = bx.rem_euclid(block_w) == 0;
            let seam_y = dy == 6 || dy == 13;
            let bvar = (hash2(bid, dy / 6, 190) - 0.5) * 0.16;
            let grain = (fbm(x as f32 * 0.18, y as f32 * 0.25, 191, 2) - 0.5) * 0.16;

            let mut col = if dy == 0 {
                if seam_x { ink } else { ramp_dither(&stone_pal, 0.90 + bvar, x, y) }
            } else if seam_x || seam_y || dy == 18 {
                ink
            } else {
                let base = if dy < 6 { 0.68 } else if dy < 13 { 0.44 } else { 0.24 };
                ramp_dither(&stone_pal, (base + bvar + grain).clamp(0.0, 1.0), x, y)
            };

            // Musgo natural verde-oliva agarrado às frestas das pedras
            if dy <= 8 && fbm(x as f32 * 0.12, y as f32 * 0.18, 195, 2) > 0.68 {
                col = ramp_dither(&pine_pal, 0.45 + grain, x, y);
            }
            cv.set(x, y, col);
        }
    }
}

// ===========================================================================
// CENÁRIO 3: MOONLIT DOJO (Kyoto Noturna Realista sob a Lua Cheia + Sakura!)
// ===========================================================================
fn paint_moonlit_dojo_kyoto(cv: &mut PixelCanvas, rect: &VirtualArenaRect) {
    let floor_y = rect.y_floor.round() as i32;
    let cx = W as i32 / 2;
    let moon_x = cx;
    let moon_y = 66;
    let water_top = floor_y - 36;

    // 1. Céu noturno atmosférico com Lua Cheia realista e halo Bayer 4×4
    let night_ramp = [
        rgb_hex(0x0a1020),
        rgb_hex(0x121d36),
        rgb_hex(0x1e3052),
        rgb_hex(0x314b74),
        rgb_hex(0x54749c),
        rgb_hex(0x88a4c2),
    ];
    let moon_pal = [
        rgb_hex(0xaeb8c8),
        rgb_hex(0xd4dce8),
        rgb_hex(0xf2f2e8),
        rgb_hex(0xffffff),
    ];
    for y in 0..=water_top {
        let grad = (y as f32 / water_top as f32).clamp(0.0, 1.0);
        for x in 0..W as i32 {
            let dx = (x - moon_x) as f32;
            let dy = (y - moon_y) as f32;
            let d = (dx * dx + dy * dy).sqrt();
            if d < 28.0 {
                let mare = fbm(x as f32 * 0.11, y as f32 * 0.11, 707, 3);
                let rim = (1.0 - d / 28.0).powf(0.45);
                let v = (0.72 + (mare - 0.5) * 0.42 + rim * 0.14).clamp(0.0, 1.0);
                cv.set(x, y, ramp_dither(&moon_pal, v, x, y));
            } else {
                let halo = (1.0 - (d - 28.0) / 115.0).max(0.0).powf(2.0) * 0.68;
                cv.set(x, y, ramp_dither(&night_ramp, (grad * 0.46 + halo).clamp(0.0, 1.0), x, y));
            }
        }
    }
    // Estrelas finas realistas
    for i in 0..85 {
        let sx = (hash2(i, 1, 711) * W as f32) as i32;
        let sy = (hash2(i, 2, 711) * (water_top - 30) as f32) as i32;
        let d = (((sx - moon_x).pow(2) + (sy - moon_y).pow(2)) as f32).sqrt();
        if d > 44.0 {
            let b = hash2(i, 3, 711);
            cv.set(sx, sy, lerp3(rgb_hex(0x465d88), rgb_hex(0xe4eeff), b));
        }
    }

    // Nuvens noturnas finas iluminadas na borda prateada pela lua
    let night_clouds = [
        rgb_hex(0x111a2e),
        rgb_hex(0x203152),
        rgb_hex(0x3a547c),
        rgb_hex(0x6e8cb2),
        rgb_hex(0xb8cde4),
    ];
    for &(nx, ny, rx, ry, seed) in &[
        (86.0, 44.0, 52.0, 11.0, 720u32),
        (394.0, 50.0, 54.0, 12.0, 721),
    ] {
        paint_dusk_cloud_bank(cv, nx, ny, rx, ry, seed, &night_clouds, moon_x as f32);
    }

    // 2. Montanhas noturnas envoltas em névoa lunar + floresta de pinheiros escuros
    let night_mtn = [rgb_hex(0x0c1324), rgb_hex(0x16223a), rgb_hex(0x263958), rgb_hex(0x425b7e)];
    paint_dusk_mountain_range(
        cv,
        water_top + 2,
        62.0,
        0.010,
        730,
        0.0,
        &night_mtn,
        rgb_hex(0x385278),
        0.38,
        None,
        None,
    );

    let night_pine = [
        rgb_hex(0x090f1c),
        rgb_hex(0x111d30),
        rgb_hex(0x1d3048),
        rgb_hex(0x344e6c),
    ];
    for &(px, h, hw, s) in &[
        (18, 48, 14.0, 740u32),
        (46, 38, 11.0, 741),
        (118, 30, 9.0, 742),
        (364, 34, 10.0, 743),
        (414, 44, 13.0, 744),
        (456, 54, 16.0, 745),
    ] {
        paint_realistic_pine(cv, px, water_top + 4, h, hw, s, &night_pine, if px < cx { 1.0 } else { -1.0 });
    }

    // 3. Pagode tradicional japonês de 3 andares à esquerda com luz quente shoji!
    let px = 86;
    for tier in 0..3 {
        let base = water_top + 2 - tier * 22;
        let bw = 22 - tier * 3;
        for y in (base - 14)..=base {
            for dx in -bw..=bw {
                let col = if dx.abs() == bw {
                    rgb_hex(0x0d1220)
                } else if dx < 0 {
                    rgb_hex(0x1e2b42)
                } else {
                    rgb_hex(0x141d30)
                };
                cv.set(px + dx, y, col);
            }
        }
        // Janelas shoji quentes com grades de madeira
        for y in (base - 10)..=(base - 5) {
            for dx in -5..=5 {
                let grid = dx == 0 || y == base - 7;
                cv.set(px + dx, y, if grid { rgb_hex(0x4c2818) } else { rgb_hex(0xffcf6a) });
            }
        }
        let rw = bw + 11;
        for row in 0..7 {
            let y = base - 14 - row;
            let hw = rw - row * 2;
            for dx in -hw..=hw {
                let lift = if dx.abs() >= hw - 3 { 2 } else if dx.abs() >= hw - 6 { 1 } else { 0 };
                let col = if row == 6 {
                    rgb_hex(0x6b84a8)
                } else if (dx.abs() % 3) == 0 {
                    rgb_hex(0x283854)
                } else {
                    rgb_hex(0x182236)
                };
                cv.set(px + dx, y - lift, col);
            }
        }
    }
    for y in (water_top - 84)..=(water_top - 66) {
        cv.set(px, y, rgb_hex(0x88a2c4));
    }

    // 4. Lago noturno espelhando a lua cheia e as luzes do pagode!
    paint_realistic_water(
        cv,
        water_top + 2,
        H as i32,
        moon_x as f32,
        rgb_hex(0x0a1324),
        rgb_hex(0x1a2d4c),
        rgb_hex(0xdce8fa),
        0.52,
        755,
    );

    // 5. Portal Torii monumental realista no centro (verniz vermelho sombreado + base de pedra!)
    let torii_r = [
        rgb_hex(0x3a0e16),
        rgb_hex(0x6c1a20),
        rgb_hex(0xa22c2c),
        rgb_hex(0xd0463c),
        rgb_hex(0xe86c56),
    ];
    for &col_x in &[cx - 60, cx + 60] {
        for y in (floor_y - 106)..floor_y {
            for dx in -5i32..=5 {
                let col = if dx.abs() == 5 {
                    rgb_hex(0x160a10)
                } else {
                    let lum = (0.52 - dx as f32 * 0.09 + if y < floor_y - 94 { 0.1 } else { 0.0 }).clamp(0.0, 1.0);
                    ramp_dither(&torii_r, lum, col_x + dx, y)
                };
                cv.set(col_x + dx, y, col);
            }
        }
        // Base de pedra escura da coluna
        for y in (floor_y - 11)..floor_y {
            for dx in -7..=7 {
                cv.set(col_x + dx, y, if dx < 0 { rgb_hex(0x262e3e) } else { rgb_hex(0x141822) });
            }
        }
    }
    // Travessa inferior (nuki) e travessa superior curva (kasagi)
    for y in (floor_y - 90)..=(floor_y - 83) {
        for x in (cx - 74)..=(cx + 74) {
            let lum = (0.62 - (y - (floor_y - 90)) as f32 * 0.07).clamp(0.0, 1.0);
            cv.set(x, y, ramp_dither(&torii_r, lum, x, y));
        }
    }
    for x in (cx - 88)..=(cx + 88) {
        let u = ((x - cx) as f32 / 88.0).abs();
        let curve = (u * u * 7.0) as i32;
        for dy in 0..10 {
            let y = floor_y - 110 + dy - curve;
            let col = if dy < 4 {
                if dy == 0 { rgb_hex(0x526480) } else { rgb_hex(0x181e2c) }
            } else {
                ramp_dither(&torii_r, (0.86 - (dy - 4) as f32 * 0.12).clamp(0.0, 1.0), x, y)
            };
            cv.set(x, y, col);
        }
    }
    // Placa central dourada com caligrafia estilizada
    for y in (floor_y - 101)..=(floor_y - 89) {
        for dx in -5i32..=5 {
            let border = dx.abs() == 5 || y == floor_y - 101 || y == floor_y - 89;
            let glyph = !border && dx.abs() <= 2 && ((y + dx) % 3 == 0);
            cv.set(
                cx + dx,
                y,
                if border || glyph { rgb_hex(0xf0c252) } else { rgb_hex(0x181822) },
            );
        }
    }

    // 6. Cerejeiras Sakura realistas com troncos inclinados nas laterais!
    let sakura_pal = [
        rgb_hex(0x46223c),
        rgb_hex(0x7c3860),
        rgb_hex(0xb85e8c),
        rgb_hex(0xe896b8),
        rgb_hex(0xffd8ea),
    ];
    paint_realistic_sakura(cv, 24, floor_y - 2, 1.0, 28.0, 771, &sakura_pal);
    paint_realistic_sakura(cv, W as i32 - 26, floor_y - 2, -1.0, 30.0, 772, &sakura_pal);

    // 7. Ponte/Deck de madeira laqueada envernizada com reflexo lunar!
    let lacquer_wood = [
        rgb_hex(0x221218),
        rgb_hex(0x442026),
        rgb_hex(0x6e3434),
        rgb_hex(0x9a4f46),
    ];
    paint_realistic_bridge(
        cv,
        0,
        W as i32 - 1,
        floor_y,
        &lacquer_wood,
        rgb_hex(0xa8684c),
        rgb_hex(0x4a2420),
        false,
        780,
    );
}

// ===========================================================================
// CENÁRIO 5: EMERALD FALLS (Fiorde Esmeralda, Cachoeiras de Jade & Bambu Imperial)
// Estética master Dusk Patrol em 480×270 com 6 planos reais de profundidade!
// ===========================================================================
fn paint_emerald_falls_fjord(cv: &mut PixelCanvas, rect: &VirtualArenaRect) {
    let floor_y = rect.y_floor.round() as i32; // ~234
    let water_top = floor_y - 54;              // ~180
    let sun_x: i32 = (W as f32 * 0.37) as i32; // ~178 (regra dos terços no vale aberto!)
    let sun_y: i32 = water_top - 86;           // ~94

    // -----------------------------------------------------------------------
    // 1. CÉU DE OURO-JADE AO ENTARDECER + SOL RADIANTE + RAIOS CREPUSCULARES
    // -----------------------------------------------------------------------
    let sky_ramp = [
        rgb_hex(0x1b3044),
        rgb_hex(0x2d4a5e),
        rgb_hex(0x4b6976),
        rgb_hex(0x7c8b86),
        rgb_hex(0xbfaa86),
        rgb_hex(0xebca90),
        rgb_hex(0xfff4c8),
    ];
    for y in 0..=(water_top + 4) {
        let grad = (y as f32 / (water_top as f32)).clamp(0.0, 1.0);
        for x in 0..W as i32 {
            let dx = (x - sun_x) as f32;
            let dy = (y - sun_y) as f32;
            let sd = (dx * dx + dy * dy).sqrt();
            let halo = (1.0 - sd / 138.0).max(0.0).powf(1.85) * 0.52;
            let col = if sd < 16.5 {
                rgb_hex(0xfff9dc)
            } else if sd < 21.0 && (1.0 - (sd - 16.5) / 4.5) > bayer4(x, y) {
                rgb_hex(0xffe9a6)
            } else {
                ramp_dither(&sky_ramp, (grad * 0.80 + halo).clamp(0.0, 1.0), x, y)
            };
            cv.set(x, y, col);
        }
    }

    // Bancos de nuvens cumulostratus alongados estilo Dusk Patrol (sem ovais miúdos isolados!)
    let cloud_ramp = [
        rgb_hex(0x4a576c),
        rgb_hex(0x7a7882),
        rgb_hex(0xb89682),
        rgb_hex(0xebbf8c),
        rgb_hex(0xfff0c8),
    ];
    for &(cx, cy, rx, ry, seed) in &[
        (74.0, 44.0, 62.0, 12.5, 811u32),
        (308.0, 42.0, 74.0, 13.5, 812),
        (434.0, 64.0, 56.0, 11.0, 813),
        (232.0, 66.0, 48.0, 8.5, 814),
    ] {
        paint_dusk_cloud_bank(cv, cx, cy, rx, ry, seed, &cloud_ramp, sun_x as f32);
    }

    // -----------------------------------------------------------------------
    // 2. PLANO 1: CORDILHEIRA ALPINA NEVADA DISTANTE (perspectiva aérea dourada)
    // -----------------------------------------------------------------------
    let far_alpine = [
        rgb_hex(0x4d6070),
        rgb_hex(0x6e7d84),
        rgb_hex(0x9ca094),
        rgb_hex(0xd0b996),
    ];
    paint_dusk_mountain_range(
        cv,
        water_top + 2,
        74.0,
        0.0092,
        821,
        -0.65,
        &far_alpine,
        rgb_hex(0xd8bf94),
        0.54,
        Some((0.72, rgb_hex(0x88b4b8), rgb_hex(0xf8f0d4))),
        None,
    );

    // -----------------------------------------------------------------------
    // 3. PLANO 2: VALE DO FIORDE FLORESTADO (abre no sol em x=178 e sobe nos flancos!)
    // -----------------------------------------------------------------------
    paint_fjord_valley_mountains(cv, water_top + 3, sun_x);

    // Raios crepusculares diagonais (God Rays) filtrando do sol sobre o vale e a névoa
    let ray_angles: [(f32, f32, f32); 4] = [
        (-0.55, 16.0, 0.085),
        (-0.18, 22.0, 0.075),
        (0.28, 26.0, 0.095),
        (0.68, 20.0, 0.070),
    ];
    for y in (sun_y - 4).max(0)..=(water_top + 2) {
        let dy = (y - sun_y) as f32;
        if dy <= 2.0 {
            continue;
        }
        let dist_fade = (1.0 - dy / 115.0).clamp(0.0, 1.0);
        for &(slope, spread, peak_a) in &ray_angles {
            let center_x = sun_x as f32 + dy * slope;
            let half_w = spread * (0.45 + dy / 95.0);
            let x0 = (center_x - half_w).max(0.0) as i32;
            let x1 = (center_x + half_w).min(W as f32 - 1.0) as i32;
            for x in x0..=x1 {
                let u = ((x as f32 - center_x).abs() / half_w).clamp(0.0, 1.0);
                let ray = (1.0 - u * u) * dist_fade * peak_a;
                if ray > 0.015 && (ray * 8.0) > bayer4(x, y) * 0.45 {
                    cv.blend(x, y, rgb_hex(0xfff2be), ray);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 4. PLANO 3: PENHASCOS ESTRATIFICADOS DE BASALTO & JADE + DUAS CACHOEIRAS!
    // -----------------------------------------------------------------------
    let cliff_rock = [
        rgb_hex(0x18252c),
        rgb_hex(0x273a40),
        rgb_hex(0x3e5252),
        rgb_hex(0x636e62),
        rgb_hex(0x988e72),
        rgb_hex(0xcfae82),
    ];
    let moss_pal = [
        rgb_hex(0x16342a),
        rgb_hex(0x245238),
        rgb_hex(0x3d7844),
        rgb_hex(0x6da250),
        rgb_hex(0xb2c864),
    ];

    // Penhasco Esquerdo (x = 0..146) com fenda da cachoeira em x = 96..118
    paint_stratified_cliff(
        cv,
        0,
        148,
        water_top + 3,
        |x| {
            let fx = x as f32;
            if x < 92 {
                // Encosta alta escalonada à esquerda descendo até o desfiladeiro
                let base = 114.0 + (fx / 92.0) * 14.0;
                base + (ridge_fbm(fx * 0.045, 2.1, 831, 3) - 0.5) * 11.0
            } else if x <= 120 {
                // Garganta/leito superior por onde nasce a cachoeira principal!
                128.0 + ((fx - 106.0) / 14.0).powi(2) * 3.0
            } else if x <= 134 {
                // Pilar rochoso saliente à direita da queda
                122.0 + ((fx - 126.0) / 8.0).powi(2) * 5.0
            } else {
                // Paredão íngreme descendo até o espelho d'água
                let t = ((fx - 134.0) / 14.0).clamp(0.0, 1.0);
                127.0 + t * t * (water_top as f32 + 4.0 - 127.0)
            }
        },
        1.0, // face direita iluminada pelo sol em x=178!
        &cliff_rock,
        &moss_pal,
        835,
    );

    // Penhasco Direito Monumental (x = 298..479) com platô plano em x = 368..434 para o Pavilhão de Jade!
    paint_stratified_cliff(
        cv,
        298,
        W as i32 - 1,
        water_top + 3,
        |x| {
            let fx = x as f32;
            if x < 322 {
                // Paredão ascendente banhado de sol vindo do lago
                let t = ((fx - 298.0) / 24.0).clamp(0.0, 1.0);
                (water_top as f32 + 4.0) - t.powf(0.65) * ((water_top as f32 + 4.0) - 124.0)
            } else if x < 340 {
                122.0 + (ridge_fbm(fx * 0.06, 3.0, 841, 2) - 0.5) * 6.0
            } else if x <= 354 {
                // Entalhe da segunda cachoeira prateada
                125.0 + ((fx - 347.0) / 7.0).powi(2) * 2.0
            } else if x < 366 {
                123.0 + (fx - 354.0) * 0.25
            } else if x <= 432 {
                // Terraço firme do Pavilhão Imperial de Jade (y = 127)
                127.0 + (hash2(x / 3, 1, 842) - 0.5) * 1.5
            } else {
                // Encosta subindo até a borda direita
                126.0 - ((fx - 432.0) / 48.0) * 14.0 + (ridge_fbm(fx * 0.05, 4.0, 843, 2) - 0.5) * 8.0
            }
        },
        -1.0, // face esquerda iluminada pelo sol em x=178!
        &cliff_rock,
        &moss_pal,
        845,
    );

    // Cachoeira Principal em 2 Quedas (x = 96..118, y = 128..182) com piscina intermediária e véu de névoa!
    paint_two_tier_waterfall(cv, 96, 118, 128, 154, water_top + 3, true, 851);
    // Cachoeira Secundária Prateada no penhasco direito (x = 342..352, y = 125..182)
    paint_two_tier_waterfall(cv, 342, 352, 125, 152, water_top + 3, false, 857);

    // -----------------------------------------------------------------------
    // 5. PLANO 4: VEGETAÇÃO NOS PENHASCOS + PAVILHÃO IMPERIAL DE TELHADO JADE!
    // -----------------------------------------------------------------------
    let pine_pal = [
        rgb_hex(0x112524),
        rgb_hex(0x1c3c36),
        rgb_hex(0x2d5b44),
        rgb_hex(0x4c8050),
        rgb_hex(0x88b05c),
    ];
    let golden_maple = [
        rgb_hex(0x4a241c),
        rgb_hex(0x863b22),
        rgb_hex(0xc46828),
        rgb_hex(0xeb9e36),
        rgb_hex(0xffd86c),
    ];

    // Pinheiros coroando os penhascos (enquadramento orgânico assimétrico)
    for &(px, py, h, hw, ldir, s) in &[
        (16, 117, 36, 11.0, 1.0, 860u32),
        (42, 120, 30, 9.5, 1.0, 861),
        (68, 125, 24, 7.5, 1.0, 862),
        (84, 127, 18, 6.0, 1.0, 863),
        (127, 124, 19, 6.0, 1.0, 864),
        (328, 123, 21, 6.5, -1.0, 865),
        (362, 126, 24, 7.5, -1.0, 866),
        (444, 124, 34, 10.5, -1.0, 867),
        (466, 118, 40, 12.0, -1.0, 868),
    ] {
        paint_realistic_pine(cv, px, py, h, hw, s, &pine_pal, ldir);
    }
    // Bordo dourado-âmbar ao lado esquerdo do Pavilhão de Jade (contraste quente/frio sublime!)
    paint_realistic_broadleaf(cv, 368, 128, 13.5, 869, &golden_maple, (-0.65, -0.60));
    paint_realistic_broadleaf(cv, 54, 122, 12.0, 870, &golden_maple, (0.65, -0.60));

    // Pavilhão Imperial de 2 Andares com Telhado Verde-Jade ancorado no platô (cx = 398, y = 127)
    paint_imperial_jade_pavilion(cv, 398, 127);

    // -----------------------------------------------------------------------
    // 6. PLANO 5: LAGOA ESMERALDA CRISTALINA + REFLEXOS + CINTILAÇÕES SOLARES!
    // -----------------------------------------------------------------------
    paint_realistic_water(
        cv,
        water_top + 2,
        H as i32,
        sun_x as f32,
        rgb_hex(0x0b313a),
        rgb_hex(0x236266),
        rgb_hex(0xfff0b2),
        0.48,
        881,
    );

    // Anéis concêntricos de espuma esmeralda-branca nas piscinas das duas cachoeiras!
    for &(wx, r_max) in &[(107.0f32, 30.0f32), (347.0f32, 16.0f32)] {
        for ring in 0..4 {
            let rx = r_max * (0.35 + ring as f32 * 0.24);
            let ry = 2.0 + ring as f32 * 1.9;
            let cy = water_top as f32 + 3.0 + ring as f32 * 1.2;
            let steps = (rx * 3.5) as i32;
            for s in 0..steps {
                let ang = std::f32::consts::PI * (s as f32 / steps as f32); // arco frontal
                let px = (wx + ang.cos() * rx).round() as i32;
                let py = (cy + ang.sin() * ry).round() as i32;
                if py >= water_top + 2 && hash2(px, py, 885 + ring as u32) > 0.28 {
                    let a = (0.62 - ring as f32 * 0.14).max(0.15);
                    cv.blend(px, py, rgb_hex(0xdcf8f2), a);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 7. PLANO 6: PENÍNSULAS ASSIMÉTRICAS NA ÁGUA + BOSQUE DE BAMBU IMPERIAL!
    // -----------------------------------------------------------------------
    paint_emerald_peninsula(cv, true, water_top, &cliff_rock, &moss_pal, 891);
    paint_emerald_peninsula(cv, false, water_top, &cliff_rock, &moss_pal, 892);

    // Árvores e bosque de bambu elegante enraizado firme sobre os dois promontórios!
    paint_realistic_pine(cv, 12, water_top + 15, 44, 12.5, 893, &pine_pal, 1.0);
    paint_realistic_broadleaf(cv, 78, water_top + 12, 11.0, 894, &golden_maple, (0.65, -0.60));
    paint_bamboo_grove(cv, 22, 62, water_top + 13, 895);

    paint_realistic_broadleaf(cv, 396, water_top + 12, 13.0, 896, &golden_maple, (-0.65, -0.60));
    paint_realistic_pine(cv, 426, water_top + 14, 38, 11.5, 897, &pine_pal, -1.0);
    paint_realistic_pine(cv, 458, water_top + 16, 50, 14.0, 898, &pine_pal, -1.0);

    // -----------------------------------------------------------------------
    // 8. PLANO 7: PONTE IMPERIAL DE CEDRO & PEDRA MUSGOSA + LANTERNAS TŌRŌ!
    // -----------------------------------------------------------------------
    paint_emerald_sanctuary_bridge(cv, rect, floor_y, 901);
}

/// Montanhas florestadas do vale do fiorde que se abrem em U no centro solar (`sun_x`).
fn paint_fjord_valley_mountains(cv: &mut PixelCanvas, base_y: i32, sun_x: i32) {
    let rock_ramp = [
        rgb_hex(0x223640),
        rgb_hex(0x364f56),
        rgb_hex(0x556c6a),
        rgb_hex(0x888f7a),
        rgb_hex(0xbfa982),
    ];
    let dapple_pal = [
        rgb_hex(0x1b3b36),
        rgb_hex(0x2b5342),
        rgb_hex(0x48704a),
        rgb_hex(0x7c9652),
        rgb_hex(0xb8964c),
        rgb_hex(0x9a5838),
    ];
    let haze_col = rgb_hex(0xc4b592);

    let mut heights = vec![0.0f32; W];
    for x in 0..W {
        let fx = x as f32;
        let dist_sun = ((fx - sun_x as f32).abs() / 165.0).clamp(0.0, 1.0);
        // Vale em U suave exatamente no eixo do sol, subindo nas encostas laterais!
        let valley_env = 0.24 + 0.76 * dist_sun.powf(1.25);
        let ridge = ridge_fbm(fx * 0.0115, 2.9, 825, 4);
        let detail = (fbm(fx * 0.042, 6.1, 826, 2) - 0.5) * 0.10;
        heights[x] = ((ridge * 0.85 + detail + 0.14) * valley_env * 66.0).max(8.0);
    }

    for x in 0..W {
        let h = heights[x];
        let h_prev = heights[x.saturating_sub(2)];
        let h_next = heights[(x + 2).min(W - 1)];
        let slope = (h_next - h_prev) * 0.26;
        let light_dir = if (x as i32) < sun_x { 1.0 } else { -1.0 };
        let top_y = (base_y as f32 - h).round() as i32;

        for y in top_y.max(0)..=base_y.min(H as i32 - 1) {
            let depth = ((y - top_y) as f32 / h.max(1.0)).clamp(0.0, 1.0);
            let alt = 1.0 - depth;
            let gully = ridge_fbm(x as f32 * 0.048, y as f32 * 0.068, 827, 3);
            let gully_n = ridge_fbm((x as f32 + 2.0) * 0.048, y as f32 * 0.068, 827, 3);
            let face_n = (slope * 0.55 + (gully_n - gully) * 3.0) * light_dir;

            let lum = (0.44 + face_n * 0.45 + alt * 0.18 + (gully - 0.5) * 0.20).clamp(0.0, 1.0);
            let mut col = ramp_dither(&rock_ramp, lum, x as i32, y);

            // Floresta pontilhada suave (escala distante 1px, derretendo na névoa perto da água!)
            let tree_n = (fbm(x as f32 * 0.09, y as f32 * 0.11, 828, 2) - 0.5) * 0.16;
            if alt + tree_n < 0.68 {
                let dapple = hash2(x as i32, y, 829);
                let cluster = fbm(x as f32 * 0.24, y as f32 * 0.28, 830, 2);
                if cluster > 0.40 {
                    let pick = ((dapple * dapple_pal.len() as f32) as usize).min(dapple_pal.len() - 1);
                    let boost = if face_n > 0.04 { 1.08 } else { 0.84 };
                    let tc = dapple_pal[pick];
                    let shaded = [
                        (tc[0] * boost).clamp(0.0, 1.0),
                        (tc[1] * boost).clamp(0.0, 1.0),
                        (tc[2] * boost).clamp(0.0, 1.0),
                    ];
                    if cluster > 0.48 || bayer4(x as i32, y) < 0.55 {
                        col = lerp3(col, shaded, 0.72);
                    }
                }
            }

            let shore_mist = (1.0 - ((base_y - y) as f32 / 12.0)).clamp(0.0, 1.0) * 0.36;
            let fog = (depth * 0.48 + 0.22 + shore_mist) * 0.46;
            col = lerp3(col, haze_col, fog.clamp(0.0, 0.82));
            cv.set(x as i32, y, col);
        }
    }
}

/// Pinta um penhasco estratificado realista com degraus de musgo esmeralda e luz direcional.
#[allow(clippy::too_many_arguments)]
fn paint_stratified_cliff<F>(
    cv: &mut PixelCanvas,
    x_start: i32,
    x_end: i32,
    base_y: i32,
    top_fn: F,
    light_dir_x: f32,
    rock_ramp: &[[f32; 3]],
    moss_pal: &[[f32; 3]],
    seed: u32,
) where
    F: Fn(i32) -> f32,
{
    let x0 = x_start.max(0);
    let x1 = x_end.min(W as i32 - 1);
    let mut tops = Vec::with_capacity((x1 - x0 + 1) as usize);
    for x in x0..=x1 {
        tops.push(top_fn(x));
    }

    for x in x0..=x1 {
        let idx = (x - x0) as usize;
        let ty_f = tops[idx];
        let ty_prev = tops[idx.saturating_sub(2)];
        let ty_next = tops[(idx + 2).min(tops.len() - 1)];
        let slope = (ty_next - ty_prev) * 0.25;
        let top_y = ty_f.round() as i32;
        if top_y >= base_y {
            continue;
        }
        let h = (base_y - top_y).max(1) as f32;

        for y in top_y.max(0)..=base_y.min(H as i32 - 1) {
            let dy = y - top_y;
            let depth = dy as f32 / h;

            // Camadas horizontais de rocha sedimentar + fraturas verticais de basalto!
            let strata_y = y as f32 * 0.22 + fbm(x as f32 * 0.04, y as f32 * 0.04, seed, 2) * 2.2;
            let strata = (strata_y.sin() * 0.5 + 0.5).powf(1.4);
            let crack = ridge_fbm(x as f32 * 0.095, y as f32 * 0.045, seed + 17, 3);
            let crack_r = ridge_fbm((x as f32 + 1.5) * 0.095, y as f32 * 0.045, seed + 17, 3);
            let facet = ((crack_r - crack) * 4.2 + slope * 0.32) * light_dir_x;

            // Luz dourada mais intensa na face voltada para o sol e perto do topo do paredão
            let rim_x = if light_dir_x > 0.0 {
                ((x - x0) as f32 / (x1 - x0).max(1) as f32).powf(2.4) * 0.34
            } else {
                ((x1 - x) as f32 / (x1 - x0).max(1) as f32).powf(2.4) * 0.34
            };
            let base_ao = depth * 0.24;
            let lum = (0.36 + facet * 0.42 + (strata - 0.5) * 0.24 + rim_x - base_ao).clamp(0.0, 1.0);
            let mut col = ramp_dither(rock_ramp, lum, x, y);

            // Coroa de musgo/relva verde-esmeralda pendendo do topo + pequenos tufos sutis nas fendas!
            let moss_drop = 4 + (fbm(x as f32 * 0.16, 1.0, seed + 33, 2) * 6.5) as i32;
            let crevice_tuft = dy > moss_drop + 3
                && depth < 0.65
                && strata > 0.91
                && fbm(x as f32 * 0.18, y as f32 * 0.20, seed + 44, 2) > 0.58;
            if dy <= moss_drop && slope.abs() < 1.35 {
                let m_lum = (0.76 - (dy as f32 / (moss_drop.max(1) as f32)) * 0.42
                    + rim_x * 0.7
                    + (hash2(x, y, seed + 51) - 0.5) * 0.22)
                    .clamp(0.0, 1.0);
                col = ramp_dither(moss_pal, m_lum, x, y);
            } else if crevice_tuft {
                let m_lum = (0.48 + rim_x * 0.4 + (hash2(x, y, seed + 52) - 0.5) * 0.18).clamp(0.25, 0.78);
                col = lerp3(col, ramp_dither(moss_pal, m_lum, x, y), 0.75);
            } else if dy == moss_drop + 1 && slope.abs() < 1.35 {
                col = rock_ramp[0];
            }

            cv.set(x, y, col);
        }
    }
}

/// Pinta uma cachoeira realista em duas quedas (ou única) com borda superior natural, filetes d'água e névoa!
#[allow(clippy::too_many_arguments)]
fn paint_two_tier_waterfall(
    cv: &mut PixelCanvas,
    x0: i32,
    x1: i32,
    top_y: i32,
    mid_ledge_y: i32,
    bot_y: i32,
    wide_lower: bool,
    seed: u32,
) {
    let wf_pal = [
        rgb_hex(0x246a76),
        rgb_hex(0x469ea4),
        rgb_hex(0x7ec8c8),
        rgb_hex(0xbceae6),
        rgb_hex(0xf4fffd),
    ];
    let cx = (x0 + x1) as f32 * 0.5;
    let half_w_top = (x1 - x0) as f32 * 0.5;

    for y in (top_y - 2)..=bot_y {
        let is_lower = y >= mid_ledge_y;
        let u_y = ((y - top_y) as f32 / (bot_y - top_y).max(1) as f32).clamp(0.0, 1.0);
        let widen = if is_lower && wide_lower {
            1.0 + ((y - mid_ledge_y) as f32 / (bot_y - mid_ledge_y).max(1) as f32) * 0.24
        } else {
            1.0
        };
        let hw = half_w_top * widen;
        let lx0 = (cx - hw - 2.0) as i32;
        let lx1 = (cx + hw + 2.0) as i32;

        for x in lx0..=lx1 {
            let nx = ((x as f32 - cx) / hw.max(1.0)).abs();
            // Arredonda o topo do vertedouro (sem linha reta horizontal artificial!)
            let crest_y = top_y as f32 - (1.0 - nx * nx).max(0.0) * 2.2
                + (fbm(x as f32 * 0.35, 1.0, seed + 3, 2) - 0.5) * 2.0;
            if (y as f32) < crest_y {
                continue;
            }
            let edge_n = (fbm(x as f32 * 0.25, y as f32 * 0.14, seed, 2) - 0.5) * 0.26;
            if nx + edge_n > 1.0 {
                continue;
            }
            // Filamentos verticais de água branca + espuma no vertedouro, degrau intermediário e base!
            let streak = fbm(x as f32 * 0.62, y as f32 * 0.085, seed + 7, 3);
            let foam_top = (1.0 - ((y as f32 - crest_y) / 5.5)).clamp(0.0, 1.0) * 0.45;
            let foam_mid = if wide_lower {
                (1.0 - ((y - mid_ledge_y).abs() as f32 / 3.8)).clamp(0.0, 1.0) * 0.48
            } else {
                0.0
            };
            let foam_bot = (1.0 - ((bot_y - y) as f32 / 8.5)).clamp(0.0, 1.0) * 0.58;
            let side_shade = (1.0 - nx * nx) * 0.26;
            let lum = (0.28 + streak * 0.52 + side_shade + foam_top + foam_mid + foam_bot - u_y * 0.08)
                .clamp(0.0, 1.0);
            let col = ramp_dither(&wf_pal, lum, x, y);
            if nx > 0.78 {
                cv.blend(x, y, col, 0.70);
            } else {
                cv.set(x, y, col);
            }
        }
    }

    // Duas pequenas rochas molhadas ancoradas nas BORDAS laterais do degrau central (nunca no meio flutuando!)
    if wide_lower {
        for &(rx_off, rw) in &[(-(half_w_top as i32) + 1, 3i32), (half_w_top as i32 - 1, 3i32)] {
            let rx = cx as i32 + rx_off;
            for dy in -2i32..=2 {
                for dx in -rw..=rw {
                    if dx * dx + dy * dy * 2 <= rw * rw + 1 {
                        let col = if dy < 0 { rgb_hex(0x4b7466) } else { rgb_hex(0x22343c) };
                        cv.set(rx + dx, mid_ledge_y + dy, col);
                    }
                }
            }
        }
    }

    // Nuvem suave de espuma/névoa luminosa na base da cachoeira
    let mist_rx = half_w_top * if wide_lower { 1.80 } else { 1.45 };
    let mist_ry = if wide_lower { 7.5 } else { 5.0 };
    for dy in -(mist_ry as i32)..=(mist_ry as i32 / 2) {
        for dx in -(mist_rx as i32)..=(mist_rx as i32) {
            let nx = dx as f32 / mist_rx;
            let ny = dy as f32 / mist_ry;
            let d = (nx * nx + ny * ny).sqrt()
                + (fbm((cx + dx as f32) * 0.22, (bot_y + dy) as f32 * 0.25, seed + 19, 2) - 0.5) * 0.45;
            if d < 1.0 {
                let a = (1.0 - d).powf(1.3) * 0.65;
                cv.blend(cx as i32 + dx, bot_y + dy, rgb_hex(0xe8fbf6), a);
            }
        }
    }
}

/// Pinta um Pavilhão Santuário Imperial de 2 andares com telhados curvos de telha verde-jade!
fn paint_imperial_jade_pavilion(cv: &mut PixelCanvas, cx: i32, base_y: i32) {
    let ink = rgb_hex(0x14181e);
    let stone_lit = rgb_hex(0x9a9c8e);
    let stone_mid = rgb_hex(0x626c6a);
    let stone_sh = rgb_hex(0x323d42);
    let red_lit = rgb_hex(0xd64e36);
    let red_mid = rgb_hex(0x9a2e24);
    let red_sh = rgb_hex(0x5a1a18);
    let wood_dark = rgb_hex(0x2c1b18);
    let shoji_glow = rgb_hex(0xffe084);
    let shoji_warm = rgb_hex(0xf4b652);
    let jade_roof = [
        rgb_hex(0x132c30),
        rgb_hex(0x1e4a4a),
        rgb_hex(0x337066),
        rgb_hex(0x5ca086),
        rgb_hex(0x9ad0ac),
    ];
    let gold_trim = rgb_hex(0xf6cf68);

    // 1. Muro de fundação de pedra talhada ancorado firmemente na rocha do penhasco!
    for y in base_y..=(base_y + 8) {
        let dy = y - base_y;
        let hw = 25 + dy / 3;
        for dx in -hw..=hw {
            let seam = (dx + (dy / 3) * 4).rem_euclid(7) == 0 || dy % 3 == 0;
            let col = if dx.abs() == hw || seam {
                ink
            } else if dx < -4 {
                stone_lit
            } else if dx < 8 {
                stone_mid
            } else {
                stone_sh
            };
            cv.set(cx + dx, y, col);
        }
    }

    // 2. Dois andares (térreo mais largo + andar superior elegante com sacada!)
    for tier in 0..2i32 {
        let y_bot: i32 = base_y - tier * 18;
        let wall_h: i32 = if tier == 0 { 13 } else { 11 };
        let bw: i32 = if tier == 0 { 20 } else { 14 };

        // Paredes internas com janelas shoji douradas iluminadas + pilares vermelhos laqueados
        for y in (y_bot - wall_h)..y_bot {
            for dx in -bw..=bw {
                let is_pillar = dx.abs() == bw || dx.abs() == bw / 2 || (tier == 0 && dx == 0);
                let in_win = y >= y_bot - wall_h + 3 && y <= y_bot - 3 && dx.abs() < bw - 1;
                let col = if dx.abs() == bw {
                    if dx < 0 { red_lit } else { red_sh }
                } else if is_pillar {
                    if dx < 0 { red_lit } else { red_mid }
                } else if in_win {
                    let lattice = ((dx + 20) % 3 == 0) || ((y - y_bot).rem_euclid(3) == 0);
                    if lattice {
                        wood_dark
                    } else if dx < 0 {
                        shoji_glow
                    } else {
                        shoji_warm
                    }
                } else if dx < 0 {
                    rgb_hex(0x52362a)
                } else {
                    wood_dark
                };
                cv.set(cx + dx, y, col);
            }
        }

        // Parapeito/balaustrada vermelha no pé de cada andar
        for dx in -(bw + 2)..=(bw + 2) {
            cv.set(cx + dx, y_bot - 2, if dx < 0 { red_lit } else { red_mid });
            if dx.rem_euclid(3) == 0 {
                cv.set(cx + dx, y_bot - 1, red_sh);
            }
            cv.set(cx + dx, y_bot, ink);
        }

        // Telhado curvo imperial de telha verde-jade com beirais arrebitados e cumeira dourada!
        let rw = bw + 11;
        let roof_h = if tier == 0 { 7 } else { 8 };
        for row in 0..roof_h {
            let y = y_bot - wall_h - row;
            let hw = (rw - row * 2).max(2);
            for dx in -hw..=hw {
                let u = dx.abs() as f32 / hw.max(1) as f32;
                let lift = if u > 0.84 { 2 } else if u > 0.66 { 1 } else { 0 };
                let sun_bias = if dx < 0 { 0.24 } else { -0.14 };
                let rib = if dx.abs() % 3 == 0 { 0.14 } else { -0.06 };
                let col = if row == roof_h - 1 && tier == 1 {
                    gold_trim
                } else if row == 0 && (dx.abs() >= hw - 1) {
                    gold_trim
                } else {
                    let lum = (0.48 + (row as f32 / roof_h as f32) * 0.28 + sun_bias + rib).clamp(0.0, 1.0);
                    ramp_dither(&jade_roof, lum, cx + dx, y)
                };
                cv.set(cx + dx, y - lift, col);
            }
        }
    }

    // Pináculo dourado (sōrin) no topo do telhado
    let spire_base = base_y - 18 - 11 - 8;
    for dy in 0..8 {
        cv.set(cx, spire_base - dy, if dy % 2 == 0 { gold_trim } else { rgb_hex(0xc48c32) });
    }
    cv.set(cx - 1, spire_base - 2, gold_trim);
    cv.set(cx + 1, spire_base - 2, rgb_hex(0xc48c32));
}

/// Pinta as penínsulas assimétricas entrando na lagoa (marca registrada do Dusk Patrol!).
fn paint_emerald_peninsula(
    cv: &mut PixelCanvas,
    is_left: bool,
    water_top: i32,
    rock_ramp: &[[f32; 3]],
    moss_pal: &[[f32; 3]],
    seed: u32,
) {
    let x_start: i32 = if is_left { 0 } else { 354 };
    let x_end: i32 = if is_left { 114 } else { W as i32 - 1 };
    let span = (x_end - x_start).max(1) as f32;

    for x in x_start..=x_end {
        // u = 0 na borda da tela, u = 1 na ponta do cabo entrando no lago!
        let u = if is_left {
            (x - x_start) as f32 / span
        } else {
            (x_end - x) as f32 / span
        };
        let curve = (1.0 - u.powf(1.55)).max(0.0);
        let noise = (fbm(x as f32 * 0.08, 2.0, seed, 2) - 0.5) * 4.5;
        let shore_y = (water_top as f32 + 3.0 + curve * 18.0 + noise).round() as i32;
        let top_y = (shore_y as f32 - (4.0 + curve * 11.0)).round() as i32;
        if shore_y <= top_y + 1 {
            continue;
        }

        for y in top_y..=shore_y {
            let dy = y - top_y;
            let h = (shore_y - top_y).max(1);
            let sun_bias = if is_left { u * 0.28 } else { u * 0.30 };
            let col = if dy <= (h * 5) / 9 {
                let lum = (0.74 - (dy as f32 / h as f32) * 0.45 + sun_bias
                    + (hash2(x, y, seed + 5) - 0.5) * 0.22)
                    .clamp(0.0, 1.0);
                ramp_dither(moss_pal, lum, x, y)
            } else {
                let lum = (0.38 + sun_bias - ((y - top_y) as f32 / h as f32) * 0.20
                    + (hash2(x, y, seed + 9) - 0.5) * 0.18)
                    .clamp(0.0, 1.0);
                ramp_dither(rock_ramp, lum, x, y)
            };
            cv.set(x, y, col);
        }

        // Linha sutil de espuma branca + sombra da margem na água logo abaixo do cabo
        if shore_y + 1 < H as i32 {
            cv.blend(x, shore_y + 1, rgb_hex(0xd4f4ec), 0.48);
        }
        for wy in 2..=6 {
            let py = shore_y + wy;
            if py < H as i32 {
                cv.blend(x, py, rgb_hex(0x071e24), 0.36 * (1.0 - wy as f32 / 7.0));
            }
        }
    }
}

/// Pinta um bosque elegante de bambus arqueados enraizados no promontório, com nós e copas leves!
fn paint_bamboo_grove(cv: &mut PixelCanvas, x0: i32, _x1: i32, base_y: i32, seed: u32) {
    let stalk_dark = rgb_hex(0x143222);
    let stalk_mid = rgb_hex(0x2a5e38);
    let stalk_lit = rgb_hex(0x6ea854);
    let node_ring = rgb_hex(0xc8da80);
    let leaf_pal = [
        rgb_hex(0x163826),
        rgb_hex(0x2c663e),
        rgb_hex(0x52924c),
        rgb_hex(0x9ac466),
    ];

    // 5 colmos orgânicos em arco suave, bem ancorados na terra da península (sem parecer grade!)
    let stalks: [(i32, i32, f32, i32); 5] = [
        (x0 + 2, 76, -0.10, 1),
        (x0 + 11, 90, 0.14, 1),
        (x0 + 20, 68, 0.08, 1),
        (x0 + 30, 82, 0.18, 1),
        (x0 + 38, 56, 0.22, 1),
    ];

    for (idx, &(bx, height, lean, half_w)) in stalks.iter().enumerate() {
        let s = seed + idx as u32 * 19;
        for dy in 0..height {
            let y = base_y - dy;
            if y < 28 {
                break;
            }
            let u = dy as f32 / height as f32;
            let cx = bx + (u * u * lean * height as f32).round() as i32;
            let is_node = dy > 5 && (dy % 12 == 0);
            let hw = if u > 0.72 { 0 } else { half_w };
            for dx in -hw..=hw {
                let col = if is_node {
                    if dx >= 0 { node_ring } else { stalk_dark }
                } else if dx == hw {
                    stalk_lit
                } else if dx == -hw {
                    stalk_dark
                } else {
                    stalk_mid
                };
                cv.set(cx + dx, y, col);
            }

            // Folhagem graciosa concentrada nos nós da copa superior (u > 0.45)
            if is_node && u > 0.45 {
                let boughs: [(i32, i32, i32); 4] = [
                    (-1, 10, -3),
                    (1, 13, -4),
                    (1, 9, 1),
                    (-1, 8, 2),
                ];
                for &(dir, len, slope_y) in &boughs {
                    let jitter = ((hash2(cx, y, s + (dir + 2) as u32) - 0.5) * 3.0) as i32;
                    let total = (len + jitter).max(5);
                    for step in 1..=total {
                        let lx = cx + dir * step;
                        let ly = y + (slope_y * step) / total + (step * step) / 22;
                        let lf_lum = (0.36 + if dir > 0 { 0.44 } else { 0.14 }
                            - (step as f32 / 15.0) * 0.24)
                            .clamp(0.0, 1.0);
                        cv.set(lx, ly, ramp_dither(&leaf_pal, lf_lum, lx, ly));
                        if step > 1 && step < total - 1 {
                            cv.set(lx, ly + 1, leaf_pal[0]);
                        }
                    }
                }
            }
        }
    }
}

/// Pinta a Ponte Imperial Shinobi de Cedro, Pedra Musgosa e Postes Laqueados com Lanternas Tōrō!
fn paint_emerald_sanctuary_bridge(
    cv: &mut PixelCanvas,
    rect: &VirtualArenaRect,
    floor_y: i32,
    seed: u32,
) {
    let ink = rgb_hex(0x130e10);
    let wood_pal = [
        rgb_hex(0x3a2016),
        rgb_hex(0x643822),
        rgb_hex(0x945834),
        rgb_hex(0xce8e52),
    ];
    let stone_pal = [
        rgb_hex(0x222c30),
        rgb_hex(0x405054),
        rgb_hex(0x6c7c78),
        rgb_hex(0xa8b09c),
    ];
    let lacquer_hi = rgb_hex(0xc84634);
    let lacquer_mid = rgb_hex(0x8a2822);
    let lacquer_lo = rgb_hex(0x4c1618);
    let brass_cap = rgb_hex(0xf2ca62);

    // 1. Pilares robustos de pedra talhada com musgo emergindo da lagoa esmeralda
    let piers = [24, 128, 240, 352, 456];
    for &px in &piers {
        for y in (floor_y + 10)..H as i32 {
            let water_fade = ((y - (floor_y + 10)) as f32 / 24.0).clamp(0.0, 1.0);
            let dy = y - (floor_y + 10);
            for dx in -5i32..=5 {
                let seam = dy % 4 == 0 || ((dx + (dy / 4) * 3).rem_euclid(5) == 0);
                let col = if dx.abs() == 5 || seam {
                    ink
                } else {
                    let lum = (0.64 - dx as f32 * 0.08 + (hash2(px + dx, y, seed) - 0.5) * 0.12)
                        .clamp(0.0, 1.0);
                    let mut c = ramp_dither(&stone_pal, lum, px + dx, y);
                    if dy < 6 && hash2(px + dx, y, seed + 3) > 0.62 {
                        c = rgb_hex(0x3a6e42); // toque sutil de musgo na pedra úmida!
                    }
                    lerp3(c, rgb_hex(0x0b2a32), water_fade * 0.50)
                };
                cv.set(px + dx, y, col);
            }
        }
        // Anel fino de espuma na linha d'água do pilar
        for dx in -7i32..=7 {
            if hash2(px + dx, floor_y + 24, seed + 7) > 0.36 {
                cv.blend(px + dx, (floor_y + 24).min(H as i32 - 2), rgb_hex(0xdcf8f2), 0.42);
            }
        }
    }

    // 2. Postes laqueados vermelhos com ponteiras de bronze + cordas duplas em catenária
    let mut posts = Vec::new();
    let mut px = 18;
    while px <= W as i32 - 18 {
        posts.push(px);
        px += 55;
    }
    if let Some(&last) = posts.last() {
        if W as i32 - 18 - last > 24 {
            posts.push(W as i32 - 18);
        }
    }

    let rope_hi = rgb_hex(0xd6a468);
    let rope_lo = rgb_hex(0x644026);
    for pair in posts.windows(2) {
        let p0 = pair[0];
        let p1 = pair[1];
        let dist = (p1 - p0).max(1) as f32;
        for rx in p0..=p1 {
            let u = (rx - p0) as f32 / dist;
            let sag1 = u * (1.0 - u) * 16.0;
            let sag2 = u * (1.0 - u) * 10.0;
            let ry1 = (floor_y as f32 - 13.0 + sag1).round() as i32;
            let ry2 = (floor_y as f32 - 6.0 + sag2).round() as i32;
            cv.set(rx, ry1, rope_hi);
            cv.set(rx, ry1 + 1, rope_lo);
            cv.set(rx, ry2, rope_lo);
        }
    }

    for &p in &posts {
        for dy in -18..=2 {
            let y = floor_y + dy;
            let is_cap = dy <= -16;
            let hw: i32 = if is_cap { 3 } else { 2 };
            for dx in -hw..=hw {
                let col = if dx.abs() == hw || dy == -18 {
                    ink
                } else if is_cap {
                    if dx <= 0 { brass_cap } else { rgb_hex(0x9e7028) }
                } else if dx < 0 {
                    lacquer_hi
                } else if dx == 0 {
                    lacquer_mid
                } else {
                    lacquer_lo
                };
                cv.set(p + dx, y, col);
            }
        }
    }

    // 3. Tablado de cedro em perspectiva + viga longitudinal com rebites de bronze
    for y in (floor_y - 2)..=(floor_y + 11) {
        let dy = y - (floor_y - 2);
        for x in 0..W as i32 {
            let persp = ((x - W as i32 / 2) as f32 / (W as f32 * 0.5)) * (dy as f32 * 0.55);
            let px_p = (x as f32 - persp).round() as i32;
            let plank_id = px_p.div_euclid(9);
            let is_gap = px_p.rem_euclid(9) == 0;
            let pvar = (hash2(plank_id, 5, seed) - 0.5) * 0.16;
            let grain = (fbm(x as f32 * 0.15, y as f32 * 0.55, seed + 13, 2) - 0.5) * 0.15;

            let col = if dy == 0 {
                if is_gap { ink } else { ramp_dither(&wood_pal, (0.88 + pvar).clamp(0.0, 1.0), x, y) }
            } else if dy <= 6 {
                if is_gap {
                    ink
                } else {
                    let lum = (0.74 - dy as f32 * 0.055 + pvar + grain).clamp(0.0, 1.0);
                    ramp_dither(&wood_pal, lum, x, y)
                }
            } else if dy == 7 {
                ink
            } else if dy <= 10 {
                let rivet = (x % 18 == 0) && dy == 9;
                if rivet {
                    brass_cap
                } else {
                    ramp_dither(&wood_pal, (0.36 - (dy - 8) as f32 * 0.08 + grain).clamp(0.0, 1.0), x, y)
                }
            } else {
                ink
            };
            cv.set(x, y, col);
        }
    }

    // 4. Duas Lanternas de Pedra Tōrō emoldurando a entrada da arena + juncos esmeralda
    paint_stone_lantern(cv, (rect.x0 - 8.0).round() as i32, floor_y - 2);
    paint_stone_lantern(cv, (rect.x1 + 8.0).round() as i32, floor_y - 2);

    let reed_hi = rgb_hex(0x88b454);
    let reed_lo = rgb_hex(0x285436);
    for &(base_rx, dir) in &[(6i32, 1i32), (W as i32 - 6, -1)] {
        for k in 0..6 {
            let rx = base_rx + k * 3 * dir;
            let rh = 11 + ((k * 5 + 3) % 9);
            for dy in 0..rh {
                let bend = (dy * dy) / (rh * 3) * dir;
                cv.set(rx + bend, floor_y - 2 - dy, if dy > rh * 2 / 3 { reed_hi } else { reed_lo });
            }
        }
    }
}
