use super::*;
pub(super) const DROPS: [(i32, i32, i32); 4] =
    [(48, 61, 32), (134, 110, 16), (163, 171, 9), (555, 85, 36)];
const GREEN: [u32; 6] = [0x092735, 0x0b3e3b, 0x0b5944, 0x197345, 0x6a9c37, 0xc7cf43];
pub(super) fn paint(p: &mut Canvas) {
    p.sky(
        128,
        &[
            0x087882, 0x148f96, 0x2da9a5, 0x55bcb0, 0x87cdb8, 0xbbdabb, 0xffdda1, 0xffe7b4,
        ],
    );
    p.clouds(478, 88, 247, 39, [0xfff3be, 0xffd396, 0xf6b883], 91);
    p.clouds(180, 80, 216, 31, [0xfff3c6, 0xffdeaa, 0x9bc7bd], 44);
    p.disc(493, 107, &[(28, 0xffdf9b), (20, 0xfff5c7)]);
    p.hills(138, 44, 23, 0x71b1a5);
    p.hills(162, 39, 57, 0x47958a);
    p.hills(198, 55, 82, 0x307979);
    // Bands of mist between overlapping spurs.
    for (x, y, c) in [
        (457, 105, 0x7bb8a5),
        (477, 110, 0x8fc1ae),
        (508, 116, 0x6bb29c),
    ] {
        p.poly(&[(x, y), (x + 7, y), (x - 73, 171), (x - 100, 175)], c);
    }
    p.bank(172, 20, [0xd3ead1, 0x9ad2be, 0x73b9aa], 79);
    p.hills(248, 49, 29, 0x4d9f91);
    // A broad stone arch with a cut-out looking back into the valley.
    // Eroded stone overpass, broken cliffs and overhanging vines.
    let arch = [0x155951, 0x1c655b, 0x22745e, 0x308755, 0x5d9855, 0x94b55a];
    for v in 0..126 {
        let y = 111 + v;
        let q = ((v - 49) as f32 / 52.).min(0.);
        let r = (89. * (1. - q * q).sqrt()) as i32 - (hash(v / 7, 13) % 4) as i32;
        let k = ((v - 64) as f32 / 34.).clamp(-1., 0.);
        let hole = (47. * (1. - k * k).sqrt()) as i32 + (hash(v / 5, 43) % 3) as i32;
        for x in -r..=r {
            let n = (hash(x / 5, 10) % 8) as i32;
            let margin = if v > 27 {
                hole - n / 2 + (v - 64).max(0) / 6
            } else {
                0
            };
            if x.abs() < margin {
                continue;
            }
            let col = if x.abs() < margin + 8 && v > 26 {
                0x1d6963
            } else if x > 40 && n > 3 {
                0x459481
            } else if v + n > 64 {
                0x489a87
            } else if n < 3 {
                0x29796c
            } else {
                0x307f70
            };
            p.line(y, 262 + x + v / 7, 262 + x + v / 7, col);
        }
    }
    for i in -11i32..=11 {
        let x = 262 + 7 * i;
        let y = 116 + (i * i) / 4 + (hash(i, 4) % 8) as i32;
        let r = 6 + (hash(i, 5) % 9) as i32;
        lake::crown(p, x, y, r, arch, i);
        p.stroke((x, y), (x - 2, y + r * 2), 0, 0x287957);
        if i.abs() > 6 {
            lake::crown(p, x + 7, y + 19, r - 1, arch, i + 9);
        }
    }
    for (x, y, r) in [
        (196, 151, 20),
        (203, 182, 20),
        (327, 166, 10),
        (358, 162, 18),
        (361, 178, 21),
        (371, 193, 18),
        (249, 111, 9),
    ] {
        lake::crown(p, x, y, r, arch, x);
    }
    p.bank(217, 24, [0xabdfc4, 0x80cfbb, 0x66b7ab], 41);
    for (x, y, w) in [
        (0, 44, 101),
        (95, 102, 66),
        (131, 166, 61),
        (523, 80, 124),
        (486, 136, 62),
        (423, 191, 87),
        (175, 200, 61),
    ] {
        for i in 0i32..w {
            let top = y + ((i - w / 2).abs() / 4) + (hash(i / 5, x) % 6) as i32;
            let tone = (hash(i / 5, x + 1) % 4) as usize;
            p.stroke(
                (x + i, top),
                (x + i, 235),
                0,
                [0x0d4444, 0x125354, 0x196260, 0x317065][tone],
            );
        }
        for j in 0..w / 4 {
            let u = (hash(x, j) % w as u32) as i32;
            let v = y + 16 + (hash(y, j) % 78) as i32;
            let h = 10 + (hash(j, 50) % 42) as i32;
            let c = [0x0b393c, 0x266a5c, 0x145453, 0x40836a][(j % 4) as usize];
            p.poly(
                &[
                    (x + u, v),
                    (x + u + 3, v + 6),
                    (x + u + 2, v + h),
                    (x + u - 3, v + h + 7),
                ],
                c,
            );
        }
        for j in 0..=w / 9 {
            let xx = x + 9 * j;
            let yy = y + (9 * j - w / 2).abs() / 4 + (hash(x, j) % 11) as i32 - 6;
            let r = 7 + (hash(y, j) % 12) as i32;
            lake::crown(p, xx, yy, r, GREEN, x + j);
            for d in 0..3 {
                let n = xx + (hash(d, j) % 15) as i32 - 7;
                let end = yy + r + (hash(n, 7) % 23) as i32;
                p.stroke((n, yy + 4), (n - 1, end), 0, 0x285f3e);
                p.oval(n, end - 2, 1, 3, 0x537e3d);
            }
        }
    }
    p.water(
        228,
        356,
        &[0x0d7378, 0x108789, 0x24a59a, 0x54c8af, 0x93e3c0, 0xe7ffe0],
    );
    for (x, y, w) in DROPS {
        for v in 0..234 - y {
            let a = x + v / 14 - ((8 - v).max(0)).pow(2) / 8;
            let width_noise = (hash(v / 6, x) % 4) as i32;
            let width = w + v / 32 + width_noise / 2;
            p.line(y + v, a - 3, a + width + 4, 0x328a8d);
            for i in 0..=width {
                let foam = hash(i / 2 + x, v / 17) % 11;
                let tone = match (i * 10 + width_noise * 3) / width {
                    _ if foam == 0 && i > 1 && i < width - 2 => 4,
                    _ if foam == 2 => 2,
                    0 | 9 | 10 => 1,
                    1 | 4 | 8 => 2,
                    2 | 6 => 4,
                    _ => 3,
                };
                p.line(
                    y + v,
                    a + i,
                    a + i,
                    [0x187779, 0x3ca6a3, 0x76d8c7, 0xa9eed5, 0xe0ffe7][tone],
                );
            }
        }
        p.clouds(
            x + w / 2 + 8,
            235,
            w * 3,
            17,
            [0xecffde, 0xb0efda, 0x73d5bd],
            x,
        );
    }
    for (x, y, r) in [
        (2, 130, 39),
        (25, 160, 24),
        (149, 177, 17),
        (475, 205, 23),
        (639, 152, 43),
        (625, 189, 21),
        (225, 206, 15),
    ] {
        lake::crown(p, x, y, r, GREEN, x);
    }
    for side in [-1, 1] {
        let at = |x| if side == 1 { x } else { 639 - x };
        for (a, b, c, d) in [
            (1, 65, 65, 16),
            (39, 39, 119, 27),
            (81, 29, 143, 4),
            (12, 31, 45, 0),
        ] {
            p.stroke((at(a), b), (at(c), d), 2, 0x0c3b3b);
            for i in 0..6 {
                let x = a + (c - a) * i / 6;
                let y = b + (d - b) * i / 6;
                let offset = (hash(x, y) % 12) as i32;
                let len = 14 + (hash(y, x) % 15) as i32;
                for sign in [-1, 1] {
                    let x = at(x);
                    let v = sign * (8 + offset);
                    p.poly(
                        &[
                            (x, y),
                            (x + v / 2 - 3, y + 6),
                            (x + v, y + len),
                            (x + v / 2 + 3, y + 7),
                        ],
                        if sign == side { 0x11524a } else { 0x0a373b },
                    );
                }
            }
        }
    }
}
