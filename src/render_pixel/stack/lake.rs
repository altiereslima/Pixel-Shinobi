//! The autumn background is compiled on the same grid as the live actors.
use super::*;
use super::scenery::{Canvas, Color};

pub(super) fn paint(s: &mut Surface) {
    const LAKE: &[u8; W * H * 3] = include_bytes!(concat!(env!("OUT_DIR"), "/lake.rgb"));
    for (p, c) in s.pix.iter_mut().zip(LAKE.chunks_exact(3)) {
        p.rgb = u32::from_be_bytes([0, c[0], c[1], c[2]]);
    }
}

type Leaves = [Color; 6];

pub(super) fn tuft(p: &mut Canvas, x: i32, y: i32, r: i32, c: Color, key: i32) {
    p.oval(x, y, r, r * 4 / 5, c);
    for j in 0..9 {
        let a = j as f32 * 0.698;
        let d = r * 3 / 4;
        let x = x + (d as f32 * a.cos()).round() as i32;
        let y = y + (d as f32 * a.sin() * 0.84).round() as i32;
        let w = (r * (3 + (hash(j, key) % 4) as i32) / 11).max(1);
        p.oval(x, y, w, w, c);
    }
}

pub(super) fn crown(p: &mut Canvas, x: i32, y: i32, r: i32, colors: Leaves, key: i32) {
    let side = if x < 320 { 1 } else { -1 };
    tuft(p, x, y, r, colors[1], key);
    tuft(p, x + side * r / 11, y - r / 7, r * 9 / 10, colors[2], key);
    for j in 0..(r * 2 + 7) {
        let h = hash(key, j);
        let u = (h % 169) as i32 - 84;
        let v = ((h >> 9) % 169) as i32 - 84;
        if u * u + v * v > 7600 {
            continue;
        }
        let sx = x + side * (u * r / 100);
        let sy = y + v * r / 100;
        let size = (r * (15 + ((h >> 18) % 15) as i32) / 100).max(2);
        let level =
            (2 + (u - 2 * v + ((h >> 22) % 30) as i32 + 65).div_euclid(96)).clamp(1, 4) as usize;
        tuft(p, sx, sy, size, colors[level], j);
        if r >= 10 {
            let w = (size * 3 / 5).max(1);
            tuft(
                p,
                sx + side * (size - w),
                sy - size / 2,
                w,
                colors[level + 1],
                j,
            );
        }
    }
}

#[cfg(test)]
pub(super) fn nearest(c: u32, ramp: &[u32]) -> u32 {
    let cost = |q: u32| {
        let d = |k: u32| (((c >> k) & 255) as i32 - ((q >> k) & 255) as i32).pow(2);
        2 * d(16) + 3 * d(8) + d(0)
    };
    *ramp.iter().min_by_key(|&&q| cost(q)).unwrap()
}

pub(super) const PLANKS: [u32; 11] = [
    0x211622, 0x37202b, 0x4e2930, 0x643336, 0x793d32, 0x8f4a35, 0xa65b39, 0xbf7346, 0xd89257,
    0xe6a865, 0xffcf84,
];

// Long, coherent wood grain pinned to the projected boards. Keep the depth
// test for the posts and the planks shared with the live stage.
pub(super) fn boards(s: &mut Surface, stage: StageTheme) {
    let palette = match stage {
        StageTheme::MoonlitDojo => [
            0x130f24, 0x22152d, 0x321a36, 0x44203d, 0x53273e, 0x633249, 0x754254, 0x935464,
            0xb5706f, 0xe58e77, 0xfcb683,
        ],
        StageTheme::EmeraldFalls => [
            0x102333, 0x1d3034, 0x323435, 0x493b32, 0x5d4935, 0x785835, 0x8f683b, 0xae8042,
            0xd59d50, 0xefbd68, 0xffda85,
        ],
        _ => PLANKS,
    };
    let rear = if stage == StageTheme::AutumnLake {
        260
    } else {
        252
    };
    for (i, px) in s.pix.iter_mut().enumerate() {
        if px.height == VOID {
            continue;
        }
        let y = (i / W) as i32;
        if px.height != 0 || !(rear..=292).contains(&y) {
            continue;
        }
        let x = (i % W) as i32 - 320;
        let u = if stage == StageTheme::AutumnLake {
            (x as f32 * (1. - (y as f32 - FLOOR) / PITCH * 0.00155)).round() as i32
        } else {
            x
        } + 9;
        let (n, w) = (u.div_euclid(18), u.rem_euclid(18));
        let seed = hash(n, 77);
        let light = if n.abs() < 5 {
            1
        } else if n.abs() > 11 {
            -1
        } else {
            0
        };
        let base = 6 + light + (seed % 3 == 1) as i32;
        let mut level = match w {
            0 => 0,
            1 => base - 3,
            2 => base + 1,
            17 => base - 2,
            _ => base,
        };
        for j in 0..4 {
            let a = hash(n, j);
            let begin = 253 + (a % 32) as i32;
            let t = y - begin;
            let pos = 4 + j * 3 + ((a >> 6) % 3) as i32 + ((t > 7 && t < 12) as i32);
            if t >= 0 && t < 7 + ((a >> 11) % 13) as i32 && w == pos {
                level = base
                    - if j % 3 == 0 {
                        -1
                    } else {
                        1 + (((a >> 20) % 2) as i32)
                    };
            }
        }
        if y == rear && w > 1 {
            level -= 2;
        }
        if (y == rear + 2 || y == 290) && (w == 4 || w == 14) {
            level = 2;
        }
        px.rgb = palette[level.max(0) as usize];
    }
    if stage == StageTheme::AutumnLake {
        sunset(s);
    }
}

// Silhouetted uprights in front of the water, golden cut ends and reflected
// sunlight across the grain. Compute these once with the stationary deck.
fn sunset(s: &mut Surface) {
    for y in 196..H as i32 {
        for x in -320i32..320 {
            let px = &mut s.pix[y as usize * W + (320 + x) as usize];
            let d = x.unsigned_abs();
            if px.height == VOID {
                // The underside of the bridge casts a cool shadow on the lake.
                if y >= 311 {
                    let shade = (145 - (y-311)*5).clamp(0,145) as u32;
                    px.rgb = mix(px.rgb,0x10172c,shade);
                }
                continue;
            }
            let post = if d.abs_diff(144) <= 9 || d.abs_diff(301) <= 9 {
                225
            } else if [-256, -111, 124, 254].iter().any(|q| (x-q).abs()<=7) && y <= 260 {
                202
            } else { 0 };
            let base = px.rgb;
            if post > 0 && y >= post-3 {
                let warm = (base >> 16) as u8;
                let c = match warm {
                    0..=40 => 0x181124,
                    41..=85 => 0x33192a,
                    86..=116 => 0x54202c,
                    117..=145 => 0x702d30,
                    146..=174 => 0x904136,
                    175..=200 => 0xc05b37,
                    _ => 0xffae53,
                };
                let level = if y < post+3 { 30 } else if y > 292 { 78 } else { 8 };
                px.rgb = mix(c,0x1d132c,level);
                if warm > 197 && y < post+2 {
                    px.rgb = if y <= post {0xffc369} else {0xd37842};
                }
                continue;
            }
            if px.height > 0 {
                // The wrap of the rope catches a narrow band of warm light.
                px.rgb = match base >> 16 {
                    0..=46 => 0x171125,
                    47..=96 => 0x43232a,
                    97..=174 => 0x9f4c30,
                    _ => 0xf49b50,
                };
            } else if y <= 292 {
                let mut c = mix(base, 0x31152b, 13 + ((y-260).max(0) as u32*2) + d/8);
                let glow = 85 * 1650 / (1650 + d*d);
                if base != PLANKS[0] {
                    c = mix(c, 0xffb34d, glow);
                    if y == 261 || (y == 262 && d < 27) {
                        c = mix(c, 0xffca69, 64 + glow);
                    }
                }
                // Shadows fan away from the sunset along the rear supports.
                let dy = y - 259;
                for u in [-256,-111,124,254] {
                    let t = (x-u-u*dy/124).abs();
                    if t < 8 {
                        c = mix(c,0x241327,if t < 6 {133} else {62});
                    }
                }
                px.rgb = c;
            } else {
                px.rgb = mix(base,0x1b1127,if y > 302 { 115 } else { 78 });
            }
        }
    }
    // A few fallen maple leaves sit on the boards in the side aisles.
    for (x,y) in [(5,282),(12,279),(32,287),(41,270),(74,280),(114,266),
                  (198,288),(413,281),(457,269),(508,283),(535,281),(588,266),
                  (602,281),(633,286)] {
        let seed = hash(x, y);
        let flip = if seed & 1 == 0 {1} else {-1};
        let (lit,red) = if seed & 4 == 0 {(0xffac38,0xe54b1b)} else {(0xff5d18,0xc72617)};
        for (dy, start, end, c) in [(1,-3,3,0x622029),(0,-2,2,red),
                                     (-1,-3,-1,lit),(-1,0,1,red),(-2,0,0,lit),
                                     (-1,2,3,lit),(1,-4,-3,0x9d301c)] {
            for dx in start..=end {
                let px=&mut s.pix[index(x+dx*flip,y+dy).unwrap()];
                if px.height == 0 { px.rgb=c; }
            }
        }
    }
}
