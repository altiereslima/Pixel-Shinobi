//! Match overlay and menu accents for the new presentation.
use super::*;

const INK: Color = Color::from_hex(0x110e19);
const PAPER: Color = Color::from_hex(0xffe9bc);

fn facet(x: f32, y: f32, w: f32, h: f32, b: f32, c: Color) {
    draw_rectangle(x + b, y, w - 2. * b, h, c);
    draw_rectangle(x, y + b, b, h - 2. * b, c);
    draw_rectangle(x + w - b, y + b, b, h - 2. * b, c);
    draw_rectangle(x + b * 0.5, y + b * 0.5, w - b, h - b, c);
}

fn steel(x: f32, y: f32, w: f32, h: f32, u: f32) {
    let x = x.round();
    let y = y.round();
    for (i, hex) in [0x110f1c, 0xe4d3bd, 0x716876, 0x918590, 0x504657, 0x171421]
        .into_iter()
        .enumerate()
    {
        let d = i as f32 * u;
        facet(
            x + d,
            y + d,
            w - 2. * d,
            h - 2. * d,
            3. * u,
            Color::from_hex(hex),
        );
    }
    draw_rectangle(
        x + 3. * u,
        y + h - 2. * u,
        w - 6. * u,
        u,
        Color::from_hex(0x433849),
    );
    for a in [x + 3. * u, x + w - 4. * u] {
        for b in [y + 3. * u, y + h - 4. * u] {
            draw_rectangle(a - u, b - u, 3. * u, 3. * u, INK);
            draw_rectangle(a, b - u, u, 2. * u, Color::from_hex(0xe8ceb1));
        }
    }
}

impl PixelUi {
    pub(super) fn fit(&self, s: &str, limit: f32, w: f32) -> f32 {
        limit
            .min(w / self.font.measure(s, 1.).0.max(1.))
            .floor()
            .max(1.)
    }
    pub(super) fn stack_hud(&self, gs: &GameState) {
        let (x, y, w) = (0.,0.,crate::render_pixel::STACK_SIZE.0 as f32);
        let u = w / 512.;
        let title = if gs.cfg.mode == GameMode::Campaign {
            gs.active_mission_title.clone()
        } else {
            gs.cfg.stage.name().to_uppercase()
        };
        // Keep the glyphs aligned to whole cells. Longer translated mission
        // names can use a second line instead of spilling onto the life bars.
        let plate_w = (180. * u).round();
        let center = x + w * 0.5;
        let text_w = plate_w - 16. * u;
        let lines = title.split_once(':').filter(|_| self.font.measure(&title, 1.).0 > text_w);
        let plate_h = (30. * u).round().max(if lines.is_some() { 35. } else { 0. });
        let top = (y + 2. * u).round();
        steel(center - (plate_w * 0.5).round(), top, plate_w, plate_h, u);
        if let Some((level, name)) = lines {
            self.font.draw_centered_outlined(level.trim(), center, top + 8., 1., GOLD, INK);
            self.font.draw_centered_outlined(name.trim(), center, top + 20., 1., PAPER, INK);
        } else {
            let sc = self.fit(&title, (1.35 * u).round(), text_w);
            self.font.draw_centered_outlined(
                &title, center, top + (plate_h - 7. * sc) * 0.5, sc, PAPER, INK,
            );
        }
        for right in [false, true] {
            let team: Vec<_> = gs
                .puppets
                .iter()
                .filter(|p| (p.team != 0) == right)
                .collect();
            let Some(p) = team.iter().find(|p| !p.is_ko()).or(team.first()) else {
                continue;
            };
            let living = team.iter().filter(|p| !p.is_ko()).count();
            let coop = gs.cfg.mode == GameMode::Coop && !right && team.len()==2;
            let name = if coop { "P1 + P2".into() } else if !right {
                tr("PLAYER 1").into()
            } else if gs.cfg.mode == GameMode::Versus {
                tr("PLAYER 2").into()
            } else {
                trf("ENEMIES {}/{}", &[&living, &team.len()])
            };
            let sc = self.fit(&name, (1.28 * u).round(), 145. * u);
            let tx = if right {
                x + w - 9. * u - self.font.measure(&name, sc).0
            } else {
                x + 9. * u
            };
            let accent = Color::from_hex(if right { 0xff9843 } else { 0xffda70 });
            self.font
                .draw_arcade(&name, tx, y + 6. * u, sc, PAPER, accent, INK);
            let start = if right { x + w - 158. * u } else { x + 28. * u };
            let cy = y + 18. * u;
            let bw = 130. * u;
            facet(start, cy, bw, 18. * u, 2. * u, INK);
            facet(
                start + u,
                cy + u,
                bw - 2. * u,
                16. * u,
                u,
                Color::from_hex(0x998995),
            );
            facet(start + 2. * u, cy + 2. * u, bw - 4. * u, 14. * u, u, INK);
            let hp = team.iter().map(|q| q.hp_ratio()).sum::<f32>() / team.len() as f32;
            let width = ((bw - 13. * u) * hp).round();
            let bx = if right {
                start + bw - 10. * u - width
            } else {
                start + 10. * u
            };
            let palette = if right {
                [0xf68927, 0xffce5a, 0xff951a, 0xf35b13, 0xb22b23]
            } else {
                [0x208ccb, 0x82faff, 0x1edfff, 0x129bf0, 0x2145b6]
            };
            for (i, (a, h)) in [(0., 1.), (1., 2.), (3., 3.), (6., 4.), (10., 2.)]
                .into_iter()
                .enumerate()
            {
                draw_rectangle(
                    bx,
                    cy + (3. + a) * u,
                    width,
                    h * u,
                    Color::from_hex(palette[i]),
                );
            }
            if coop {
                let bx=start+10.*u;
                draw_rectangle(bx,cy+3.*u,bw-13.*u,12.*u,INK);
                for (i,palette) in [[0x8af7ff,0x1bb7fb,0x1555ab],[0xb2ffae,0x35d885,0x16895a]].iter().enumerate(){
                    let y=cy+(3.+i as f32*7.)*u;
                    let width=((bw-13.*u)*team[i].hp_ratio()).round();
                    for (j,(offset,h)) in [(0.,1.),(1.,3.),(4.,1.)].into_iter().enumerate(){
                        draw_rectangle(bx,y+offset*u,width,h*u,Color::from_hex(palette[j]));
                    }
                }
            }
            let px = if right { x + w - 40. * u } else { x + 6. * u };
            steel(px, cy - u, 34. * u, 34. * u, u);
            let kind = if coop && team[0].is_ko() {2} else if p.is_shadow {
                3
            } else if p.is_boss {
                4
            } else if right {
                1
            } else {
                0
            };
            draw_texture_ex(
                &self.heads[kind],
                px + 5. * u,
                cy + 4. * u,
                if living == 0 { GRAY } else { WHITE },
                DrawTextureParams {
                    dest_size: Some(vec2(24. * u, 24. * u)),
                    flip_x: right,
                    ..Default::default()
                },
            );
        }
    }
}

const PEARL: Color = Color::from_hex(0xfff3d8);
const GOLD: Color = Color::from_hex(0xffc464);
const VERMILION: Color = Color::from_hex(0xe54126);
const NIGHT: Color = Color::from_hex(0x10101e);

fn grain(i: usize) -> f32 {
    (i.wrapping_mul(38121)
        .wrapping_add(1783)
        .wrapping_mul(i + 31)
        % 73) as f32
        / 73.
}

// A stepped ink edge. The scattered streaks are stable as the selection moves.
fn stroke(x: f32, y: f32, w: f32, h: f32, u: f32, c: Color) {
    let rows = (h / u).round() as usize;
    for i in 0..rows {
        let f = i as f32 / rows as f32;
        let a = (grain(i) * 7. + (1. - f) * 5.).round() * u;
        let b = (grain(i + 43) * if f > 0.7 || f < 0.2 { 24. } else { 10. } + f * 8.).round() * u;
        draw_rectangle(x + a, y + i as f32 * u, w - b - a, u, c);
        if i % 3 == 0 {
            draw_rectangle(
                x + w - b + 3. * u,
                y + i as f32 * u,
                grain(i + 1) * 8. * u,
                u,
                c,
            );
        }
    }
}

// Hand-lettered arcade wordmark. Rows are 7-bit masks, with a one-pixel
// slant applied at native resolution before the integer upscale.
fn wordmark(ui: &PixelUi, x: f32, y: f32, u: f32) {
    let letters = [
        [62, 127, 112, 112, 126, 63, 7, 7, 127, 126], // S
        [119, 119, 119, 119, 127, 127, 119, 119, 119, 119],
        [127, 127, 28, 28, 28, 28, 28, 28, 127, 127],
        [99, 115, 115, 123, 123, 111, 111, 103, 103, 99],
        [62, 127, 99, 99, 99, 99, 99, 99, 127, 62],
        [126, 127, 103, 103, 126, 127, 103, 103, 127, 126],
        [127, 127, 28, 28, 28, 28, 28, 28, 127, 127],
    ];
    for (i, ch) in ["P", "I", "X", "E", "L"].iter().enumerate() {
        ui.font
            .display_text(ch, x + (17. + i as f32 * 19.) * u, y + 1., GOLD, None);
    }
    for k in 0..3 {
        draw_rectangle(
            x + (118. + k as f32 * 9.) * u,
            y + 6. * u,
            (5. + k as f32 * 2.) * u,
            2. * u,
            VERMILION,
        );
    }
    for pass in [2, 1, 0] {
        for (i, glyph) in letters.iter().enumerate() {
            for j in 0..40 {
                let bits = glyph[j / 4];
                let c = if pass == 2 {
                    INK
                } else if pass == 1 {
                    Color::from_hex(0xaf3226)
                } else if j < 27 {
                    PEARL
                } else {
                    Color::from_hex(0xffcc79)
                };
                for k in 0..7 {
                    if bits & (64 >> k) == 0 {
                        continue;
                    }
                    let dx = (i * 32 + k * 4 + (39 - j) / 3) as f32;
                    let dy = (j + pass * 2) as f32;
                    draw_rectangle(x + dx * u, y + (21. + dy) * u, 4. * u, u, c);
                }
            }
        }
    }
    for j in 0..215 {
        let h = (6. - j as f32 * 0.024 + grain(j) * 2.).floor();
        let dy = 73. - (j as f32 * 0.035).floor();
        draw_rectangle(x + (j as f32 - 4.) * u, y + dy * u, u, h * u, VERMILION);
    }
}

impl PixelUi {
    pub(super) fn modern_menu(&self, gs: &GameState, pad: bool) {
        let (sw,sh)=crate::render_pixel::STACK_SIZE;
        let (x,y,w,h) = (0.,0.,sw as f32,sh as f32);
        let u = w / 640.;
        let s = w / 1280.;
        let t = get_time() as f32;
        if gs.menu_page == MenuPage::Main {
            for j in 0..360 {
                let k = j as f32;
                let end = (298. - 0.14 * k + (k * 0.121).sin() * 4. + grain(j) * 10.).floor();
                let fade = |a: f32| Color::new(0.031, 0.036, 0.091, a);
                draw_rectangle(x, y + k * u, end * u, u, fade(0.945));
                draw_rectangle(
                    x + end * u,
                    y + k * u,
                    (6. + grain(j + 42) * 15.) * u,
                    u,
                    fade(0.72),
                );
                draw_rectangle(
                    x + (end + 3.) * u,
                    y + k * u,
                    (8. + grain(j + 11) * 25.) * u,
                    u,
                    fade(0.31),
                );
            }
            wordmark(self, x + 25. * u, y + 32. * u, u);
            let labels = [
                tr("CAMPANHA"),
                tr("BATALHA"),
                tr("CONTRA"),
                tr("COOPERATIVO"),
                tr("OPÇÕES"),
                tr("SAIR"),
            ];
            for (j, label) in labels.iter().enumerate() {
                let selected = j == gs.menu_cursor;
                let row = y + (132. + j as f32 * 29. + if j > 3 { 9. } else { 0. }) * u;
                if selected {
                    stroke(
                        x + 14. * u,
                        row - 5. * u,
                        PixelFont::display_width(label) + 76. * u,
                        24. * u,
                        u,
                        Color::from_hex(0xc23020),
                    );
                    let a = x + (28. + (t * 4.).sin().round()) * u;
                    for v in -4i32..=4 {
                        let len = (4 - v.abs()) as f32;
                        draw_rectangle(
                            a - len * u,
                            row + (7. + v as f32) * u,
                            (2. * len + 1.) * u,
                            u,
                            GOLD,
                        );
                    }
                }
                self.font.display_text(
                    label, x + 44. * u, row + 7. * u - 6.,
                    if selected { PEARL } else { Color::from_hex(0xd4d2de) },
                    None,
                );
            }
            draw_rectangle(
                x + 42. * u,
                y + 239. * u,
                154. * u,
                u,
                Color::new(0.97, 0.85, 0.64, 0.3),
            );
            let name = gs.visible_stage().name().to_uppercase();
            let sc = self.fit(&name, u, 195. * u);
            let wide = self.font.measure(&name, sc).0;
            let bx = x + w - wide - 34. * u;
            draw_rectangle(
                bx - 8. * u,
                y + h - 32. * u,
                wide + 26. * u,
                18. * u,
                Color::new(0.03, 0.035, 0.09, 0.85),
            );
            draw_rectangle(bx - 8. * u, y + h - 32. * u, 2. * u, 18. * u, VERMILION);
            self.font.draw(&name, bx, y + h - 26. * u, sc, PAPER);
        } else {
            let (px, py, pw, ph) = (x + 22. * u, y + 34. * u, (351. * u).max(332.), 275. * u);
            draw_rectangle(x, y, w, h, Color::new(0.02, 0.02, 0.07, 0.36));
            panel(px, py, pw, ph, s);
            match gs.menu_page {
                MenuPage::Options => self.draw_options_panel(
                    gs,
                    gs.options_tab,
                    gs.menu_cursor,
                    px,
                    py,
                    pw,
                    ph,
                    s,
                    t,
                    false,
                ),
                MenuPage::Battle => self.draw_menu_page_battle(gs, px, py, pw, ph, s, t),
                MenuPage::Versus => self.draw_menu_page_versus(gs, px, py, pw, ph, s, t),
                MenuPage::Coop => self.draw_menu_page_coop(gs, px, py, pw, ph, s, t),
                MenuPage::Main => unreachable!(),
            }
        }
        let main = gs.menu_page == MenuPage::Main;
        let mut a = x + 28. * u;
        let by = y + 332. * u;
        let ps = gs.controller_style == ControllerStyle::PlayStation;
        let hints = if pad {
            [
                "D-PAD",
                if ps { "X" } else { "A" },
                if ps { "O" } else { "B" },
                "L/R",
            ]
        } else {
            ["WASD", "ENTER", "ESC", "TAB"]
        };
        for (j, label) in [tr("NAVEGAR"), tr("CONFIRMAR"), tr("VOLTAR"), tr("ABAS")]
            .iter()
            .enumerate()
        {
            if main && j > 1 || j == 3 && gs.menu_page != MenuPage::Options {
                break;
            }
            let sc = u.floor().max(1.);
            let key = hints[j];
            let kw = self.font.measure(key, sc).0 + 8. * u;
            draw_rectangle(a, by - 3. * u, kw, 13. * u, Color::from_hex(0xf5cd8d));
            self.font.draw(key, a + 4. * u, by, sc, NIGHT);
            a += kw + 4. * u;
            self.font.draw_outlined(label, a, by, sc, PEARL, NIGHT);
            a += self.font.measure(label, sc).0 + 10. * u;
        }
        if gs.video.show_fps {
            self.draw_fps_badge(gs.fps_smoothed, w, s);
        }
    }
}

pub(super) fn panel(x: f32, y: f32, w: f32, h: f32, s: f32) {
    let c = Color::new(0.033, 0.039, 0.09, 0.963);
    draw_rectangle(x, y, w, h, c);
    draw_rectangle(x, y, 4. * s, h, VERMILION);
    draw_rectangle(x + 4. * s, y, w - 4. * s, 2. * s, GOLD);
    for j in 0..3 {
        draw_rectangle(
            x + w - (26. + j as f32 * 11.) * s,
            y + 10. * s,
            6. * s,
            3. * s,
            VERMILION,
        );
    }
}

pub(super) fn selection(x: f32, y: f32, w: f32, h: f32, s: f32) {
    draw_rectangle(x, y, w, h, Color::from_hex(0x9c2926));
    draw_rectangle(x, y, 5. * s, h, GOLD);
}
