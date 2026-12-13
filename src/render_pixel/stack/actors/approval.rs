//! A still pose study. The live skeleton and match logic are not changed by this test.
use super::*;
mod grid;

fn path(brush: &mut Brush, points: &[(f32, f32)], z: f32, r: f32, pal: Ramp) {
    for pair in points.windows(2) {
        let v = |p: (f32, f32)| Vec3::new(p.0, p.1 + z * PITCH, z);
        brush.tube(v(pair[0]), v(pair[1]), r, pal);
    }
}

fn face(brush: &mut Brush, center: Vec3, r: f32, dir: f32, pal: Ramp, band: Ramp) {
    let x = center.x;
    let h = center.y;
    // Short ribbons, with a common folded knot placed at the rear of the mask.
    let at = |a: f32, b: f32| (x - dir * a, h + b);
    path(
        brush,
        &[at(11., 3.), at(17., 6.), at(22., 7.), at(28., 12.)],
        -4.,
        1.55,
        band,
    );
    path(
        brush,
        &[
            at(14., 4.),
            at(18., 0.),
            at(21., -2.),
            at(25., -2.),
            at(28., -1.),
        ],
        -4.,
        1.42,
        band,
    );
    path(brush, &[at(14., 4.), at(15., 4.)], -1., 2.25, band);
    brush.id += 1;
    brush.tube(center, center, r, pal);
    let (sx, sy) = brush.cam.project(center);
    for y in -16..=16 {
        for i in -16..=16 {
            let px = sx.round() as i32 + (i as f32 * dir) as i32;
            let py = sy.round() as i32 + y;
            let Some(idx) = index(px, py) else { continue };
            let p = &mut brush.s.pix[idx];
            if p.id != brush.id {
                continue;
            }
            let d = (i * i + y * y) as f32;
            let line = -2 - ((i - 4) * (i - 4) / 62);
            p.rgb = if d > 182. {
                pal[0]
            } else if y > 9 || i < -10 {
                pal[1]
            } else if y > 6 || i < -7 {
                pal[2]
            } else if y < -10 && i > -6 && i < 6 {
                mix(pal[3], pal[4], 70)
            } else {
                pal[3]
            };
            if y == line - 1 || y == line + 6 {
                p.rgb = INK;
            } else if (line..line + 6).contains(&y) {
                p.rgb = if y == line {
                    band[3]
                } else if i < -7 || y == line + 5 {
                    band[1]
                } else {
                    band[3]
                };
            }
            // Drawing the eyes into the visible mask keeps the outer brow corners sharp.
            let v = y + 2;
            let u = if i < 5 { i + 6 } else { 13 - i };
            if (0..=7).contains(&v) && (0..=8).contains(&u) {
                let mask = [
                    0b110000000,
                    0b111100000,
                    0b111111000,
                    0b011111110,
                    0b011111111,
                    0b001111111,
                    0b001111111,
                    0b000111110,
                ];
                let iris = [
                    0b000000000,
                    0b000000000,
                    0b001100000,
                    0b001110000,
                    0b001111100,
                    0b000111110,
                    0b000011100,
                    0b000000000,
                ];
                let bit = 1 << (8 - u);
                if mask[v as usize] & bit != 0 {
                    p.rgb = INK;
                }
                if iris[v as usize] & bit != 0 {
                    p.rgb = if v == 6 { 0xc6eaff } else { 0xfffef5 };
                }
            }
        }
    }
}

fn study(s: &mut Surface, cam: Camera, face: fn(&mut Brush, Vec3, f32, f32, Ramp, Ramp)) {
    let ground = |x: f32, z: f32| cam.project(Vec3::new(x, 0., z));
    for (x, z) in [(-40., 1.), (69., -1.)] {
        for k in 0..9 {
            streak(
                s,
                ground(x - 21. + k as f32 * 2., z + k as f32 * 3.),
                ground(x + 19. - k as f32, z + k as f32 * 3.),
                2.5,
                0x211320,
                69,
                true,
            );
        }
    }
    let mut b = Brush { s, cam, id: 1 };
    let sword = ((-64., 63.), (-108., 106.));
    let pos = |p: (f32, f32)| cam.project(Vec3::new(p.0, p.1, 0.));
    let (a, z) = (pos(sword.0), pos(sword.1));
    streak(b.s, a, z, 12., 0x0498ef, 123, false);
    streak(b.s, a, z, 7., 0x32f6ff, 212, false);
    for j in 0..24 {
        let f = j as f32 / 23.;
        let p = (a.0 + (z.0 - a.0) * f, a.1 + (z.1 - a.1) * f);
        let h = 5. + (hash(j, 37) % 7) as f32 + if j == 14 || j == 23 { 11. } else { 0. };
        streak(b.s, p, (p.0 - 1., p.1 - h), 3.1, 0x10aaff, 165, false);
        streak(b.s, p, (p.0 + 1., p.1 - h * 0.7), 1.7, 0x6cffff, 202, false);
    }
    for &(x, y) in &[(-101., 109.), (-88., 101.), (-76., 86.), (-114., 97.)] {
        let (u, v) = pos((x, y));
        b.s.put(u as i32, v as i32, 0, 0xe2ffff, 0);
    }
    // Blue fighter. Far leg, near leg, torso and two hands gripping the hilt.
    path(
        &mut b,
        &[
            (-41., 36.),
            (-49., 20.),
            (-58., 11.),
            (-68., 2.),
            (-65., 2.),
        ],
        -3.,
        2.53,
        BLUE,
    );
    b.id = 2;
    path(
        &mut b,
        &[
            (-41., 36.),
            (-32., 30.),
            (-24., 23.),
            (-23., 5.),
            (-21., 2.),
            (-17., 2.),
        ],
        2.,
        2.55,
        BLUE,
    );
    path(
        &mut b,
        &[(-41., 35.), (-39., 46.), (-35., 56.), (-29., 64.)],
        0.,
        2.7,
        BLUE,
    );
    b.id = 3;
    path(
        &mut b,
        &[(-33., 58.), (-44., 55.), (-52., 54.), (-60., 58.)],
        -13.,
        1.96,
        [0x051748, 0x073694, 0x073b94, 0x0954b2, 0x136ace],
    );
    b.id = 4;
    path(&mut b, &[(-51., 45.), (-65., 63.)], 4., 1.85, STEEL);
    path(
        &mut b,
        &[sword.0, sword.1],
        5.,
        2.12,
        [0x1579bf, 0x70efff, 0xceffff, 0xffffff, 0xb9faff],
    );
    path(&mut b, &[(-69., 58.), (-60., 68.)], 7., 1.32, STEEL);
    b.id = 5;
    path(
        &mut b,
        &[
            (-30., 61.),
            (-34., 55.),
            (-44., 50.),
            (-54., 49.),
            (-60., 57.),
        ],
        13.,
        2.14,
        BLUE,
    );
    path(&mut b, &[(-60., 57.), (-61., 57.)], 19., 2.88, BLUE);
    b.id = 6;
    face(&mut b, Vec3::new(-30., 76., 0.), 13.65, 1., BLUE, INDIGO);

    // Orange fighter, braced front knee, back foot extended and hands apart.
    b.id = 11;
    path(
        &mut b,
        &[(67., 35.), (78., 19.), (89., 8.), (96., 2.), (93., 2.)],
        -3.,
        2.55,
        ORANGE,
    );
    b.id = 12;
    path(
        &mut b,
        &[(67., 35.), (51., 23.), (50., 4.), (47., 2.), (44., 2.)],
        3.,
        2.55,
        ORANGE,
    );
    path(
        &mut b,
        &[(67., 35.), (66., 45.), (63., 57.), (56., 65.)],
        0.,
        2.6,
        ORANGE,
    );
    b.id = 13;
    path(
        &mut b,
        &[(61., 57.), (74., 53.), (83., 54.), (83., 68.), (81., 73.)],
        -4.,
        2.24,
        ORANGE,
    );
    b.id = 14;
    path(
        &mut b,
        &[(60., 60.), (53., 54.), (46., 46.)],
        -4.,
        2.08,
        ORANGE,
    );
    b.id = 15;
    path(
        &mut b,
        &[(17., 24.), (114., 92.)],
        19.,
        1.49,
        [0x341724, 0x612d2c, 0x8c432a, 0xb2663f, 0xeaac71],
    );
    b.id = 16;
    path(&mut b, &[(46., 46.), (45., 46.)], 34., 2.93, ORANGE);
    path(&mut b, &[(82., 71.), (81., 70.)], 34., 2.76, ORANGE);
    b.id = 17;
    face(&mut b, Vec3::new(56., 75., 5.), 13.65, -1., ORANGE, RUST);
    b.s.edge_pass();
    // Small ochre puffs break up the contact edge, with a few hot sparks.
    for j in 0..18 {
        let u = 95. + (hash(j, 33) % 29) as f32;
        let h = (hash(j, 61) % 8) as f32 + (u - 92.) * 0.19;
        let (x, y) = pos((u, h));
        let r = 1 + (hash(j, 444) % 4) as i32;
        for i in -r..=r {
            for k in -r..=r {
                if i * i + k * k > r * r {
                    continue;
                }
                if let Some(n) = index(x as i32 + i, y as i32 + k) {
                    let p = &mut b.s.pix[n];
                    if p.id == 0 && p.height < 10 && p.rgb != INK {
                        p.rgb = mix(p.rgb, if k < 0 { 0xeec48c } else { 0xb58b63 }, 194);
                    }
                }
            }
        }
    }
    for j in 0..26 {
        let (x, y) = pos((
            if j % 2 == 0 {
                40. - (hash(j, 1) % 9) as f32
            } else {
                94. + (hash(j, 1) % 23) as f32
            },
            (hash(j, 47) % 23) as f32,
        ));
        if let Some(k) = index(x as i32, y as i32) {
            b.s.pix[k].rgb = 0xffcf64;
            b.s.pix[k - W - 1].rgb = 0xff9231;
        }
    }
}

#[test]
fn render_approval() {
    let mut s = Surface::new();
    let cam = Camera::new(0., 3.05);
    let stage = StageTheme::AutumnLake;
    static_stage(&mut s, cam, stage);
    study(&mut s, cam, face);
    assert!(s.touched.len() > 1500);
    if let Ok(dir) = std::env::var("TMNP_PREVIEW") {
        for (name, x0, y0, w, h, k) in [
            ("duelo", 0, 76, 640, 215, 2),
            ("detalhe", 180, 136, 280, 157, 4),
            ("lago", 0, 0, 640, 360, 2),
        ] {
            export(&s, &dir, name, (x0, y0, w, h), k);
        }
    }
}

fn export(s: &Surface, dir: &str, name: &str, crop: (usize, usize, usize, usize), k: usize) {
    let (x0, y0, w, h) = crop;
    assert!(k > 0 && x0 + w <= W && y0 + h <= H);
    let mut img = Image::gen_image_color((w * k) as u16, (h * k) as u16, BLACK);
    for (i, px) in img.bytes.chunks_exact_mut(4).enumerate() {
        let x = x0 + (i % (w * k)) / k;
        let y = y0 + h - 1 - i / (w * k * k);
        let c = s.pix[y * W + x].rgb;
        px.copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
    }
    img.export_png(&format!("{dir}/{name}.png"));
}
