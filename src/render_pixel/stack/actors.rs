//! Each moving bone sweeps a stack of circular slices. The face is a decal
//! masked to the visible head, so near arms and props can pass in front.
use super::*;
type Ramp = [u32; 5];
const BLUE: Ramp = [0x051748, 0x073694, 0x0859bf, 0x0875de, 0x389cff];
const ORANGE: Ramp = [0x66181a, 0xbd3910, 0xec4e06, 0xff6a07, 0xff9434];
const INDIGO: Ramp = [0x090f36, 0x0a1b50, 0x102b7b, 0x113c9b, 0x2c61c8];
const RUST: Ramp = [0x320e19, 0x60101a, 0x922119, 0xba3216, 0xde4a1d];

const SCARLET: Ramp = [0x4e0c25, 0x8d1026, 0xc11c29, 0xf23428, 0xff7744];
const GRAPHITE: Ramp = [0x0c0b1c, 0x171529, 0x25243b, 0x383650, 0x68617a];
const STEEL: Ramp = [0x1c233a, 0x394364, 0x748ba4, 0xbfd3d9, 0xfff7db];
const WOOD: Ramp = [0x341622, 0x612936, 0x974732, 0xcf7745, 0xffbd6c];
const ICE: Ramp = [0x075593, 0x009ce7, 0x42eaff, 0xb4fcff, 0xffffff];

fn dye(rgb: [f32; 4]) -> Ramp {
    let base =
        ((rgb[0] * 255.) as u32) << 16 | ((rgb[1] * 255.) as u32) << 8 | (rgb[2] * 255.) as u32;
    let dark = if rgb[2] > rgb[0] { 0x120d49 } else { 0x430e30 };
    let light = if rgb[2] > rgb[0] { 0x88f6ff } else { 0xffe476 };
    [
        mix(base, dark, 202),
        mix(base, dark, 139),
        mix(base, dark, 56),
        base,
        mix(base, light, 144),
    ]
}

struct Brush<'a> {
    s: &'a mut Surface,
    cam: Camera,
    id: u16,
}
impl Brush<'_> {
    fn tube(&mut self, a: Vec3, b: Vec3, r: f32, pal: Ramp) {
        let a = self.cam.rotate(a);
        let b = self.cam.rotate(b);
        let delta = b.sub(a);
        let n = (delta.len() * 1.45).ceil().clamp(1., 750.) as i32;
        let radius = r.max(0.9);
        let ry = radius * (1. - PITCH * PITCH).sqrt();
        let dx = delta.x;
        let dy = delta.z * PITCH - delta.y;
        let inv = 1. / (dx * dx + dy * dy).max(0.001);
        let ay = FLOOR - a.y + a.z * PITCH;
        let key = if a.x < W as f32 * 0.5 { 1. } else { -1. };
        for k in 0..=n {
            let q = a.add(delta.scale(k as f32 / n as f32));
            let h0 = (q.y - ry).ceil() as i32;
            let h1 = (q.y + ry).floor() as i32;
            for h in h0..=h1 {
                let v = (h as f32 - q.y) / ry;
                let rr = (radius * radius * (1. - v * v)).max(0.);
                let reach = rr.sqrt();
                let mid = FLOOR - h as f32 + q.z * PITCH;
                // Integer-height slices. Conservative coverage in the depth
                // direction keeps the very thin ribbon and tip stacks closed.
                let y0 = (mid - reach * PITCH - 0.44).ceil() as i32;
                let y1 = (mid + reach * PITCH + 0.44).floor() as i32;
                for y in y0..=y1 {
                    let d = ((y as f32 - mid).abs() - 0.44).max(0.) / PITCH;
                    let half = (rr - d * d).max(0.).sqrt();
                    let x0 = (q.x - half - 0.18).ceil() as i32;
                    let x1 = (q.x + half + 0.18).floor() as i32;
                    for x in x0..=x1 {
                        let px = x as f32 - a.x;
                        let py = y as f32 - ay;
                        let m = ((px * dx + py * dy) * inv).clamp(0., 1.);
                        let nx = (px - dx * m) / radius;
                        let ny = (py - dy * m) / radius;
                        let dot = nx * key * 0.62 - ny * 0.79;
                        let r2 = nx * nx + ny * ny;
                        let level = if dot > 0.55 {
                            4
                        } else if dot > 0.04 {
                            3
                        } else if dot > -0.39 && r2 < 0.78 {
                            2
                        } else if r2 < 0.81 {
                            1
                        } else {
                            0
                        };
                        self.s.put(x, y, h as i16, pal[level], self.id);
                    }
                }
            }
        }
    }

    fn head(
        &mut self,
        center: Vec3,
        r: f32,
        face: f32,
        pal: Ramp,
        band: Ramp,
        ko: bool,
        shadow: bool,
    ) {
        let (sx, sy) = self.cam.project(center);
        let x0 = sx.round() as i32;
        let y0 = sy.round() as i32;
        let mirror = if face >= 0. { 1 } else { -1 };
        let radius = r.ceil() as i32;
        // Evaluate every cell on the projected disk. The giant has more cells,
        // while its contours stay exactly one cell wide like the regular cast.
        let size = radius as f32;
        let gaze = (0.20 * size).round();
        let band_top = -(0.30 * size).round().max(3.);
        let band_bottom = (0.33 * size).round().max(3.);
        for dy in -radius..radius {
            let y = dy as f32 + 0.5;
            for dx in -radius..radius {
                let x = dx as f32 + 0.5;
                let d2 = x * x + y * y;
                if d2 > size * size {
                    continue;
                }
                let light = (x / size - 0.2).powi(2) + (y / size + 0.33).powi(2);
                let mut c = if light < 0.75 {
                    pal[3]
                } else if light < 1.04 {
                    pal[2]
                } else if light < 1.43 {
                    pal[1]
                } else {
                    pal[0]
                };
                if y < -size * 0.50 && x > 0. && d2 > size * size * 0.83 {
                    c = pal[4];
                }
                // One wrap, with an uninterrupted fill between the two edges.
                let fold = ((x - gaze).powi(2) / (size * 5.)).floor();
                let row = dy as f32 + fold;
                if row >= band_top && row <= band_bottom {
                    c = if row == band_top || row == band_bottom {
                        INK
                    } else if x < -0.68 * size {
                        band[1]
                    } else {
                        band[2]
                    };
                }
                let d = (x - gaze).abs();
                let top = (0.07 * size - d * 0.49).round();
                let bottom = (size * 0.255).round().max(2.);
                let corner = (0.69 * size).round().max(4.);
                let outer = corner - ((dy as f32 - top) * 0.36).floor().max(0.);
                if !ko && d <= outer && dy as f32 >= top && dy as f32 <= bottom {
                    c = if d <= 1. || d > outer - 1. || dy as f32 == top || dy as f32 == bottom {
                        INK
                    } else if shadow {
                        0xfff5d2
                    } else if dy as f32 == bottom - 1. {
                        0xcceeff
                    } else {
                        0xfffef5
                    };
                }
                let depth = (size * size - d2).sqrt();
                let h = (center.y - y * (1. - PITCH * PITCH) + PITCH * depth).round() as i16;
                self.s.put(
                    x0 + if mirror > 0 { dx } else { -dx - 1 },
                    y0 + dy,
                    h,
                    c,
                    self.id,
                );
            }
        }
    }
}

fn streak(
    s: &mut Surface,
    a: (f32, f32),
    b: (f32, f32),
    r: f32,
    col: u32,
    amount: u32,
    ground: bool,
) {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let inv = 1. / (dx * dx + dy * dy).max(0.001);
    for y in ((a.1.min(b.1) - r) as i32).max(0)..=((a.1.max(b.1) + r) as i32).min(H as i32 - 1) {
        for x in ((a.0.min(b.0) - r) as i32).max(0)..=((a.0.max(b.0) + r) as i32).min(W as i32 - 1)
        {
            let px = x as f32 - a.0;
            let py = y as f32 - a.1;
            let u = ((px * dx + py * dy) * inv).clamp(0., 1.);
            let d = (px - u * dx).powi(2) + (py - u * dy).powi(2);
            let p = &mut s.pix[y as usize * W + x as usize];
            if d < r * r && (!ground || p.height == 0) {
                let strength = if ground {
                    amount
                } else {
                    (amount as f32 * (1. - d / (r * r))) as u32
                };
                p.rgb = mix(p.rgb, col, strength);
            }
        }
    }
}

pub(super) fn shadow_and_trails(
    s: &mut Surface,
    cam: Camera,
    p: &Puppet,
    pose: &DisplayPose,
    gs: &GameState,
) {
    let r = p.nodes[0].radius * cam.scale;
    for foot in [7, 10] {
        let foot = cam.local(pose.positions[foot]);
        if foot.y < r {
            let heel = Vec3::new(foot.x, 0., 0.);
            let a = cam.project(heel.sub(Vec3::new(r * 0.48, 0., 0.)));
            let b = cam.project(heel.add(Vec3::new(r * 0.48, 0., 0.)));
            streak(s, a, b, r * 0.25, 0x180f1f, 145, true);
        }
    }
    let shadow = |v: Vec3| {
        let q = cam.local(v);
        cam.project(Vec3::new(q.x + q.x.signum() * q.y * 0.22, 0., q.y * 0.48))
    };
    for b in &p.bones {
        let a = pose.positions[b.a];
        let z = pose.positions[b.b];
        streak(
            s,
            shadow(a),
            shadow(z),
            r * if b.a == 0 { 0.76 } else { 0.40 },
            0x1a1127,
            98,
            true,
        );
    }
    if gs.screen == AppScreen::Playing
        && gs.cfg.motion_blur != MotionBlurMode::Off
    {
        let off = if gs.replay_mode { gs.replay_offset } else { 0 };
        for j in (1..=gs.trail_count).rev().step_by(2) {
            if let Some(ghost) = p.replay_frame_at(off + j) {
                let k = (1. - j as f32 / (gs.trail_count + 1) as f32).powi(2);
                let color = if p.team == 0 { 0x42cdff } else { 0xff8546 };
                for b in &p.bones {
                    let a = cam.world(ghost.node_pos[b.a]);
                    let z = cam.world(ghost.node_pos[b.b]);
                    streak(
                        s,
                        a,
                        z,
                        r * if b.a == 0 { 1.15 } else { 0.42 },
                        color,
                        (k * 80.) as u32,
                        false,
                    );
                }
                for weapon in &ghost.weapons {
                    let points: Vec<_> = weapon.points.iter().map(|p| p.pos).collect();
                    let recorded = &points;
                    let rigid;
                    let chain = if matches!(weapon.kind, WeaponKind::Sword | WeaponKind::Staff)
                        && recorded.len() >= 2
                    {
                        rigid = rigid_line(recorded);
                        &rigid
                    } else {
                        recorded
                    };
                    for w in chain.windows(2) {
                        streak(
                            s,
                            cam.world(w[0]),
                            cam.world(w[1]),
                            2.8,
                            color,
                            (k * 95.) as u32,
                            false,
                        );
                    }
                }
            }
        }
    }
}

// The rendered shaft is a single rigid segment. Using the recorded end points
// keeps the grip and tip registered to the simulation, including old replays.
fn rigid_line(points: &[Vec3]) -> Vec<Vec3> {
    let grip = points[0];
    let span = points[points.len() - 1].sub(grip);
    (0..points.len())
        .map(|i| grip.add(span.scale(i as f32 / (points.len() - 1) as f32)))
        .collect()
}

pub(super) fn draw(s: &mut Surface, cam: Camera, p: &Puppet, pose: &DisplayPose, id: u16, t: f32) {
    let mut brush = Brush { s, cam, id };
    let head_r = (p.nodes[0].radius * cam.scale * 1.35).max(5.);
    let body_r = (head_r * 0.215).max(1.24);
    let classic = !p.is_shadow && !p.is_boss;
    let rgb = p.nodes[0].base_color;
    let main_blue = classic && p.team == 0 && rgb[2] > rgb[1];
    let main_orange = classic && rgb[0] > 0.7 && rgb[2] < 0.3;
    let color = |i: usize| {
        if pose.hit_cooldowns[i] == 0 && !p.is_ko() {
            if main_blue {
                return BLUE;
            }
            if main_orange {
                return ORANGE;
            }
        }
        dye(node_display_rgb(
            p,
            i,
            &pose.colors,
            &pose.hit_cooldowns,
            p.team == 0,
        ))
    };
    let mut points: Vec<_> = pose
        .positions
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let mut q = cam.local(v);
            q.z += match i {
                5..=7 => -2.,
                8..=10 => 2.,
                11..=13 => 6.,
                14..=16 => -6.,
                _ => 0.,
            };
            q
        })
        .collect();
    // Bend only the drawn elbow of extended arms. Hands, feet, hit positions
    // and all recorded physics nodes remain exactly at their simulated locations.
    for i in [11, 14] {
        let reach = (points[i + 2].x - points[1].x).abs() / head_r;
        let flex = ((reach - 1.45) / 0.65).clamp(0., 1.) * head_r;
        points[i].y -= flex * 0.41;
        points[i + 1].y -= flex * 0.61;
    }
    let band = if main_blue {
        INDIGO
    } else if main_orange {
        RUST
    } else if p.team != 0 && !p.is_shadow {
        GRAPHITE
    } else {
        SCARLET
    };
    let knot = points[0].add(Vec3::new(-pose.facing * head_r * 0.96, head_r * 0.21, 1.));
    // The two original motion tracks now drive a single tied strip of cloth.
    let mut prev = knot;
    for j in 1..=8 {
        let f = j as f32 / 8.;
        let drift = |strand: &[Vec3]| {
            let Some(root) = strand.first() else {
                return Vec3::ZERO;
            };
            strand[((strand.len() - 1) as f32 * f).round() as usize]
                .sub(*root)
                .scale(cam.scale)
        };
        let delta = drift(&pose.scarf_a).add(drift(&pose.scarf_b)).scale(0.5);
        let dx = -pose.facing * head_r * 1.02 * f + delta.x.clamp(-head_r, head_r) * 0.12;
        let dy = head_r * (0.34 * f + (f * 5.6).sin() * 0.15)
            + (delta.y * 0.25).clamp(-head_r * 0.25, head_r * 0.25);
        let point = knot.add(Vec3::new(dx, dy, -3. * f));
        brush.tube(prev, point, head_r * (0.164 - 0.069 * f), band);
        prev = point;
    }
    brush.tube(knot, knot, head_r * 0.192, band);

    for b in &p.bones {
        brush.id = id + 1 + b.group as u16;
        let a = points[b.a];
        let z = points[b.b];
        let palette = if pose.hit_cooldowns[b.a] > pose.hit_cooldowns[b.b] {
            color(b.a)
        } else {
            color(b.b)
        };
        let r = if b.group == 0 {
            body_r * 0.91
        } else if b.group == 1 || b.group == 3 {
            body_r * 0.74
        } else {
            body_r * 0.86
        };
        brush.tube(a, z, r, palette);
        // Keep the joints and soles at the simulated contacts. A short toe
        // and a rounded fist keep the limbs readable when seen edge-on.
        if matches!(b.b, 7 | 10) && z.y < head_r * 0.65 {
            let toe = z.add(Vec3::new(pose.facing * body_r * 1.28, 0., 0.));
            brush.tube(z, toe, r, palette);
        } else if matches!(b.b, 13 | 16) {
            brush.tube(z, z, body_r * 0.95, palette);
        }
    }
    brush.id = id + 6;
    brush.head(
        points[0],
        head_r,
        pose.facing,
        color(0),
        band,
        p.is_ko(),
        p.is_shadow,
    );
    for w in &pose.weapons {
        let path: Vec<_> = w.points.iter().map(|p| p.pos).collect();
        let positions = &path;
        if positions.len() < 2 {
            continue;
        }
        let rigid;
        let positions = if matches!(w.kind, WeaponKind::Sword | WeaponKind::Staff) {
            rigid = rigid_line(positions);
            &rigid
        } else {
            positions
        };
        brush.id = id + 7;
        let depth = points[w.anchor_hand].z + 1.5;
        let local = |v: Vec3| {
            let mut a = cam.local(v);
            a.z += depth;
            a
        };
        let first = local(positions[0]);
        let next = local(positions[1]);
        let dir = next.sub(first).normalized();
        let perp = Vec3::new(-dir.y, dir.x, 0.);
        for (j, pair) in positions.windows(2).enumerate() {
            let a = local(pair[0]);
            let b = local(pair[1]);
            let (r, ramp) = match w.kind {
                WeaponKind::None => continue,
                WeaponKind::Sword if j == 0 => (1.5, STEEL),
                WeaponKind::Sword => {
                    let start = cam.project(a);
                    let end = cam.project(b);
                    streak(brush.s, start, end, 7., 0x00caff, 130, false);
                    for k in 0..4 {
                        let pos = a.add(b.sub(a).scale(k as f32 * 0.25));
                        let len = 4. + (t * 15. + (j * 4 + k) as f32 * 8.1).sin() * 2.5;
                        let tip = pos.add(Vec3::new(-len * 0.4, len + 1., 0.));
                        streak(
                            brush.s,
                            cam.project(pos),
                            cam.project(tip),
                            2.2,
                            0x45f8ff,
                            204,
                            false,
                        );
                    }
                    (if j + 2 == positions.len() { 1.35 } else { 1.95 }, ICE)
                }
                WeaponKind::Staff => (1.8, WOOD),
                WeaponKind::Chain => (1.05, if j % 2 == 0 { STEEL } else { [STEEL[1]; 5] }),
                WeaponKind::Nunchaku if j > 0 && j <= w.nunchaku_chain_links => (0.9, STEEL),
                WeaponKind::Nunchaku => (1.8, WOOD),
                WeaponKind::Whip => (1.5 - j as f32 * 0.018, WOOD),
                WeaponKind::Flag => (1.7, color(1)),
            };
            brush.tube(a, b, r, ramp);
        }
        if w.kind == WeaponKind::Sword {
            brush.id = id + 8;
            brush.tube(
                next.sub(perp.scale(5.)),
                next.add(perp.scale(5.)),
                1.15,
                STEEL,
            );
        }
        if w.kind == WeaponKind::Staff {
            brush.tube(first, first.sub(dir.scale(head_r * 1.65)), 1.8, WOOD);
        }
        if w.kind == WeaponKind::Chain {
            let end = local(*positions.last().unwrap());
            brush.tube(end, end, 2.6, STEEL);
        }
    }
}

pub(crate) fn portrait(kind: usize) -> Texture2D {
    let base = [
        [0.08, 0.48, 0.99, 1.],
        [0.98, 0.38, 0.06, 1.],
        [0.1, 0.82, 0.4, 1.],
        [0.18, 0.19, 0.28, 1.],
        [0.96, 0.13, 0.12, 1.],
    ][kind];
    let pal = match kind {
        0 => BLUE,
        1 => ORANGE,
        _ => dye(base),
    };
    let cam = Camera::new(0., 1.);
    let mut s = Surface::new();
    let mut brush = Brush {
        s: &mut s,
        cam,
        id: 1,
    };
    brush.head(
        Vec3::new(0., FLOOR - 130., 0.),
        12.25,
        1.,
        pal,
        if kind == 0 {
            INDIGO
        } else if kind == 1 {
            RUST
        } else if kind == 4 {
            GRAPHITE
        } else {
            SCARLET
        },
        false,
        kind == 3,
    );
    s.edge_pass();
    let mut image = Image::gen_image_color(30, 30, BLACK);
    for (i, out) in image.bytes.chunks_exact_mut(4).enumerate() {
        let p = s.pix[(115 + i / 30) * W + W / 2 - 15 + i % 30];
        let c = if p.rgb == 0 {
            mix(0x100f20, pal[2], (100 - i / 12) as u32)
        } else {
            p.rgb
        };
        out.copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
    }
    let tex = Texture2D::from_image(&image);
    tex.set_filter(FilterMode::Nearest);
    tex
}

// Menu-only poses are independent of the running match and its replay history.
// The same articulated meshes, colours, effects and height test are used in both.
pub(super) fn title_cast() -> [Puppet; 2] {
    std::array::from_fn(|i| {
        let tint = if i == 0 {
            [0., 0.4, 1., 1.]
        } else {
            [1., 0.4, 0., 1.]
        };
        Puppet::spawn(Vec3::ZERO, 3.5, tint, tint, i, 1, false, false)
    })
}

pub(super) fn title_pose(p: &Puppet, t: f32, cam: Camera, compact: bool) -> DisplayPose {
    let mut pose = extract_display_pose(p, false, 0);
    let left = p.team == 0;
    let face = if left { 1. } else { -1. };
    let x = if left {
        if compact {
            117.
        } else {
            56.
        }
    } else {
        if compact {
            235.
        } else {
            216.
        }
    };
    // Keep the title composition when the playable camera is pulled back.
    let center = x / cam.scale;
    let breathe = (t * 2.5 + face).sin() * 2.;
    let position =
        |a: f32, h: f32| Vec3::new(center + a * face / 3.05, h / 3.05 + ARENA_MIN_Y, 0.);
    let h = (if left { 81. } else { 85. }) + breathe;
    let offsets = [
        (12., h),
        (6., h - 17.),
        (1., h - 24.),
        (-2., h - 31.),
        (-3., 39.),
        (-10., 25.),
        (-20., 13.),
        (-31., 3.),
        (9., 32.),
        (18., 24.),
        (19., 3.),
        (-2., h - 22.),
        (-11., h - 31.),
        (if left { 13. } else { 10. }, h - 27.),
        (15., h - 23.),
        (26., h - 31.),
        (if left { 34. } else { 39. }, h - 10.),
    ];
    for (i, (a, y)) in offsets.into_iter().enumerate() {
        pose.positions[i] = position(a, y);
    }
    pose.facing = face;
    let wind = |u: f32, tail: f32| {
        position(
            -4. - u * 35.,
            h + 4. + tail * u * 9. + (t * 4. - u * 4. + tail).sin() * u * 5.,
        )
    };
    pose.scarf_a = (0..=8).map(|i| wind(i as f32 / 8., 1.)).collect();
    pose.scarf_b = (0..=7).map(|i| wind(i as f32 / 8., -1.)).collect();
    pose
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relics_render_live_and_from_recorded_frames() {
        let cam = Camera::new(0., 3.05);
        for kind in [
            WeaponKind::Chain,
            WeaponKind::Staff,
            WeaponKind::Whip,
            WeaponKind::Nunchaku,
            WeaponKind::Sword,
        ] {
            let mut p = title_cast()[0].clone();
            p.equip_weapon(kind, true);
            p.step_physics(crate::constants::SIM_TICK_DT);
            let mut reference = Vec::new();
            for replay in [false, true] {
                if replay {
                    p.weapons.clear();
                }
                let mut s = Surface::new();
                let pose = extract_display_pose(&p, replay, 0);
                draw(&mut s, cam, &p, &pose, 1, 0.);
                s.edge_pass();
                assert!(s.pix.iter().any(|px| px.id == 8), "{kind:?}");
                let colors: Vec<_> = s.pix.iter().map(|px| px.rgb).collect();
                if replay {
                    assert_eq!(colors, reference);
                } else {
                    reference = colors;
                }
            }
        }
    }

    #[test]
    fn head_pixels_are_identical_high_and_low() {
        let cam = Camera::new(0., VIEW_SCALE);
        for p in title_cast() {
            let mut pose = extract_display_pose(&p, false, 0);
            let mut heads = Vec::new();
            for shift in [0., (60. * VIEW_SCALE).round() / VIEW_SCALE] {
                for pos in &mut pose.positions { pos.y += shift; }
                let mut s = Surface::new();
                draw(&mut s, cam, &p, &pose, 1, 0.);
                s.edge_pass();
                let origin = s.pix.iter().position(|px| px.id == 7).unwrap();
                let mask: Vec<_> = s.pix.iter().enumerate().filter(|(_,px)| px.id == 7)
                    .map(|(i,px)| (i - origin, px.rgb)).collect();
                assert!(mask.iter().any(|&(_, color)| color == 0xfffef5));
                heads.push(mask);
            }
            assert_eq!(heads[0], heads[1]);
        }
    }

    #[test]
    fn idle_mask_shows_both_eyes() {
        let cam = Camera::new(0., 3.05);
        for p in title_cast() {
            let mut s = Surface::new();
            let pose = title_pose(&p, 0., cam, false);
            draw(&mut s, cam, &p, &pose, 1, 0.);
            s.edge_pass();
            let whites = s
                .pix
                .iter()
                .filter(|px| px.id == 7 && px.rgb == 0xfffef5)
                .count();
            assert!(whites >= 30, "mask lost pixels: {whites}");
        }
    }

    #[test]
    fn rigid_grip_and_tip_are_preserved() {
        let line = rigid_line(&[Vec3::ZERO, Vec3::new(0., 6., 0.), Vec3::new(8., 2., 0.)]);
        assert_eq!(
            line,
            [Vec3::ZERO, Vec3::new(4., 1., 0.), Vec3::new(8., 2., 0.)]
        );
    }
}

#[cfg(test)]
mod approval;
