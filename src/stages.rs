//! Gerenciador dos 4 cenários pixel-art realistas em `480×270` (estilo PIXEL SHINOBI × Dusk Patrol):
//! textura base gerada pixel-a-pixel em `pixel_art.rs` + camadas dinâmicas animadas a 60+ fps.

use crate::i18n::{tr};
use macroquad::prelude::*;

use crate::pixel_art::bake_stage_texture;
use crate::stage_volcano::{draw_volcano_foreground, VolcanoStage};

/// Resolução virtual 16:9 exata (divisor inteiro 4× de 1920×1080 Fullscreen — densidade Dusk Patrol!).
pub const VIRT_W: f32 = 480.0;
pub const VIRT_H: f32 = 270.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageTheme {
    SanctuaryIsle = 0, // Santuário nas Nuvens ao Amanhecer Alpino
    AutumnLake = 1,    // Lago do Crepúsculo (Dusk Patrol × Ponte de Outono)
    MoonlitDojo = 2,   // Dojo de Kyoto sob a Lua Cheia e Cerejeiras Sakura
    CrimsonAbyss = 3,  // Caldeira Carmesim Vulcânica ao Eclipse (Boss)
    EmeraldFalls = 4,  // Fiorde Esmeralda & Cachoeiras de Jade ao Pôr do Sol (Dusk Patrol Masterpiece)
}

impl StageTheme {
    pub const ALL: [StageTheme; 5] = [
        StageTheme::SanctuaryIsle,
        StageTheme::AutumnLake,
        StageTheme::EmeraldFalls,
        StageTheme::MoonlitDojo,
        StageTheme::CrimsonAbyss,
    ];

    pub fn name(self) -> &'static str {
        match self {
            StageTheme::SanctuaryIsle => tr("Sanctuary Peak"),
            StageTheme::AutumnLake => tr("Autumn Lake"),
            StageTheme::MoonlitDojo => tr("Moonlit Dojo"),
            StageTheme::CrimsonAbyss => tr("Crimson Caldera"),
            StageTheme::EmeraldFalls => tr("Emerald Falls"),
        }
    }

    pub fn next(self) -> Self {
        let pos = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(pos + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let pos = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(pos + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn for_mission(mission: u32) -> Self {
        match mission {
            1..=4 => StageTheme::SanctuaryIsle,
            5..=8 => StageTheme::AutumnLake,
            9..=12 => StageTheme::EmeraldFalls,
            13..=16 => StageTheme::MoonlitDojo,
            _ => StageTheme::CrimsonAbyss,
        }
    }

    pub fn key_light_tint(self) -> [f32; 3] {
        match self {
            StageTheme::SanctuaryIsle => [0.98, 0.90, 0.78],
            StageTheme::AutumnLake => [1.00, 0.86, 0.62],
            StageTheme::MoonlitDojo => [0.82, 0.90, 1.00],
            StageTheme::CrimsonAbyss => [1.00, 0.60, 0.40],
            StageTheme::EmeraldFalls => [1.00, 0.91, 0.68],
        }
    }

    pub fn shadow_tint(self) -> [f32; 3] {
        match self {
            StageTheme::SanctuaryIsle => [0.14, 0.20, 0.30],
            StageTheme::AutumnLake => [0.22, 0.16, 0.28],
            StageTheme::MoonlitDojo => [0.06, 0.10, 0.20],
            StageTheme::CrimsonAbyss => [0.16, 0.06, 0.12],
            StageTheme::EmeraldFalls => [0.10, 0.22, 0.26],
        }
    }
}

pub struct VirtualArenaRect {
    pub x0: f32,
    pub x1: f32,
    pub y_top: f32,
    pub y_floor: f32,
}

/// Cache das 5 texturas pixel-art `480×270` pré-geradas em CPU com `FilterMode::Nearest`
/// + o vulcão vivo (Crimson Caldera), recalculado a cada quadro em `stage_volcano.rs`.
pub struct StageBank {
    textures: [Texture2D; 5],
    volcano: VolcanoStage,
}

impl StageBank {
    pub fn bake_all(rect: &VirtualArenaRect) -> Self {
        let volcano = VolcanoStage::new(rect);
        Self {
            textures: [
                bake_stage_texture(StageTheme::SanctuaryIsle, rect),
                bake_stage_texture(StageTheme::AutumnLake, rect),
                bake_stage_texture(StageTheme::MoonlitDojo, rect),
                volcano.still_texture(),
                bake_stage_texture(StageTheme::EmeraldFalls, rect),
            ],
            volcano,
        }
    }

    /// Desenha o cenário pixel-art base + camadas animadas atrás dos lutadores.
    pub fn draw_backdrop(&self, stage: StageTheme, rect: &VirtualArenaRect, t: f32) {
        if stage == StageTheme::CrimsonAbyss {
            // Vulcão vivo: céu, lava, fumaça e partículas já saem quantizados na paleta.
            self.volcano.draw(t);
            return;
        }
        let tex = &self.textures[stage as usize];
        draw_texture_ex(
            tex,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(VIRT_W, VIRT_H)),
                ..Default::default()
            },
        );
        draw_animated_back_layer(stage, rect, t);
    }
}

fn draw_soft_glow(cx: f32, cy: f32, max_r: f32, col: Color, peak_alpha: f32) {
    const RINGS: usize = 7;
    for i in 0..RINGS {
        let f = 1.0 - (i as f32 / RINGS as f32);
        let r = max_r * f;
        let a = peak_alpha / (RINGS as f32) * (1.15 - f * 0.45);
        draw_circle(cx, cy, r, Color::new(col.r, col.g, col.b, a));
    }
}

/// Animações dinâmicas atmosféricas atrás dos lutadores (brilho de água, névoa, lanternas, lava).
fn draw_animated_back_layer(stage: StageTheme, rect: &VirtualArenaRect, t: f32) {
    let cx = (rect.x0 + rect.x1) * 0.5;
    let floor_y = rect.y_floor;

    match stage {
        StageTheme::SanctuaryIsle => {
            // 1. Mar de nuvens deslizando lentamente no abismo abaixo do terraço
            for i in 0..7 {
                let fi = i as f32;
                let nx = ((fi * 86.0 + t * (4.0 + (i % 3) as f32 * 1.6)).rem_euclid(VIRT_W + 90.0))
                    - 45.0;
                let ny = floor_y + 18.0 + (i % 3) as f32 * 7.5;
                draw_ellipse(nx, ny, 34.0 + (i % 2) as f32 * 14.0, 4.5, 0.0, Color::new(0.86, 0.82, 0.84, 0.22));
                draw_ellipse(nx, ny - 1.5, 22.0, 2.5, 0.0, Color::new(0.98, 0.90, 0.80, 0.24));
            }
            // 2. Brilho suave na Espada Lendária do altar central
            let pulse = 0.88 + 0.12 * (t * 2.4).sin();
            draw_soft_glow(cx, floor_y - 26.0, 26.0 * pulse, Color::new(1.0, 0.88, 0.48, 1.0), 0.30);
            // 3. Luz quente nas lanternas de pedra Tōrō
            for (idx, lx) in [cx - 86.0, cx + 86.0].iter().enumerate() {
                let fl = 0.88 + 0.12 * (t * 6.2 + idx as f32 * 1.9).sin();
                draw_soft_glow(*lx, floor_y - 20.0, 22.0 * fl, Color::new(1.0, 0.82, 0.42, 1.0), 0.38);
            }
            // 4. Cintilações sutis na cachoeira da encosta à esquerda
            let wf_x = VIRT_W * 0.14;
            for k in 0..6 {
                let fk = k as f32;
                let wy = floor_y - 46.0 + ((t * 18.0 + fk * 6.0).rem_euclid(28.0));
                draw_rectangle(
                    (wf_x + (fk * 1.7).sin() * 1.2).floor(),
                    wy.floor(),
                    1.2,
                    2.5,
                    Color::new(0.92, 0.97, 1.0, 0.45),
                );
            }
        }
        StageTheme::AutumnLake => {
            // 1. Nuvens altas derivando muito suavemente no horizonte crepuscular
            for i in 0..3 {
                let fi = i as f32;
                let nx = ((fi * 175.0 + t * (2.6 + fi * 0.8)).rem_euclid(VIRT_W + 100.0)) - 50.0;
                let ny = 42.0 + fi * 18.0;
                draw_ellipse(nx, ny, 24.0 + fi * 6.0, 2.2, 0.0, Color::new(0.98, 0.84, 0.66, 0.14));
            }
            // 2. Cintilações especulares pixel-a-pixel na água do lago (estilo Dusk Patrol!)
            let sun_x = VIRT_W * 0.74;
            let water_top = floor_y - 54.0;
            for k in 0..34 {
                let fk = k as f32;
                let row_t = (fk / 34.0).powf(1.2);
                let y = water_top + 4.0 + row_t * (VIRT_H - water_top - 8.0);
                let spread = 12.0 + row_t * 78.0;
                let x = sun_x + ((fk * 37.3 + t * 1.2).sin()) * spread;
                let twinkle = ((t * 5.2 + fk * 2.7).sin() * 0.5 + 0.5).powf(2.0);
                if twinkle > 0.38 {
                    let w = (1.0 + row_t * 2.2).floor();
                    draw_rectangle(
                        x.floor(),
                        y.floor(),
                        w,
                        1.0,
                        Color::new(1.0, 0.94, 0.72, twinkle * 0.72),
                    );
                }
            }
            // 3. Lampiões quentes nas extremidades da ponte
            for lx in [rect.x0 - 6.0, rect.x1 + 6.0] {
                let fl = 0.88 + 0.12 * (t * 6.8 + lx).sin();
                draw_soft_glow(lx, floor_y - 16.0, 18.0 * fl, Color::new(1.0, 0.80, 0.36, 1.0), 0.36);
            }
        }
        StageTheme::MoonlitDojo => {
            // 1. Nuvens finas prateadas passando suavemente no céu noturno
            for i in 0..3 {
                let fi = i as f32;
                let nx = ((fi * 165.0 + t * (3.2 + fi * 1.0)).rem_euclid(VIRT_W + 100.0)) - 50.0;
                let ny = 96.0 + fi * 11.0;
                draw_ellipse(nx, ny, 28.0 + fi * 5.0, 2.0, 0.0, Color::new(0.18, 0.28, 0.46, 0.22));
            }
            // 2. Lanternas de papel vermelhas balançando junto ao Portal Torii
            for lx in [cx - 60.0, cx + 60.0] {
                let sway = (t * 1.9 + lx * 0.07).sin() * 2.2;
                let ly = floor_y - 72.0;
                draw_line(lx, floor_y - 96.0, lx + sway, ly - 6.0, 1.0, Color::new(0.16, 0.14, 0.22, 1.0));
                draw_soft_glow(lx + sway, ly, 26.0, Color::new(1.0, 0.56, 0.22, 1.0), 0.42);
                draw_ellipse(lx + sway, ly, 4.0, 6.2, 0.0, Color::new(0.92, 0.28, 0.18, 1.0));
                draw_ellipse(lx + sway - 0.8, ly, 2.0, 3.8, 0.0, Color::new(1.0, 0.86, 0.46, 0.94));
            }
            // 3. Cintilações prateadas da lua na água sob a ponte
            let moon_x = VIRT_W * 0.50;
            for k in 0..22 {
                let fk = k as f32;
                let row_t = fk / 22.0;
                let y = floor_y + 13.0 + row_t * (VIRT_H - floor_y - 16.0);
                let spread = 14.0 + row_t * 48.0;
                let x = moon_x + (fk * 19.7 + t * 1.4).sin() * spread;
                let tw = ((t * 4.4 + fk * 2.1).sin() * 0.5 + 0.5).powf(2.0);
                if tw > 0.35 {
                    draw_rectangle(
                        x.floor(),
                        y.floor(),
                        (1.5 + row_t * 2.0).floor(),
                        1.0,
                        Color::new(0.88, 0.94, 1.0, tw * 0.70),
                    );
                }
            }
        }
        // Desenhado inteiro em `stage_volcano.rs` (camada viva por quadro).
        StageTheme::CrimsonAbyss => {}
        StageTheme::EmeraldFalls => {
            let water_top = floor_y - 54.0;
            let sun_x = VIRT_W * 0.37;

            // 1. Véus de água caindo continuamente na Cachoeira Principal (2 quedas) e Cachoeira Direita!
            // Queda superior (x = 96..118, y = 128..154) e queda inferior (x = 94..120, y = 154..182)
            for k in 0..22 {
                let fk = k as f32;
                let col_u = (fk * 0.37).fract();
                let wx = 96.0 + col_u * 21.0;
                let speed = 28.0 + (k % 4) as f32 * 7.5;
                let wy = 128.0 + ((t * speed + fk * 9.3).rem_euclid(52.0));
                let len = 3.0 + (k % 3) as f32 * 1.5;
                let col = if k % 3 == 0 {
                    Color::new(0.95, 0.99, 1.0, 0.72)
                } else {
                    Color::new(0.68, 0.94, 0.96, 0.56)
                };
                draw_rectangle(wx.floor(), wy.floor(), 1.2, len, col);
            }
            // Queda secundária prateada no penhasco direito (x = 342..352, y = 124..182)
            for k in 0..10 {
                let fk = k as f32;
                let wx = 342.0 + (fk * 0.43).fract() * 9.0;
                let wy = 124.0 + ((t * (24.0 + (k % 3) as f32 * 6.0) + fk * 11.7).rem_euclid(56.0));
                draw_rectangle(
                    wx.floor(),
                    wy.floor(),
                    1.0,
                    3.0,
                    Color::new(0.86, 0.97, 0.98, 0.58),
                );
            }

            // 2. Névoa viva e pulsante na base das duas cachoeiras + anéis de espuma
            for i in 0..6 {
                let fi = i as f32;
                let phase = (t * 0.42 + fi / 6.0).fract();
                let mx = 107.0 + (t * 1.1 + fi * 1.9).sin() * 11.0 + (phase - 0.5) * 14.0;
                let my = water_top + 2.0 - phase * 10.0;
                let a = (1.0 - phase) * 0.24;
                draw_ellipse(mx, my, 10.0 + phase * 10.0, 3.2 + phase * 2.5, 0.0, Color::new(0.92, 0.98, 0.96, a));
            }
            let mist_r = 10.0 + (t * 2.8).sin() * 1.8;
            draw_ellipse(347.0, water_top + 2.0, mist_r, 2.8, 0.0, Color::new(0.88, 0.96, 0.96, 0.22));

            // 3. Revoada de 3 garças brancas planando suavemente sobre o vale do fiorde!
            for b in 0..3 {
                let fb = b as f32;
                let bx = ((t * (7.5 + fb * 0.8) + fb * 38.0 + 135.0).rem_euclid(VIRT_W + 60.0)) - 30.0;
                let by = 78.0 + fb * 9.0 + (t * 1.4 + fb * 1.7).sin() * 3.0;
                let wing = (t * 5.8 + fb * 2.1).sin();
                let wy_tip = if wing > 0.0 { -1.5 } else { 1.5 };
                let bird_col = Color::new(0.98, 0.95, 0.88, 0.85);
                draw_rectangle(bx.floor(), by.floor(), 2.0, 1.0, bird_col);
                draw_rectangle((bx - 2.0).floor(), (by + wy_tip).floor(), 2.0, 1.0, bird_col);
                draw_rectangle((bx + 2.0).floor(), (by + wy_tip).floor(), 2.0, 1.0, bird_col);
            }

            // 4. Cintilações douradas especulares na lagoa esmeralda sob o sol (estilo Dusk Patrol!)
            for k in 0..34 {
                let fk = k as f32;
                let row_t = (fk / 34.0).powf(1.18);
                let y = water_top + 6.0 + row_t * (VIRT_H - water_top - 10.0);
                let spread = 14.0 + row_t * 72.0;
                let x = sun_x + ((fk * 33.7 + t * 1.15).sin()) * spread;
                let tw = ((t * 4.9 + fk * 2.5).sin() * 0.5 + 0.5).powf(2.0);
                if tw > 0.36 {
                    let w = (1.0 + row_t * 2.4).floor();
                    draw_rectangle(
                        x.floor(),
                        y.floor(),
                        w,
                        1.0,
                        Color::new(1.0, 0.95, 0.74, tw * 0.74),
                    );
                }
            }

            // 5. Luz quente no Pavilhão Imperial de Jade e nas 2 lanternas Tōrō da ponte
            let pav_fl = 0.90 + 0.10 * (t * 5.4).sin();
            draw_soft_glow(398.0, water_top - 22.0, 22.0 * pav_fl, Color::new(1.0, 0.80, 0.38, 1.0), 0.32);
            for (idx, lx) in [rect.x0 - 8.0, rect.x1 + 8.0].iter().enumerate() {
                let fl = 0.88 + 0.12 * (t * 6.5 + idx as f32 * 2.1).sin();
                draw_soft_glow(*lx, floor_y - 16.0, 20.0 * fl, Color::new(1.0, 0.84, 0.42, 1.0), 0.38);
            }
        }
    }
}

/// Partículas ambiente em primeiro plano (pó dourado, folhas de outono, pétalas sakura, brasas, folhas de bambu).
pub fn draw_stage_foreground_particles(stage: StageTheme, rect: &VirtualArenaRect, t: f32) {
    match stage {
        StageTheme::SanctuaryIsle => {
            for i in 0..24 {
                let fi = i as f32;
                let seed = fi * 17.31 + 3.7;
                let x = rect.x0
                    + ((seed * 41.7 + (t * 2.0 + fi * 1.7).sin() * 16.0)
                        .rem_euclid(rect.x1 - rect.x0));
                let span_y = rect.y_floor - rect.y_top + 16.0;
                let y = rect.y_floor
                    - ((t * (4.2 + (i % 4) as f32 * 1.5) + fi * 23.0).rem_euclid(span_y));
                let pulse = 0.50 + 0.50 * (t * 3.8 + fi * 2.1).sin();
                draw_soft_glow(x, y, 4.2 * pulse, Color::new(1.0, 0.90, 0.54, 1.0), 0.22 * pulse);
                draw_rectangle(x.floor(), y.floor(), 1.0, 1.0, Color::new(1.0, 0.97, 0.84, 0.92));
            }
        }
        StageTheme::AutumnLake => {
            let leaf_cols = [
                Color::new(0.89, 0.50, 0.28, 0.95),
                Color::new(0.96, 0.72, 0.34, 0.95),
                Color::new(0.76, 0.32, 0.24, 0.95),
                Color::new(0.95, 0.82, 0.44, 0.95),
            ];
            for i in 0..22 {
                let fi = i as f32;
                let x = (VIRT_W
                    - ((t * (18.0 + (i % 5) as f32 * 4.5) + fi * 37.0).rem_euclid(VIRT_W + 24.0)))
                    + 12.0;
                let y = (t * (8.0 + (i % 3) as f32 * 2.8) + fi * 29.0).rem_euclid(VIRT_H)
                    + (t * 2.6 + fi).sin() * 4.5;
                draw_rectangle(x.floor(), y.floor(), 2.0, 1.0, leaf_cols[i % leaf_cols.len()]);
            }
        }
        StageTheme::MoonlitDojo => {
            for i in 0..28 {
                let fi = i as f32;
                let x = (VIRT_W
                    - ((t * (14.0 + (i % 4) as f32 * 3.2) + fi * 31.0).rem_euclid(VIRT_W + 16.0)))
                    + 8.0;
                let y = (t * (9.0 + (i % 3) as f32 * 2.2) + fi * 21.0).rem_euclid(VIRT_H)
                    + (t * 3.0 + fi).cos() * 3.5;
                let col = if i % 2 == 0 {
                    Color::new(1.0, 0.82, 0.90, 0.92)
                } else {
                    Color::new(0.95, 0.66, 0.80, 0.86)
                };
                draw_rectangle(x.floor(), y.floor(), 2.0, 1.0, col);
            }
        }
        StageTheme::CrimsonAbyss => draw_volcano_foreground(rect, t),
        StageTheme::EmeraldFalls => {
            // Folhas de bambu verde-jade deslizando na brisa do vale
            for i in 0..16 {
                let fi = i as f32;
                let x = (t * (13.0 + (i % 4) as f32 * 3.0) + fi * 33.0).rem_euclid(VIRT_W + 20.0) - 10.0;
                let y = (t * (6.5 + (i % 3) as f32 * 2.0) + fi * 24.0).rem_euclid(VIRT_H)
                    + (t * 2.4 + fi).sin() * 4.0;
                let col = if i % 2 == 0 {
                    Color::new(0.46, 0.78, 0.44, 0.90)
                } else {
                    Color::new(0.76, 0.88, 0.48, 0.88)
                };
                draw_rectangle(x.floor(), y.floor(), 2.5, 1.0, col);
            }
            // Vaga-lumes dourados crepusculares flutuando perto da lagoa e da ponte
            for i in 0..14 {
                let fi = i as f32;
                let x = (fi * 36.7 + (t * 2.2 + fi * 1.3).sin() * 18.0).rem_euclid(VIRT_W);
                let y = rect.y_floor - 48.0 + (t * 1.7 + fi * 2.3).cos() * 34.0;
                let pulse = (0.5 + 0.5 * (t * 4.2 + fi * 1.9).sin()).powf(1.6);
                draw_soft_glow(x, y, 4.5 * pulse, Color::new(1.0, 0.92, 0.50, 1.0), 0.26 * pulse);
                draw_rectangle(x.floor(), y.floor(), 1.0, 1.0, Color::new(1.0, 0.98, 0.82, 0.92 * pulse));
            }
        }
    }
}
