//! Renderizador clássico com reflexos, contornos e sombras no piso.

use macroquad::prelude::*;

use crate::constants::*;
use crate::game::{AppScreen, GameState};
use crate::physics::Vec3;
use crate::pixel_ui::PixelUi;
use crate::puppet::Puppet;
use crate::weapon::WeaponKind;

pub struct WorldViewport {
    pub origin_x: f32,
    pub origin_y: f32,
    pub scale: f32,
    pub shake_x: f32,
    pub shake_y: f32,
}

impl WorldViewport {
    pub fn compute(gs: &GameState) -> Self {
        let sw = screen_width();
        let sh = screen_height();
        let world_w = CAM_RIGHT - CAM_LEFT;
        let world_h = CAM_TOP - CAM_BOTTOM;

        let scale = (sw / world_w).min(sh / world_h);
        let used_w = world_w * scale;
        let used_h = world_h * scale;

        let t = get_time() as f32;
        let shake_x = (t * 73.0).sin() * gs.screen_shake * scale * 0.4;
        let shake_y = (t * 91.0).cos() * gs.screen_shake * scale * 0.4;

        Self {
            origin_x: (sw - used_w) * 0.5,
            origin_y: (sh - used_h) * 0.5,
            scale,
            shake_x,
            shake_y,
        }
    }

    #[inline]
    pub fn to_screen(&self, p: Vec3) -> (f32, f32) {
        let sx = self.origin_x + (p.x - CAM_LEFT) * self.scale + self.shake_x;
        let sy = self.origin_y + (CAM_TOP - p.y) * self.scale + self.shake_y;
        (sx, sy)
    }
}

pub fn render_game(
    gs: &GameState,
    ui: &PixelUi,
    p1_pad_connected: bool,
    p2_pad_connected: bool,
) {
    let vp = WorldViewport::compute(gs);
    let slow_t = ((1.0 - gs.blur_scale) / (1.0 - SLOWMO_MIN_SCALE)).clamp(0.0, 1.0);

    clear_background(Color::new(
        0.92 - slow_t * 0.12,
        0.93 - slow_t * 0.12,
        0.96 - slow_t * 0.08,
        1.0,
    ));

    draw_classic_room(&vp, slow_t);

    // Reflexos espelhados no chão + sombras projetadas exatas
    for (idx, puppet) in gs.puppets.iter().enumerate() {
        draw_classic_reflection(
            puppet,
            idx == 0 && gs.screen == AppScreen::Playing,
            &vp,
            gs.replay_mode,
            gs.replay_offset,
        );
    }

    // Rastros de câmera lenta
    if gs.cfg.motion_blur != crate::game::MotionBlurMode::Off && gs.trail_count > 0 {
        let base_off = if gs.replay_mode { gs.replay_offset } else { 0 };
        for step in (1..=gs.trail_count).rev() {
            let frac = 1.0 - (step as f32 / (gs.trail_count as f32 + 1.0));
            let alpha = frac * frac * 0.34;
            for (idx, puppet) in gs.puppets.iter().enumerate() {
                if let Some(frame) = puppet.replay_frame_at(base_off + step) {
                    let hcd = frame.node_hit_cooldown.first().copied().unwrap_or(0);
                    draw_classic_puppet_pose(
                        puppet,
                        &frame.node_pos,
                        &frame.node_color,
                        &frame.node_hit_cooldown,
                        hcd,
                        frame.spin_phase,
                        &frame.weapons,
                        idx == 0 && gs.screen == AppScreen::Playing,
                        &vp,
                        alpha,
                        true,
                    );
                }
            }
        }
    }

    // Flashes de impacto expansivos originais
    draw_classic_impact_flashes(gs, &vp);

    for (idx, puppet) in gs.puppets.iter().enumerate() {
        let (positions, colors, hit_cds, head_cd, spin_phase, weapons) = if gs.replay_mode {
            if let Some(frame) = puppet.replay_frame_at(gs.replay_offset) {
                let hcd = frame.node_hit_cooldown.first().copied().unwrap_or(0);
                (
                    frame.node_pos.clone(),
                    frame.node_color.clone(),
                    frame.node_hit_cooldown.clone(),
                    hcd,
                    frame.spin_phase,
                    frame.weapons.clone(),
                )
            } else {
                (
                    puppet.nodes.iter().map(|n| n.pos).collect(),
                    puppet.nodes.iter().map(|n| n.render_color).collect(),
                    puppet.nodes.iter().map(|n| n.hit_cooldown).collect(),
                    puppet.nodes.first().map(|n| n.hit_cooldown).unwrap_or(0),
                    puppet.spin_phase,
                    puppet.weapons.clone(),
                )
            }
        } else {
            (
                puppet.nodes.iter().map(|n| n.pos).collect(),
                puppet.nodes.iter().map(|n| n.render_color).collect(),
                puppet.nodes.iter().map(|n| n.hit_cooldown).collect(),
                puppet.nodes.first().map(|n| n.hit_cooldown).unwrap_or(0),
                puppet.spin_phase,
                puppet.weapons.clone(),
            )
        };
        draw_classic_puppet_pose(
            puppet,
            &positions,
            &colors,
            &hit_cds,
            head_cd,
            spin_phase,
            &weapons,
            idx == 0 && gs.screen == AppScreen::Playing,
            &vp,
            1.0,
            false,
        );
    }

    for pt in &gs.particles {
        if pt.event_type == 5 && gs.replay_mode { continue; }
        let alpha = (pt.life / pt.max_life).clamp(0.0, 1.0);
        let (sx, sy) = vp.to_screen(pt.pos);
        let (col, r) = match pt.event_type {
            1 => (Color::new(1.0, 0.28, 0.16, alpha), 2.5 + alpha * 4.0),
            2 => (Color::new(1.0, 0.78, 0.22, alpha), 2.5 + alpha * 4.0),
            5 => (Color::new(1., 0.8, 0.36, alpha), 1.0+alpha),
            4 => (Color::new(0.62, 0.60, 0.56, alpha * 0.42), 2.5 + (1.0 - alpha) * 4.5),
            _ => (Color::new(0.85, 0.95, 1.0, alpha), 2.5 + alpha * 4.0),
        };
        draw_circle(sx, sy, r, col);
    }

    crate::relic::draw_event(gs, screen_width(), screen_height());
    for b in &gs.banners {
        let (sx, sy) = vp.to_screen(b.pos);
        let alpha = (b.life / 0.75).clamp(0.0, 1.0);
        ui.font.draw_centered_outlined(
            &b.text,
            sx,
            sy,
            2.5,
            Color::new(b.color[0], b.color[1], b.color[2], alpha),
            Color::new(0.05, 0.06, 0.10, alpha),
        );
    }

    match gs.screen {
        AppScreen::Menu => ui.draw_menu(gs, p1_pad_connected, p2_pad_connected, true),
        AppScreen::Playing => ui.draw_combat_hud(gs, p1_pad_connected, true),
    }
}

fn draw_classic_room(vp: &WorldViewport, slow_t: f32) {
    let sw = screen_width();
    let sh = screen_height();
    let (x0, y_top) = vp.to_screen(Vec3::new(ARENA_MIN_X, ARENA_MAX_Y, 0.0));
    let (x1, y_bot) = vp.to_screen(Vec3::new(ARENA_MAX_X, ARENA_MIN_Y, 0.0));
    let wall = Color::new(0.91 - slow_t * 0.12, 0.92 - slow_t * 0.12, 0.96 - slow_t * 0.08, 1.0);
    draw_rectangle(x0, y_top, x1 - x0, y_bot - y_top, wall);
    draw_rectangle(0.0, y_bot, sw, sh - y_bot, Color::new(0.84 - slow_t * 0.10, 0.86 - slow_t * 0.10, 0.92 - slow_t * 0.08, 1.0));
    let line_col = Color::new(0.18, 0.19, 0.24, 1.0);
    draw_rectangle_lines(x0, y_top, x1 - x0, y_bot - y_top, 3.0, line_col);
    // Linhas de perspectiva da sala original (como na foto Level 11!)
    draw_line(0.0, 0.0, x0, y_top, 2.5, line_col);
    draw_line(sw, 0.0, x1, y_top, 2.5, line_col);
    draw_line(0.0, sh, x0, y_bot, 2.5, line_col);
    draw_line(sw, sh, x1, y_bot, 2.5, line_col);
}

#[inline]
fn draw_capsule(x0: f32, y0: f32, x1: f32, y1: f32, r: f32, col: Color) {
    draw_line(x0, y0, x1, y1, r * 2.0, col);
    draw_circle(x0, y0, r, col);
    draw_circle(x1, y1, r, col);
}

#[inline]
fn draw_gradient_capsule(x0: f32, y0: f32, c0: Color, x1: f32, y1: f32, c1: Color, r: f32) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    if len > 1e-4 {
        let px = -dy / len * r;
        let py = dx / len * r;
        let mesh = Mesh {
            vertices: vec![
                Vertex::new(x0 + px, y0 + py, 0.0, 0.0, 0.0, c0),
                Vertex::new(x0 - px, y0 - py, 0.0, 0.0, 0.0, c0),
                Vertex::new(x1 - px, y1 - py, 0.0, 0.0, 0.0, c1),
                Vertex::new(x1 + px, y1 + py, 0.0, 0.0, 0.0, c1),
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        };
        draw_mesh(&mesh);
    }
    draw_circle(x0, y0, r, c0);
    draw_circle(x1, y1, r, c1);
}

#[inline]
fn classic_node_color(
    puppet: &Puppet,
    node_idx: usize,
    colors: &[[f32; 4]],
    hit_cds: &[i32],
    is_player: bool,
    alpha: f32,
) -> Color {
    let raw = colors.get(node_idx).copied().unwrap_or([0.5, 0.5, 0.5, 1.0]);
    if puppet.is_ko() {
        return Color::new(raw[0], raw[1], raw[2], alpha);
    }
    let cd = hit_cds.get(node_idx).copied().unwrap_or(0);
    let f = ((cd as f32 / COOLDOWN_BODY as f32) * 10.0).clamp(0.0, 1.0);
    let limb_dim = if node_idx >= 5 { 0.88 } else { 1.0 };
    let bc = puppet
        .nodes
        .get(node_idx)
        .map(|n| n.base_color)
        .unwrap_or([1.0, 0.4, 0.0, 1.0]);
    let is_coop_green = bc[1] > bc[0] * 1.4 && bc[1] > bc[2] * 1.25;
    let base = if puppet.is_shadow {
        [0.08 * limb_dim, 0.08 * limb_dim, 0.11 * limb_dim]
    } else if puppet.is_boss {
        [0.94 * limb_dim, 0.14 * limb_dim, 0.14 * limb_dim]
    } else if is_coop_green {
        [0.12 * limb_dim, 0.78 * limb_dim, 0.36 * limb_dim]
    } else if is_player {
        [0.08 * limb_dim, 0.48 * limb_dim, 0.98 * limb_dim]
    } else {
        [0.95 * limb_dim, 0.44 * limb_dim, 0.08 * limb_dim]
    };
    let hit = if puppet.is_boss {
        [1.0, 0.46, 0.16]
    } else {
        [1.0, 0.10, 0.10]
    };
    let inv = 1.0 - f;
    Color::new(
        (base[0] * inv + hit[0] * f).clamp(0.0, 1.0),
        (base[1] * inv + hit[1] * f).clamp(0.0, 1.0),
        (base[2] * inv + hit[2] * f).clamp(0.0, 1.0),
        alpha,
    )
}

fn draw_classic_impact_flashes(gs: &GameState, vp: &WorldViewport) {
    let size_mult = match gs.active_size_idx {
        0 => 0.04,
        1 => 0.5,
        _ => 1.0,
    };
    for fl in &gs.flashes {
        let alpha = (fl.life * 0.02).clamp(0.0, 1.0);
        let (sx, sy) = vp.to_screen(fl.pos);
        let grow = (size_mult * fl.life) * 0.2;
        let rx = (grow + 10.0) * vp.scale * 0.52;
        let ry = (grow + 5.0) * vp.scale * 0.52;
        let col = if fl.event_type == 1 {
            Color::new(1.0, 0.10, 0.10, alpha * 0.42)
        } else {
            Color::new(1.0, 0.60, 0.20, alpha * 0.34)
        };
        draw_ellipse(sx, sy, rx, ry, 0.0, col);
    }
}

fn draw_classic_star(cx: f32, cy: f32, outer_r: f32, inner_r: f32, rot: f32, fill: Color, ink: Color) {
    let mut pts = [(0.0f32, 0.0f32); 10];
    for i in 0..10 {
        let ang = rot + (i as f32) * (std::f32::consts::TAU / 10.0);
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        pts[i] = (cx + ang.cos() * r, cy + ang.sin() * r);
    }
    for i in 0..10 {
        let next = (i + 1) % 10;
        draw_triangle(
            vec2(cx, cy),
            vec2(pts[i].0, pts[i].1),
            vec2(pts[next].0, pts[next].1),
            fill,
        );
    }
    for i in 0..10 {
        let next = (i + 1) % 10;
        draw_line(pts[i].0, pts[i].1, pts[next].0, pts[next].1, 1.5, ink);
    }
}

fn draw_classic_dizzy_stars(
    head_pos: Vec3,
    neck_pos: Vec3,
    head_world_r: f32,
    spin_phase: f32,
    vp: &WorldViewport,
    alpha: f32,
) {
    let mut down = neck_pos.sub(head_pos).normalized();
    if down.len_sq() < 1e-4 {
        down = Vec3::new(0.0, -1.0, 0.0);
    }
    let up = down.scale(-1.0);
    let perp = Vec3::new(down.y, -down.x, 0.0);
    let center = head_pos.add(up.scale(head_world_r * 1.15));
    let rx = head_world_r * 1.32;
    let ry = head_world_r * 0.36;

    const N: usize = 5;
    let mut stars: [(f32, f32, f32, f32); N] = [(0.0, 0.0, 0.0, 0.0); N];
    for k in 0..N {
        let ang = spin_phase * std::f32::consts::TAU + (k as f32) * (std::f32::consts::TAU / N as f32);
        let wp = center
            .add(perp.scale(ang.cos() * rx))
            .add(up.scale(ang.sin() * ry));
        let (sx, sy) = vp.to_screen(wp);
        stars[k] = (ang.sin(), sx, sy, ang);
    }
    stars.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    let ink = Color::new(0.14, 0.10, 0.04, alpha);
    for (depth, sx, sy, ang) in stars {
        let scale = if depth >= 0.0 { 1.0 } else { 0.72 };
        let r_out = (head_world_r * 0.34 * vp.scale * scale).max(4.5);
        let r_in = r_out * 0.45;
        let fill = if depth >= 0.0 {
            Color::new(1.0, 0.88, 0.16, alpha)
        } else {
            Color::new(0.92, 0.64, 0.12, alpha * 0.88)
        };
        draw_classic_star(sx, sy, r_out, r_in, ang * 0.5, fill, ink);
    }
}

fn draw_classic_reflection(
    puppet: &Puppet,
    is_player: bool,
    vp: &WorldViewport,
    replay: bool,
    replay_offset: usize,
) {
    let (positions, colors, hit_cds): (Vec<Vec3>, Vec<[f32; 4]>, Vec<i32>) = if replay {
        puppet
            .replay_frame_at(replay_offset)
            .map(|f| (f.node_pos.clone(), f.node_color.clone(), f.node_hit_cooldown.clone()))
            .unwrap_or_default()
    } else {
        (
            puppet.nodes.iter().map(|n| n.pos).collect(),
            puppet.nodes.iter().map(|n| n.render_color).collect(),
            puppet.nodes.iter().map(|n| n.hit_cooldown).collect(),
        )
    };
    if positions.is_empty() {
        return;
    }

    // Sombra projetada exata
    let limb_r = puppet.nodes[puppet.torso_start].radius * vp.scale * 0.85;
    let shadow_col = Color::new(0.45, 0.47, 0.52, 0.14);
    for b in &puppet.bones {
        let pa = positions[b.a];
        let pb = positions[b.b];
        let ha = (pa.y - ARENA_MIN_Y).max(0.0);
        let hb = (pb.y - ARENA_MIN_Y).max(0.0);
        let sa = vp.to_screen(Vec3::new(pa.x + ha * 0.5, ARENA_MIN_Y + ha * 0.1, 0.0));
        let sb = vp.to_screen(Vec3::new(pb.x + hb * 0.5, ARENA_MIN_Y + hb * 0.1, 0.0));
        draw_line(sa.0, sa.1, sb.0, sb.1, limb_r * 1.1, shadow_col);
    }

    // Reflexo espelhado no chão com cor localizada por nó
    for b in &puppet.bones {
        let mut p0 = positions[b.a];
        let mut p1 = positions[b.b];
        p0.y = ARENA_MIN_Y - (p0.y - ARENA_MIN_Y) * 0.7;
        p1.y = ARENA_MIN_Y - (p1.y - ARENA_MIN_Y) * 0.7;
        let (x0, y0) = vp.to_screen(p0);
        let (x1, y1) = vp.to_screen(p1);
        let c0 = classic_node_color(puppet, b.a, &colors, &hit_cds, is_player, 0.22);
        let c1 = classic_node_color(puppet, b.b, &colors, &hit_cds, is_player, 0.22);
        draw_gradient_capsule(x0, y0, c0, x1, y1, c1, limb_r);
    }
    let mut ph = positions[0];
    ph.y = ARENA_MIN_Y - (ph.y - ARENA_MIN_Y) * 0.7;
    let (hx, hy) = vp.to_screen(ph);
    let ch = classic_node_color(puppet, 0, &colors, &hit_cds, is_player, 0.22);
    draw_circle(hx, hy, puppet.nodes[0].radius * vp.scale * 0.94, ch);
}

#[allow(clippy::too_many_arguments)]
fn draw_classic_puppet_pose(
    puppet: &Puppet,
    positions: &[Vec3],
    colors: &[[f32; 4]],
    hit_cds: &[i32],
    head_hit_cd: i32,
    spin_phase: f32,
    weapons: &[crate::weapon::Weapon],
    is_player: bool,
    vp: &WorldViewport,
    alpha: f32,
    is_ghost: bool,
) {
    if positions.is_empty() {
        return;
    }
    let ink = Color::new(0.08, 0.09, 0.12, alpha);
    let node_cols: Vec<Color> = (0..positions.len())
        .map(|i| classic_node_color(puppet, i, colors, hit_cds, is_player, alpha))
        .collect();

    let pts: Vec<(f32, f32)> = positions.iter().map(|p| vp.to_screen(*p)).collect();
    let limb_r = (puppet.nodes[puppet.torso_start].radius * vp.scale * 0.86).max(3.5);
    let head_r = (puppet.nodes[0].radius * vp.scale * 0.96).max(6.0);

    // Passada 1: Contorno tubular contínuo único (ZERO bolinhas!)
    if !is_ghost {
        for b in &puppet.bones {
            draw_capsule(pts[b.a].0, pts[b.a].1, pts[b.b].0, pts[b.b].1, limb_r + 2.5, ink);
        }
        draw_circle(pts[0].0, pts[0].1, head_r + 2.5, ink);
    }

    // Passada 2: Preenchimento tubular liso com GRADIENTE VERMELHO POR NÓ
    for b in &puppet.bones {
        draw_gradient_capsule(
            pts[b.a].0,
            pts[b.a].1,
            node_cols[b.a],
            pts[b.b].0,
            pts[b.b].1,
            node_cols[b.b],
            limb_r,
        );
    }
    draw_circle(pts[0].0, pts[0].1, head_r, node_cols[0]);
    if !is_ghost {
        draw_circle_lines(pts[0].0, pts[0].1, head_r + 1.0, 2.0, ink);
        if head_hit_cd > 0 {
            draw_classic_dizzy_stars(
                positions[0],
                positions[puppet.torso_start],
                puppet.nodes[0].radius,
                spin_phase,
                vp,
                alpha,
            );
        }
    }

    for w in weapons {
        let wpts: Vec<_> = w.points.iter().map(|p| p.pos).collect();
        if wpts.len() >= 2 && w.kind != WeaponKind::None {
            if w.kind == WeaponKind::Staff {
                let (hx, hy) = vp.to_screen(wpts[0]);
                let (tx, ty) = vp.to_screen(*wpts.last().unwrap());
                let dx = tx - hx;
                let dy = ty - hy;
                let len = (dx * dx + dy * dy).sqrt().max(1.0);
                let bx = hx - (dx / len) * (len * 0.56);
                let by = hy - (dy / len) * (len * 0.56);
                draw_line(bx, by, hx, hy, 4.0, ink);
            }
            for i in 0..(wpts.len() - 1) {
                let (x0, y0) = vp.to_screen(wpts[i]);
                let (x1, y1) = vp.to_screen(wpts[i + 1]);
                draw_line(x0, y0, x1, y1, if w.kind == WeaponKind::Staff { 4.0 } else { 3.0 }, ink);
            }
        }
    }
}
