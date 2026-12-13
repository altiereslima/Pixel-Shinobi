//! Alternate 480 × 270 arenas. The input tiles already coincide with the
//! screen grid, so compositing only writes exact cell colors and depth.
use super::*;
use StageTheme::*;

type Plate = [u8; VIEW_W * VIEW_H * 3];

fn backdrop(stage: StageTheme, valley: bool) -> &'static Plate {
    macro_rules! plate {
        ($name:literal) => {
            include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".rgb"))
        };
    }
    match stage {
        SanctuaryIsle if valley => plate!("pico-vale"),
        SanctuaryIsle => plate!("pico-templo"),
        AutumnLake => plate!("lago"),
        EmeraldFalls => plate!("cachoeiras"),
        MoonlitDojo => plate!("dojo"),
        CrimsonAbyss => plate!("caldeira"),
    }
}

pub(super) fn build(s: &mut Surface, cam: Camera, stage: StageTheme, valley: bool) {
    s.pix.fill(EMPTY);
    s.touched.clear();
    let rgb = backdrop(stage, valley);
    for (y, row) in rgb.chunks_exact(VIEW_W * 3).enumerate() {
        let offset = (VIEW_Y + y) * W + VIEW_X;
        for (px, c) in s.pix[offset..offset + VIEW_W]
            .iter_mut()
            .zip(row.chunks_exact(3))
        {
            px.rgb = u32::from_be_bytes([0, c[0], c[1], c[2]]);
            // The dojo art supplies the entire tatami. Mark it as a shadow receiver.
            if stage == MoonlitDojo && y >= 199 {
                px.height = 0;
            }
        }
    }
    match stage {
        AutumnLake | EmeraldFalls => bridge::draw(s, cam, stage == AutumnLake),
        MoonlitDojo => (),
        SanctuaryIsle | CrimsonAbyss => stone_terrace(s, cam, stage),
    }
}

// All heights in this front-facing view are relative to the actual fight
// plane. The lip and supports sit below it, so they can never hide a foot.
fn stone_terrace(s: &mut Surface, cam: Camera, stage: StageTheme) {
    if cam.step != 0 {
        deck::deck(s, cam, stage);
        return;
    }
    let hot = stage == CrimsonAbyss;
    let tints = if hot {
        [0x392132, 0x4c2c39, 0x462738, 0x3f2636, 0x51303c, 0x603341]
    } else {
        [0x998684, 0xaf9b91, 0xb5a699, 0x9a918f, 0xb6a297, 0xc8b5a2]
    };
    const ROW: [i32; 6] = [254, 260, 267, 275, 285, 295];
    for y in 254..326 {
        let d = y - 254;
        let row = ROW.partition_point(|&r| r <= y) - 1;
        let v = y - ROW[row];
        // The joints converge towards a vanishing point far above the frame.
        for x in -240i32..240 {
            let u = x * 188 / (188 + d.min(41)) + [11, 31, 7, 34, 12, 12][row];
            let tile = u.div_euclid(47);
            let id = hash(tile, row as i32);
            let w = u.rem_euclid(47);
            let n = hash((x + 250).div_euclid(5), y.div_euclid(2));
            let sun = (200 - (x + 84).abs()).max(0) as u32;
            let mut c;
            if row < 5 {
                let chip = (hash(tile * 37, y / 2) % 13 == 1) as i32;
                c = tints[id as usize % tints.len()];
                if n % 5 == 0 || n % 15 == 7 {
                    c = mix(c, if hot { 0x241829 } else { 0x584e62 }, 42);
                }
                // Shallow engraved cracks, with isolated, broken bevels.
                let gouge = (w - (id % 31) as i32 - 6 - v / 2 - (v % 3 == 0) as i32).abs();
                if gouge == 0 && id % 4 == 0 && v < 5 {
                    c = mix(c, if hot { 0xf36b30 } else { 0x473951 }, 141);
                }
                if v == 0 || w <= chip {
                    c = if hot { 0x210f21 } else { 0x534452 };
                    if hot && ((v == 0 && (w + (id % 9) as i32) < 16) || (w == 0 && id % 3 == 0)) {
                        c = if n % 3 == 1 { 0xffae49 } else { 0xd64f26 };
                    }
                } else if (v == 1 && (w > 3 || id % 3 != 0)) || w == chip + 1 {
                    c = mix(c, if hot { 0xf36128 } else { 0xffe2b8 }, 132);
                }
                let shade = (d * 2 + (x.abs() - 107).max(0) / 2) as u32;
                c = mix(c, if hot { 0x170e21 } else { 0x24283e }, shade);
                if hot {
                    let glow = (70 - (x - 93).abs() / 3).max(0);
                    c = mix(c, 0xf05222, (glow * (41 - d) / 41) as u32);
                } else {
                    c = mix(c, 0xffcf85, sun * (52 - d) as u32 / 125);
                    // Morning light enters from the upper left.
                    for post in [-205, 205] {
                        if (x - post - 2 * d).abs() <= 9 && d < 34 {
                            c = mix(c, 0x272742, 119);
                        }
                    }
                }
                if y == 255 {
                    c = if hot { 0xfc8236 } else { 0xffdfaa };
                }
            } else if hot {
                // Basalt columns stop short of the lava below the terrace.
                let m = (x + 247).div_euclid(23);
                let col = (x + 247).rem_euclid(23);
                let seed = hash(m, 73);
                let end = 7 + (seed % 17) as i32 + (11 - (col - 11).abs()) / 3;
                if v > end {
                    continue;
                }
                c = match col {
                    0 | 22 => 0x160f20,
                    1..=5 => 0x43212c,
                    6..=13 => 0x351a29,
                    _ => 0x221224,
                };
                if v == 0 {
                    c = 0x160c18;
                }
                if v + 3 >= end || (col == 1 && v > 4) {
                    c = mix(c, 0xf55b1b, if v == end { 176 } else { 74 });
                }
            } else {
                let xx = (x + 214).rem_euclid(81);
                let brace = (xx - 40).abs();
                c = match v {
                    0 => 0x413442,
                    1..=5 if w == 0 => 0x30293b,
                    1..=5 if w == 1 => 0xa38375,
                    1..=5 => [0x594857, 0x76606a, 0x6a555d][id as usize % 3],
                    6 => 0x271c32,
                    7 => 0xb4603b,
                    8..=10 => 0x752f2d,
                    11 => 0x431e2c,
                    12 => 0x291d2c,
                    13..=16 => {
                        if xx == 17 || xx == 63 {
                            0x956441
                        } else {
                            0x482433
                        }
                    }
                    _ => 0x1a172c,
                };
                // Vermilion corbels under the stone cap with brass stud heads.
                if v >= 8 && brace < (24 - (v - 8) * 2).max(7) {
                    c = match v {
                        8 | 13 | 17 => 0x321725,
                        9 | 14 => 0xdf8249,
                        10..=12 if (brace == 5 || brace == 12) && v == 11 => 0xffc464,
                        10..=12 => 0x9a3d2e,
                        _ if brace == 5 => 0x762e29,
                        _ => 0x4e2029,
                    };
                } else if v > 16 {
                    continue;
                }
            }
            s.put(x + 320, y, -(y - 294).max(0) as i16, c, 0);
        }
    }
    if !hot {
        for dx in [-205, 205] {
            lantern(s, 320 + dx, 257);
        }
    }
}

// Stone tōrō at either end of the terrace. The roof kicks up at the corners,
// leaving a central, unobstructed sightline to the mountain and the valley.
fn lantern(s: &mut Surface, x: i32, base: i32) {
    const STONE: [u32; 6] = [0x231d30, 0x383449, 0x524b59, 0x706977, 0x988786, 0xe4b886];
    for dy in -16i32..=16 {
        for u in -16i32..=16 {
            let k = (256 - dy * dy - u * u).max(0) as u32;
            if let Some(i) = index(x + u, base - 25 + dy) {
                let p = &mut s.pix[i];
                if p.height == VOID {
                    p.rgb = mix(p.rgb, 0xffad4a, k / 3);
                }
            }
        }
    }
    for h in 0..=47i32 {
        for u in -15i32..=15 {
            let d = u.abs();
            let radius = match h {
                0..=2 => 10,
                3..=4 => 8,
                5 => 6,
                6..=12 => 3,
                13 => 5,
                14 => 7,
                15..=18 => 10,
                19..=31 => 7,
                32..=33 => 10,
                34..=40 => 14,
                41..=42 => 4,
                43 => 2,
                44..=45 => 3,
                46 => 1,
                _ => 0,
            };
            if d > radius {
                continue;
            }
            let mut c = STONE[if d == radius {
                0
            } else if u <= -radius / 2 {
                4
            } else if u > radius / 3 {
                1
            } else {
                2
            }];
            if matches!(h, 2 | 4 | 17 | 42 | 45) && d < radius {
                c = STONE[if u < 1 { 5 } else { 3 }];
            }
            if (20..=30).contains(&h) && d <= 5 {
                c = if d == 5 || u == 0 || h == 20 || h == 30 {
                    0x5c3231
                } else if h == 21 || h == 29 {
                    0xf28434
                } else if h == 25 {
                    0xe89a44
                } else if d < 4 {
                    0xfff0a4
                } else {
                    0xffc354
                };
            }
            if (32..=40).contains(&h) {
                let edge = if d > 11 { 1 + (d - 12) / 2 } else { 0 };
                let top = 35 + ((12 - d).max(0)).pow(2) / 24 + edge;
                if h < 32 + edge || h > top || d > radius {
                    continue;
                }
                c = if h == 32 + edge {
                    STONE[0]
                } else if h == top {
                    STONE[if u < 0 { 5 } else { 3 }]
                } else if h == 33 + edge {
                    0xa24b30
                } else if d % 4 == 0 {
                    STONE[3]
                } else {
                    STONE[1]
                };
            }
            s.put(x + u, base - h, h as i16, c, 0);
        }
    }
}

// Integer-cell highlights on moving water and a small number of particles.
// Read the depth and pigment first so no glint can jump onto a rail or tree.
pub(super) fn animate(s: &mut Surface, stage: StageTheme, t: f32) {
    let tick = (t * 12.) as i32;
    let mut light = |x: i32, y: i32, tint: u32, k: u32, water: bool| {
        if !(0..VIEW_W as i32).contains(&x) || !(0..VIEW_H as i32).contains(&y) {
            return;
        }
        let p = &mut s.pix[(VIEW_Y + y as usize) * W + VIEW_X + x as usize];
        if p.height != VOID {
            return;
        }
        let [_, r, g, b] = p.rgb.to_be_bytes();
        if water && !(g > 144 && b > 138 && b > r && g > r) {
            return;
        }
        p.rgb = mix(p.rgb, tint, k);
    };
    match stage {
        EmeraldFalls => {
            for i in 0..42 {
                let seed = hash(i, 19);
                let (x0, y0, w, h, drift) = match i % 4 {
                    0 | 1 => (53, 43, 43, 137, 14),
                    2 => (415, 78, 26, 47, -6),
                    _ => (385, 129, 42, 51, -11),
                };
                let u = (tick * 3 + (seed % 137) as i32).rem_euclid(h);
                let x = x0 + (hash(i, 32) % w as u32) as i32 + u * drift / h;
                for j in 0..5 {
                    light(x, y0 + u + j, 0xeeffff, 120 - j as u32 * 16, true);
                }
            }
        }
        AutumnLake => {
            for i in 0..12 {
                let x = 240 + (hash(i, 66) % 39) as i32 - 19;
                let y = 166 + i * 3;
                let shine = (((t * 2.2 + i as f32 * 3.7).sin() + 1.) * 65.) as u32;
                for j in 0..(i % 5 + 2) {
                    light(x + j, y, 0xfff4b0, shine, false);
                }
            }
        }
        CrimsonAbyss => {
            for i in 0..17 {
                let rise = (tick + ((hash(i, 44) % 41) as i32)).rem_euclid(42);
                let x = 341 + (hash(i, 33) % 35) as i32 - 17 + rise / 4;
                light(x, 91 - rise, 0xffbe54, 220 - 5 * rise as u32, false);
            }
        }
        // The dojo and morning view are intentionally still.
        SanctuaryIsle | MoonlitDojo => {}
    }
}
