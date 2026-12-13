//! Native backdrops. All color boundaries, silhouettes and lighting share
//! the 640x360 arena grid. Only moving water, petals and embers are redrawn.
use super::*;
mod eclipse;
mod falls;
mod moon;
mod summit;

pub(super) type Color = u32;
pub(super) struct Canvas<'a>(pub(super) &'a mut Surface);
impl Canvas<'_> {
    pub(super) fn line(&mut self, y: i32, x0: i32, x1: i32, c: Color) {
        if !(0..H as i32).contains(&y) {
            return;
        }
        let a = x0.max(0);
        let b = x1.min(W as i32 - 1);
        if a > b {
            return;
        }
        let i = y as usize * W;
        for p in &mut self.0.pix[i + a as usize..=i + b as usize] {
            p.rgb = c;
        }
    }
    pub(super) fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for v in -h..=h {
            let r =
                ((1. - (v as f32 / (h as f32 + 0.35)).powi(2)).sqrt() * (w as f32 + 0.4)) as i32;
            self.line(y + v, x - r, x + r, c);
        }
    }
    pub(super) fn stroke(&mut self, a: (i32, i32), b: (i32, i32), r: i32, c: Color) {
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
        for i in 0..=n {
            let x = a.0 + (b.0 - a.0) * i / n;
            let y = a.1 + (b.1 - a.1) * i / n;
            self.line(y, x - r, x + r, c);
        }
    }
    pub(super) fn ridge(&mut self, points: &[(i32, i32)], bottom: i32, color: Color) {
        for v in points.windows(2) {
            let ((a, b), (c, d)) = (v[0], v[1]);
            for x in a..c {
                let y = b + (d - b) * (x - a) / (c - a);
                for h in y..=bottom {
                    if let Some(i) = index(x, h) {
                        self.0.pix[i].rgb = color;
                    }
                }
            }
        }
    }
}

pub(super) fn paint(s: &mut Surface, stage: StageTheme) {
    use StageTheme::*;
    let p = &mut Canvas(s);
    match stage {
        AutumnLake => lake::paint(p.0),
        SanctuaryIsle => summit::paint(p),
        MoonlitDojo => moon::paint(p),
        EmeraldFalls => falls::paint(p),
        CrimsonAbyss => eclipse::paint(p),
    }
}

impl Canvas<'_> {
    fn sky(&mut self, end: i32, pal: &[u32]) {
        for y in 0..360 {
            self.line(
                y,
                0,
                639,
                pal[((y * pal.len() as i32 / end) as usize).min(pal.len() - 1)],
            );
        }
    }
    fn poly(&mut self, v: &[(i32, i32)], c: u32) {
        let lo = v.iter().map(|p| p.1).min().unwrap().max(0);
        let hi = v.iter().map(|p| p.1).max().unwrap().min(360);
        let mut xs = Vec::with_capacity(v.len());
        for y in lo..hi {
            xs.clear();
            for (i, &(x, a)) in v.iter().enumerate() {
                let (z, b) = v[(i + 1) % v.len()];
                if (a > y) != (b > y) {
                    xs.push(x + (z - x) * (y - a) / (b - a));
                }
            }
            xs.sort_unstable();
            for p in xs.chunks_exact(2) {
                self.line(y, p[0], p[1], c);
            }
        }
    }
    fn disc(&mut self, x: i32, y: i32, rings: &[(i32, u32)]) {
        for &(r, c) in rings {
            self.oval(x, y, r, r, c);
        }
    }
    fn hills(&mut self, base: i32, amp: i32, seed: i32, c: u32) {
        let mut v = vec![];
        for i in 0..=80 {
            let a = hash(i / 7, seed) % amp as u32;
            let b = hash(i / 7 + 1, seed) % amp as u32;
            let y = base - (a as i32 * (7 - i % 7) + b as i32 * (i % 7)) / 7
                + (hash(seed, i) % 5) as i32;
            v.push((i * 8, y));
        }
        self.ridge(&v, 359, c);
    }
    fn clouds(&mut self, x: i32, y: i32, w: i32, r: i32, pal: [u32; 3], seed: i32) {
        // An irregular cumulus profile, with shorter satellite lobes along
        // the sunward edge. The two banks catch the light from opposite sides.
        let step = (r / 3).clamp(5, 15);
        let mut lobes = Vec::new();
        for i in 0..=w / step {
            let u = i * step - w / 2;
            let k = hash(i, seed);
            let envelope = (w - 2 * u.abs()).max(0);
            let h = 2 + (r * (52 + (k % 49) as i32) / 100) * envelope / w;
            let radius = (h * (54 + ((k >> 9) % 42) as i32) / 100).max(3);
            let v = y - h + radius * 2 / 3;
            lobes.push((x + u, v, radius));
            if h > 9 {
                lobes.push((x + u - radius / 2, v - radius / 3, radius / 3 + 1));
                lobes.push((x + u + radius / 2, v - radius / 4, radius / 2));
            }
        }
        for (k, c) in pal.into_iter().enumerate() {
            let k = k as i32;
            for &(cx, cy, radius) in &lobes {
                let offset = if k == 0 {
                    0
                } else if k == 1 {
                    1 + radius / 14
                } else {
                    3 + radius / 4
                };
                let cx = cx + offset * (if x < 320 { -1 } else { 1 }) / 2;
                let cy = cy + offset;
                let h = (radius * 2 / 3).max(1);
                for v in (cy - h)..=y {
                    let dy = (cy - v).max(0);
                    let a = ((1. - (dy as f32 / (h as f32 + 0.3)).powi(2)).sqrt() * radius as f32)
                        as i32;
                    self.line(v, cx - a, cx + a, c);
                }
            }
        }
        for j in 0..w / 29 {
            let cx = x - w / 2 + (hash(j, seed) % w as u32) as i32;
            let v = y - 1 - (hash(seed, j) % ((r / 3).max(2) as u32)) as i32;
            let radius = 2 + (hash(j, seed + 5) % ((r / 6).max(1) as u32)) as i32;
            if index(cx, v).is_some_and(|k| self.0.pix[k].rgb == pal[2]) {
                self.oval(cx, v, radius * 2, radius, pal[1]);
                self.oval(cx + 1, v + 2, radius * 2 + 1, radius, pal[2]);
            }
        }
    }
    fn bank(&mut self, base: i32, r: i32, pal: [u32; 3], seed: i32) {
        for i in 0..8 {
            self.clouds(
                6 + i * 94,
                base + (hash(i, seed) % 10) as i32,
                205,
                r + (hash(i, seed + 4) % 15) as i32,
                pal,
                seed + i,
            );
        }
    }
    fn water(&mut self, y0: i32, x0: i32, pal: &[u32]) {
        for y in y0..360 {
            let phase = hash(y / 3, x0);
            let x = x0 + (phase % 17) as i32 - 8;
            self.line(y, 0, 639, pal[0]);
            for (i, &c) in pal.iter().enumerate().skip(1) {
                let w = 180 / (i * i) as i32 + (hash(i as i32, y / 2) % 15) as i32;
                self.line(y, x - w, x + w, c);
            }
            for i in 0..6 {
                let a = (hash(y, i) % 650) as i32 - 10;
                let w = (hash(i, y) % 32) as i32 + 5;
                let c = if (a - x).abs() < 36 {
                    pal[pal.len() - 2]
                } else {
                    pal[1 + (i % 2) as usize]
                };
                self.line(y, a, a + w, c);
            }
        }
    }
    fn pagoda(&mut self, cx: i32, ground: i32, n: i32, width: i32, night: bool) {
        let (dark, wall, roof, rim, lit) = if night {
            (0x151630, 0x512740, 0x24264b, 0x636294, 0xffba61)
        } else {
            (0x402136, 0xac3834, 0x4b3653, 0xf4a361, 0xffdd86)
        };
        self.stroke((cx, ground - n * 18 - 20), (cx, ground), 1, dark);
        for j in 0..4 {
            self.oval(cx, ground - n * 18 - 5 - j * 3, 3 - j / 2, 1, roof);
        }
        for j in (0..n).rev() {
            let y = ground - j * 18;
            let w = width - j * 3;
            let u = w * 3 / 5;
            self.poly(
                &[(cx - u, y), (cx - u, y - 16), (cx + u, y - 16), (cx + u, y)],
                wall,
            );
            for x in (-u + 2..u - 1).step_by(5) {
                for v in y - 9..y - 2 {
                    self.line(v, cx + x, cx + x + 2, lit);
                }
                self.line(y - 6, cx + x, cx + x + 2, 0xe17741);
            }
            for v in y - 2..=y {
                self.line(v, cx - u - 3, cx + u + 3, dark);
            }
            for x in -w..=w {
                let d = x.abs();
                let z = y
                    - 13
                    - 9 * (w - d).pow(2) / (w * w)
                    - ((d - w * 2 / 3).max(0)).pow(2) * 35 / (w * w);
                for h in z..=y - 11 {
                    self.line(
                        h,
                        cx + x,
                        cx + x,
                        if h == z {
                            rim
                        } else if h >= y - 12 {
                            dark
                        } else {
                            roof
                        },
                    );
                }
            }
        }
    }
}

pub(super) fn animate(s: &mut Surface, stage: StageTheme, t: f32) {
    use StageTheme::*;
    if stage == AutumnLake || stage == SanctuaryIsle {
        return;
    }
    let time = (t * 12.) as i32;
    for i in 0..34 {
        let a = hash(i, 818);
        let (x, y, rise, color) = match stage {
            EmeraldFalls => {
                let (x, y, w) = falls::DROPS[i as usize % falls::DROPS.len()];
                let off = (time * 4 + (a % 153) as i32).rem_euclid(231 - y);
                (
                    x + (hash(i, 91) % w as u32) as i32 + off / 14,
                    y + off,
                    6,
                    0xd8fff1,
                )
            }
            MoonlitDojo => {
                let x = if i % 2 == 0 { 35 } else { 480 };
                (
                    x + (a % 142) as i32 + ((t + i as f32).sin() * 6.) as i32,
                    ((time / 2 + i * 41) % 212),
                    1,
                    0xffbed2,
                )
            }
            CrimsonAbyss => (
                360 + ((a % 105) as i32 - 52),
                145 - ((time * 2 + i * 13) % 72),
                2,
                0xffb13e,
            ),
            _ => return,
        };
        for j in 0..=rise {
            if let Some(k) = index(x + if rise == 1 { j } else { 0 }, y + j) {
                let p = &mut s.pix[k];
                if p.height == VOID {
                    p.rgb = color;
                }
            }
        }
    }
}
