use super::*;

// A longer span and lower rail leave the distant gate and pool in view.
pub(super) fn draw(s: &mut Surface, cam: Camera, warm: bool) {
    deck::deck(s, cam, StageTheme::AutumnLake);
    const PIERS: [i32; 6] = [-302, -213, -145, 145, 213, 302];
    for pair in PIERS.windows(2) {
        deck::cord(s, cam, pair[0], pair[1], -33., 34.);
    }
    for x in PIERS {
        deck::pillar(s, cam, x as f32, -33., 0, 47, 5.);
    }
    for side in [-1, 1] {
        for x in [173, 256] {
            deck::pillar(s, cam, (side * x) as f32, 55., -125, 14, 7.);
        }
        deck::cord(s, cam, side * 173, side * 256, 55., 3.);
    }
    for y in 207..326 {
        for x in 80..560 {
            let p = &mut s.pix[y * W + x];
            let dx = x as i32 - W as i32 / 2;
            let c = p.rgb;
            if p.height == VOID {
                if y >= 311 {
                    p.rgb = mix(
                        c,
                        0x052333,
                        (160_i32 - ((y - 311) as i32 * 9)).max(0) as u32,
                    );
                }
            } else if p.height == 0 && y <= 292 {
                let sun = (110 - dx.abs() / 2).max(0) as u32;
                let mut tone = mix(c, 0xf3bb6a, (sun * (c >> 16)) / 220);
                if y <= 261 && c >> 16 > 85 {
                    tone = mix(tone, 0xffe2a1, 90);
                }
                tone = mix(
                    tone,
                    0x162638,
                    (y.saturating_sub(261) * 2) as u32 + dx.unsigned_abs() / 5,
                );
                for u in PIERS {
                    let dist = (dx - u - (y as i32 - 259) / 2).abs();
                    if dist < 6 && y < 284 {
                        tone = mix(tone, 0x151e32, 113);
                    }
                }
                if warm {
                    let reflection = 121 * 1150 / (1150 + dx * dx);
                    tone = mix(tone, 0xffb65f, reflection as u32 * (c >> 16) / 220);
                    if dx.abs() > 104 {
                        tone = mix(tone, 0x47152f, 44);
                    }
                }
                p.rgb = tone;
            } else {
                p.rgb = mix(
                    c,
                    if warm { 0x32122a } else { 0x092337 },
                    if y > 292 { 86 } else { 37 },
                );
            }
        }
    }
}
