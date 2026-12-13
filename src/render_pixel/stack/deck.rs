//! The deck is a broad top slice over a stack of narrow fascia slices.
//! Sample the rotated slice backwards so plank seams never open into holes.
use super::*;

const OAK: [u32; 8] = [
    0x241621, 0x482432, 0x67353a, 0x864537, 0xa4583c, 0xc57747, 0xe09a5f, 0xffcc83,
];
const ROPE: [u32; 8] = [
    0x1e1421, 0x382432, 0x533337, 0x794838, 0x9a6342, 0xc78a58, 0xe6af73, 0xffda8d,
];

fn plank(x: i32, z: i32) -> u32 {
    let x = x + 9;
    let n = x.div_euclid(18);
    let u = x.rem_euclid(18);
    let v = z + 55;
    let seed = hash(n, 34);
    let split = hash(x, v / 9) % 23;
    let grain = hash(
        x + ((v as f32 * 0.09 + n as f32).sin() * 1.3) as i32,
        (v + (seed % 17) as i32) / 21,
    );
    let mut k = 4 + (seed % 2) as usize;
    if u <= 1 {
        k = if u == 0 { 0 } else { 2 }
    } else if u == 2 || v == 0 {
        k = 6
    } else if u == 17 || v > 108 {
        k = 3
    } else if (u == 5 || u == 14) && (v == 7 || v == 103) {
        k = 1
    } else if split == 0 || grain % 11 == 1 {
        k -= 2
    } else if grain % 4 == 0 || split == 2 {
        k -= 1
    } else if split == 6 {
        k += 1
    }
    let c = OAK[k];
    let edge = (x.abs() as u32 / 2).min(96);
    mix(c, 0x351c35, edge + ((v + 16).max(0) as u32 / 3))
}

pub(super) fn deck(s: &mut Surface, cam: Camera, stage: StageTheme) {
    for y in 202..H as i32 {
        for x in 0..W as i32 {
            let sx = x as f32 - W as f32 * 0.5;
            let d = (y as f32 - FLOOR) / PITCH;
            let z = d * cam.cos + sx * cam.sin;
            let u = sx * cam.cos - d * cam.sin;
            if z <= 55.
                && z >= if stage == StageTheme::AutumnLake {
                    -34.
                } else {
                    -55.
                }
            {
                let (a, b) = (u.round() as i32, z.round() as i32);
                let col = match stage {
                    StageTheme::CrimsonAbyss | StageTheme::SanctuaryIsle => stone(a, b, stage),
                    StageTheme::MoonlitDojo => mix(plank(a, b), 0x282559, 135),
                    StageTheme::EmeraldFalls => mix(plank(a, b), 0x11433e, 77),
                    StageTheme::AutumnLake => plank((u * (1. - z * 0.00155)).round() as i32, b),
                };
                s.put(x, y, 0, col, 0);
            } else if z > 55. {
                let h = ((55. - z) * PITCH / cam.cos).round() as i16;
                let u = ((sx - 55. * cam.sin) / cam.cos
                    * if stage == StageTheme::AutumnLake {
                        0.915
                    } else {
                        1.
                    })
                .round() as i32;
                let end = (u + 9).rem_euclid(18);
                let seam = hash(u, h as i32 / 4) % 5;
                let c = match h {
                    -1..=0 => OAK[2],
                    -7..=-2 if end > 1 => OAK[if end == 2 { 5 } else { 2 + seam as usize / 2 }],
                    -9..=-2 => INK,
                    -10 => OAK[3],
                    -16..=-11 => {
                        OAK[if hash(u / 16, h as i32) % 6 == 0 {
                            2
                        } else {
                            1
                        }]
                    }
                    -18..=-17 => INK,
                    _ => continue,
                };
                let c = match stage {
                    StageTheme::SanctuaryIsle => mix(c, 0x464960, 150),
                    StageTheme::MoonlitDojo => mix(c, 0x181541, 140),
                    StageTheme::CrimsonAbyss => mix(c, 0x210e23, 160),
                    _ => c,
                };
                s.put(x, y, h, c, 0);
            }
        }
    }
}

// A post is a sequence of top-down disks, with a flared cap, a rope winding and
// longitudinal wood fibres. Sample width analytically at each projected depth.
pub(super) fn pillar(s: &mut Surface, cam: Camera, x: f32, z: f32, bottom: i32, top: i32, r: f32) {
    let q = cam.rotate(Vec3::new(x, 0., z));
    for h in bottom..=top {
        let band = top - h;
        let rope = (9..=15).contains(&band);
        let radius = r + if rope || band < 2 { 1.3 } else { 0. };
        let sy = FLOOR - h as f32 + PITCH * q.z;
        for y in (sy - radius * PITCH).ceil() as i32..=(sy + radius * PITCH).floor() as i32 {
            let d = (y as f32 - sy) / PITCH;
            let span = (radius * radius - d * d).max(0.).sqrt();
            for ix in (q.x - span).ceil() as i32..=(q.x + span).floor() as i32 {
                let dx = ix as f32 - q.x;
                let u = dx / radius;
                let wood = hash(ix, h.div_euclid(11));
                let bright = if x > 0. { -u } else { u };
                let idx = if band == 0 {
                    let ring = (dx * dx + d * d).sqrt();
                    if ring > radius - 1. {
                        0
                    } else if ring > radius - 2. || (ring - 2.).abs() < 0.6 {
                        4
                    } else {
                        6
                    }
                } else if u.abs() > 0.87 || matches!(band, 2 | 9 | 15) {
                    0
                } else if rope {
                    if (ix + h).rem_euclid(4) == 0 {
                        2
                    } else if band == 10 {
                        6
                    } else {
                        3 + (bright * 1.5 + 1.5) as usize
                    }
                } else if band == 16 || band == 3 {
                    1
                } else {
                    1 + (bright * 2.2 + 2.4) as usize + (wood % 6 == 0) as usize
                };
                let c = if rope { ROPE[idx] } else { OAK[idx] };
                s.put(ix, y, h as i16, c, 0);
            }
        }
    }
}

pub(super) fn cord(s: &mut Surface, cam: Camera, x1: i32, x2: i32, z: f32, h: f32) {
    // The left half is built outward, from the nearer post to the more
    // negative coordinate. Preserve the same winding and sag on either half.
    let (x1, x2) = (x1.min(x2), x1.max(x2));
    if x1 == x2 {
        return;
    }
    for u in x1 * 2..=x2 * 2 {
        let x = u as f32 * 0.5;
        let f = (x - x1 as f32) / (x2 - x1) as f32;
        let lift = h - 29. * f * (1. - f);
        let (sx, sy) = cam.project(Vec3::new(x, lift, z));
        for i in -1..=1 {
            let tone = match i {
                -1 => {
                    if u.rem_euclid(7) < 3 {
                        6
                    } else {
                        4
                    }
                }
                0 => 2,
                _ => 0,
            };
            s.put(
                sx.round() as i32,
                sy.round() as i32 + i,
                lift.round() as i16 - i as i16,
                ROPE[tone],
                0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cord_does_not_depend_on_endpoint_order() {
        let mut s = Surface::new();
        let cam = Camera::new(0., 3.05);
        cord(&mut s, cam, -144, -301, 56., 54.);
        let first = s.pix.clone();
        assert!(first.iter().filter(|p| p.height > 0).count() >= 157 * 3);
        s.pix.fill(EMPTY);
        cord(&mut s, cam, -301, -144, 56., 54.);
        for (a,b) in first.iter().zip(&s.pix) {
            assert_eq!((a.rgb, a.height), (b.rgb, b.height));
        }
    }
    #[test]
    fn bridge_has_no_pinholes() {
        let mut s = Surface::new();
        for degrees in [-14., -4., 0., 5., 14.] {
            let cam = Camera::new(degrees, 2.3);
            s.pix.fill(EMPTY);
            build(&mut s, cam, StageTheme::AutumnLake);
            for x in -210..210 {
                for z in -32..42 {
                    let (u, v) = cam.project(Vec3::new(x as f32, 0., z as f32));
                    assert_ne!(
                        s.pix[index(u.round() as i32, v.round() as i32).unwrap()].height,
                        VOID
                    );
                }
            }
        }
    }
}

fn stone(x: i32, z: i32, stage: StageTheme) -> u32 {
    let lava = stage == StageTheme::CrimsonAbyss;
    let pal = if lava {
        [0x231224, 0x401827, 0x582637, 0x773137, 0xcd4d2f, 0xffb041]
    } else {
        [0x31243b, 0x514456, 0x736574, 0x9e8990, 0xc4a99f, 0xf7d6b8]
    };
    let row = (z + 55).div_euclid(22);
    let u = x + row * 25;
    let tile = u.div_euclid(51);
    let seam = u.rem_euclid(51);
    let v = (z + 55).rem_euclid(22);
    let p = hash(tile, row);
    let g = hash(x / 3, z / 2);
    let chipped = (g % 19 == 0) as i32;
    let level = if v <= chipped || seam <= chipped || z.abs() == 55 {
        0
    } else if seam == 1 || v == 1 {
        4
    } else if v == 21 || seam == 50 {
        1
    } else if g % 25 == 1 {
        2
    } else if lava && (seam + v * 2 + chipped * 2 + (p % 29) as i32) % 53 == 0 && p % 4 == 0 {
        5
    } else {
        2 + (p % 2) as usize
    };
    pal[level]
}

// Inverse mapping of a single architectural slice. Top and sides use
// different parts of the ramp, including narrow highlights on cut stone.
fn slab(
    s: &mut Surface,
    cam: Camera,
    center: Vec3,
    half: f32,
    depth: f32,
    height: i32,
    ramp: [u32; 5],
) {
    let q = cam.rotate(center);
    let radius = half * cam.cos + depth * cam.sin.abs();
    let reach = (half * cam.sin.abs() + depth * cam.cos) * PITCH;
    for h in 0..height {
        let sy = FLOOR - q.y - h as f32 + PITCH * q.z;
        for y in (sy - reach).floor() as i32..=(sy + reach).ceil() as i32 {
            let d = (y as f32 - sy) / PITCH;
            for x in (q.x - radius).floor() as i32..=(q.x + radius).ceil() as i32 {
                let u = x as f32 - q.x;
                let a = u * cam.cos - d * cam.sin;
                let b = u * cam.sin + d * cam.cos;
                if a.abs() > half || b.abs() > depth {
                    continue;
                }
                let k = if h == height - 1 {
                    if a.abs() > half - 1. || b.abs() > depth - 1. {
                        3
                    } else {
                        4
                    }
                } else if h == 0 || a.abs() > half - 1. {
                    0
                } else if a.abs() > half - 3. {
                    1
                } else if h == height - 2 {
                    3
                } else {
                    2
                };
                s.put(x, y, center.y as i16 + h as i16, ramp[k], 0);
            }
        }
    }
}

const VERMILION: [u32; 5] = [0x210f23, 0x581426, 0xa72b25, 0xe04c30, 0xff9151];
const SLATE: [u32; 5] = [0x100f23, 0x212038, 0x35324d, 0x5c5977, 0x90849b];
const GOLD: [u32; 5] = [0x421e2a, 0x934126, 0xff8c32, 0xffc355, 0xffed92];

fn lantern(s: &mut Surface, cam: Camera, x: f32, z: f32, base: f32) {
    let mut part = |h, w, d, n, p| slab(s, cam, Vec3::new(x, base + h, z), w, d, n, p);
    part(0., 10., 10., 5, SLATE);
    part(5., 4., 5., 14, SLATE);
    part(19., 10., 9., 5, SLATE);
    part(24., 8., 7., 16, GOLD);
    for h in [25., 31., 37.] {
        part(h, 8.5, 8., 1, VERMILION);
    }
    for i in 0..6 {
        part(
            40. + i as f32 * 2.,
            14. - i as f32 * 2.,
            12. - i as f32 * 1.6,
            2,
            SLATE,
        );
    }
    part(52., 2., 3., 3, GOLD);
    for dx in [-7., 0., 7.] {
        slab(
            s,
            cam,
            Vec3::new(x + dx, base + 24., z + 7.),
            1.,
            1.8,
            16,
            SLATE,
        );
    }
}

fn gate(s: &mut Surface, cam: Camera, x: f32) {
    for dx in [-39., 39.] {
        for (h, r, n, col) in [
            (0., 10., 15, SLATE),
            (15., 6., 76, VERMILION),
            (91., 9., 4, SLATE),
        ] {
            slab(s, cam, Vec3::new(x + dx, h, -51.), r, r, n, col);
        }
    }
    for (h, w, n, col) in [
        (72., 54., 7, VERMILION),
        (79., 5., 12, SLATE),
        (90., 60., 7, VERMILION),
        (97., 65., 6, SLATE),
    ] {
        slab(s, cam, Vec3::new(x, h, -51.), w, 6., n, col);
    }
    for sign in [-1., 1.] {
        for j in 0..5 {
            slab(
                s,
                cam,
                Vec3::new(x + sign * (56. + j as f32 * 3.), 98. + j as f32, -51.),
                2.,
                6.,
                6,
                SLATE,
            );
        }
    }
}

fn basalt(s: &mut Surface, cam: Camera, x: f32, z: f32, high: i32) {
    let q = cam.rotate(Vec3::new(x, 0., z));
    for h in -120..high {
        let r = 13. + (high - h) as f32 * 0.07;
        let sy = (FLOOR + q.z * PITCH) as i32 - h;
        for d in -5..=5 {
            let half = (r - (d as f32).abs() * 0.89) as i32;
            let drift = h.max(0) / 7;
            for u in -half..=half {
                let peak = high - ((u + 4).abs() / 3) + (d + 1) / 3;
                if h > peak {
                    continue;
                }
                let c = if u.abs() == half {
                    0x171024
                } else if h >= peak - 1 {
                    0xb84b39
                } else if h > peak - 4 {
                    0x79333c
                } else if u < -6 {
                    0x4d2338
                } else if u > 3 {
                    0x1b1226
                } else {
                    0x32182d
                };
                s.put(q.x as i32 + u + drift, sy + d, h as i16, c, 0);
            }
        }
    }
}

pub(super) fn build(s: &mut Surface, cam: Camera, stage: StageTheme) {
    use StageTheme::*;
    deck(s, cam, stage);
    match stage {
        AutumnLake => {
            let rear = [-410, -256, -111, 124, 254, 410];
            for pair in rear.windows(2) {
                cord(s, cam, pair[0], pair[1], -33., 44.);
            }
            for x in rear {
                pillar(s, cam, x as f32, -33., 0, 57, 6.);
            }
            for sign in [-1, 1] {
                for x in [144, 301, 458] {
                    pillar(s, cam, (sign * x) as f32, 56., -130, 68, 8.);
                }
                for x in [144, 301] {
                    cord(s, cam, x * sign, (x + 157) * sign, 56., 54.);
                }
            }
        }
        SanctuaryIsle => {
            gate(s, cam, -267.);
            for sign in [-1., 1.] {
                lantern(s, cam, sign * 131., -46., 0.);
                slab(
                    s,
                    cam,
                    Vec3::new(sign * 263., -128., 44.),
                    17.,
                    14.,
                    132,
                    SLATE,
                );
                lantern(s, cam, sign * 263., 44., 3.);
            }
        }
        MoonlitDojo => {
            for h in [11., 29.] {
                slab(s, cam, Vec3::new(0., h, -50.), 365., 4., 5, VERMILION);
            }
            for i in -3..=3 {
                let x = i as f32 * 96.;
                slab(s, cam, Vec3::new(x, 0., -50.), 5., 5., 37, VERMILION);
                slab(s, cam, Vec3::new(x, 37., -50.), 6., 6., 4, GOLD);
            }
            for sign in [-1., 1.] {
                for x in [158., 284.] {
                    slab(
                        s,
                        cam,
                        Vec3::new(sign * x, -129., 43.),
                        10.,
                        10.,
                        129,
                        VERMILION,
                    );
                }
                lantern(s, cam, sign * 284., 44., 0.);
                slab(s,cam,Vec3::new(sign*144.,0.,-50.),5.,5.,35,VERMILION);
                lantern(s, cam, sign * 144., -50., 35.);
            }
        }
        EmeraldFalls => {
            for i in -3..=3 {
                pillar(s, cam, i as f32 * 106., -50., 0, 36, 5.);
                if i < 3 {
                    cord(s, cam, 106 * i, 106 * (i + 1), -50., 24.);
                }
            }
            for sign in [-1., 1.] {
                for x in [143., 280.] {
                    pillar(s, cam, sign * x, 51., -125, 11, 8.);
                }
                for j in 0..3 {
                    let x = sign * (283. + j as f32 * 14.);
                    let h = 65 + j * 24;
                    let bamboo = [0x112632, 0x214538, 0x386342, 0x69974d, 0xb2c757];
                    slab(s, cam, Vec3::new(x, 0., -44.), 4., 4., h, bamboo);
                    for y in (9..h).step_by(20) {
                        slab(s, cam, Vec3::new(x, y as f32, -44.), 5., 5., 3, bamboo);
                    }
                }
            }
        }
        CrimsonAbyss => {
            for sign in [-1., 1.] {
                for j in 0..6 {
                    basalt(
                        s,
                        cam,
                        sign * (205. + j as f32 * 22.),
                        -46.,
                        16 + (hash(j, 13) % 55) as i32,
                    );
                }
                for j in 0..4 {
                    basalt(s, cam, sign * (247. + j as f32 * 21.), 55., 10 + j * 6);
                }
            }
            for i in -6..=6 {
                basalt(s, cam, i as f32 * 55., 30., -15);
            }
        }
    }
}
