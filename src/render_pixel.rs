//! Pipeline Pixel-Art 384×216 + Shader GLSL Bayer 4×4 + Stickmen Tubulares Lisos (zero bolinhas!)
//! + Gradiente vermelho localizado por nó atingido
//! + Estrelas giratórias na cabeça tonta
//! + Desfoque opcional por acúmulo de quadros.

mod stack;
pub(crate) use stack::portrait;
pub(crate) const STACK_SIZE: (i32, i32) = (stack::VIEW_W as i32,stack::VIEW_H as i32);
use std::cell::{Cell, RefCell, OnceCell};
use crate::video::VisualStyle;
use macroquad::prelude::*;

use crate::constants::*;
use crate::game::{AppScreen, GameState, MotionBlurMode};
use crate::physics::Vec3;
use crate::pixel_ui::PixelUi;
use crate::puppet::Puppet;
use crate::stages::{
    draw_stage_foreground_particles, StageBank, StageTheme, VirtualArenaRect, VIRT_H, VIRT_W,
};
use crate::weapon::WeaponKind;

const PIXEL_DITHER_VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying highp vec2 uv;
varying lowp vec4 color;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

const PIXEL_DITHER_FRAG: &str = r#"#version 100
precision highp float;

varying highp vec2 uv;
varying lowp vec4 color;

uniform sampler2D Texture;
uniform vec2 u_virt_res;
uniform float u_slowmo;
uniform float u_stack;

float bayer4(vec2 p) {
    vec2 m = mod(floor(p), 4.0);
    float x0 = mod(m.x, 2.0);
    float y0 = mod(m.y, 2.0);
    float x1 = floor(m.x * 0.5);
    float y1 = floor(m.y * 0.5);
    float m2_lo = mod(x0 + y0, 2.0) * 2.0 + y0;
    float m2_hi = mod(x1 + y1, 2.0) * 2.0 + y1;
    return (4.0 * m2_lo + m2_hi + 0.5) / 16.0;
}

void main() {
    vec2 pix = floor(uv * u_virt_res);
    vec2 snapped_uv = (pix + 0.5) / u_virt_res;
    vec3 c = texture2D(Texture, snapped_uv).rgb;

    // Clima suave de câmera lenta (idêntico ao motion-blur cinematográfico)
    if (u_slowmo > 0.01) {
        float luma = dot(c, vec3(0.299, 0.587, 0.114));
        vec3 drama = mix(vec3(luma), c, 0.86) * vec3(0.95, 0.97, 1.08);
        c = mix(c, drama, u_slowmo * 0.45);
    }

    // Direct colour for the stacked scene. Only the legacy filter adds grain.
    if (u_stack > 0.5) {
        gl_FragColor = vec4(c, 1.0);
        return;
    }
    // Dithering Bayer 4x4 sutil (mantém intacta a textura já rica do pixel_art.rs
    // e ditheriza suavemente os halos de luz, partículas e stickmen!)
    float b = bayer4(pix) - 0.5;
    float levels = 24.0;
    float peak = max(max(c.r, c.g), c.b);
    vec3 q = floor(clamp(c + b * 0.028, 0.0, 1.0) * levels + 0.5) / levels;
    c = mix(q, c, smoothstep(0.85, 1.0, peak) * 0.72);

    vec2 dv = snapped_uv - 0.5;
    float vig = 1.0 - dot(dv, dv) * (0.18 + u_slowmo * 0.24);
    c *= clamp(vig + b * 0.016, 0.68, 1.0);

    gl_FragColor = vec4(clamp(c, 0.0, 1.0), 1.0);
}
"#;

pub struct PixelRenderer {
    rt: RenderTarget,
    stack_rt: RenderTarget,
    stack_accum: RenderTarget,
    accum_rt: RenderTarget,
    accum_valid: Cell<bool>,
    last_stage: Cell<StageTheme>,
    dither_mat: Material,
    stages: OnceCell<StageBank>,
    stack: RefCell<stack::Scene>,
    last_style: Cell<VisualStyle>,
}

impl PixelRenderer {
    pub fn new() -> Self {
        let rt = render_target(VIRT_W as u32, VIRT_H as u32);
        rt.texture.set_filter(FilterMode::Nearest);
        let accum_rt = render_target(VIRT_W as u32, VIRT_H as u32);
        accum_rt.texture.set_filter(FilterMode::Nearest);

        let stack_rt = render_target(stack::VIEW_W as u32, stack::VIEW_H as u32);
        let stack_accum = render_target(stack::VIEW_W as u32, stack::VIEW_H as u32);
        stack_rt.texture.set_filter(FilterMode::Nearest);
        stack_accum.texture.set_filter(FilterMode::Nearest);

        let dither_mat = load_material(
            ShaderSource::Glsl {
                vertex: PIXEL_DITHER_VERT,
                fragment: PIXEL_DITHER_FRAG,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("u_virt_res", UniformType::Float2),
                    UniformDesc::new("u_slowmo", UniformType::Float1),
                    UniformDesc::new("u_stack", UniformType::Float1),
                ],
                ..Default::default()
            },
        )
        .expect("Falha ao compilar shader GLSL PIXEL_DITHER");

        Self {
            rt,
            stack_rt,
            stack_accum,
            accum_rt,
            accum_valid: Cell::new(false),
            last_stage: Cell::new(StageTheme::SanctuaryIsle),
            dither_mat,
            stages: OnceCell::new(),
            stack: RefCell::new(stack::Scene::new()),
            last_style: Cell::new(VisualStyle::Stack),
        }
    }

    pub fn lock_preview_angle(&self,degrees:Option<f32>){
        self.stack.borrow_mut().preview_angle=degrees;
    }

    pub fn screen_dest_rect() -> (f32, f32, f32, f32) {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / stack::VIEW_W as f32).min(sh / stack::VIEW_H as f32);
        let scale = if scale>=1. {scale.floor()} else {scale};
        let dw=stack::VIEW_W as f32*scale;
        let dh=stack::VIEW_H as f32*scale;
        (((sw-dw)*0.5).floor(),((sh-dh)*0.5).floor(),dw,dh)
    }

    fn legacy_rect() -> (f32, f32, f32, f32) {
        let sw=screen_width();
        let sh=screen_height();
        let scale = (sw / VIRT_W).min(sh / VIRT_H);
        let dw = VIRT_W * scale;
        let dh = VIRT_H * scale;
        let dx = (sw - dw) * 0.5;
        let dy = (sh - dh) * 0.5;
        (dx, dy, dw, dh)
    }

    pub fn render(
        &self,
        gs: &GameState,
        ui: &PixelUi,
        p1_pad_connected: bool,
        p2_pad_connected: bool,
    ) {
        let (rt,accum) = if gs.cfg.visual_style==VisualStyle::Stack {
            (&self.stack_rt,&self.stack_accum)
        } else {(&self.rt,&self.accum_rt)};
        let (vw,vh) = (rt.texture.width(),rt.texture.height());
        let t = get_time() as f32;
        let shake_x = (t * 73.0).sin() * gs.screen_shake * 0.65;
        let shake_y = (t * 91.0).cos() * gs.screen_shake * 0.65;
        let mut map = VirtualWorldMap::new(shake_x, shake_y);
        let arena_rect = map.arena_rect();

        if self.last_style.replace(gs.cfg.visual_style) != gs.cfg.visual_style || self.last_stage.get() != gs.cfg.stage {
            self.last_stage.set(gs.cfg.stage);
            self.accum_valid.set(false);
        }

        // PASSO 1: Cena pixel-art 384×216
        set_camera(&Camera2D {
            zoom: vec2(2.0 / vw, 2.0 / vh),
            target: vec2(vw * 0.5, vh * 0.5),
            render_target: Some(rt.clone()),
            ..Default::default()
        });

        clear_background(Color::new(0.02, 0.03, 0.06, 1.0));

        if gs.cfg.visual_style == VisualStyle::Stack {
            map.shake_x = shake_x.round();
            map.shake_y = shake_y.round();
            self.stack.borrow_mut().render(gs,t,&mut map);
        } else {
            // 1a. Cenário pixel-art rico + animações de fundo
            self.stages.get_or_init(||StageBank::bake_all(&VirtualWorldMap::new(0.0, 0.0).arena_rect())).draw_backdrop(gs.cfg.stage, &arena_rect, t);

            // 1b. Reflexo sutil no chão + sombra projetada exata
            for puppet in &gs.puppets {
                draw_stickman_reflection_and_shadow(puppet, &map, gs.replay_mode, gs.replay_offset);
            }

            // 1c. Rastros discretos (modo Simple ou Replay)
            let use_trails = gs.cfg.motion_blur != MotionBlurMode::Off;
            if use_trails && gs.trail_count > 0 {
                let base_off = if gs.replay_mode { gs.replay_offset } else { 0 };
                let max_alpha = if gs.cfg.motion_blur == MotionBlurMode::Simple || gs.replay_mode {
                    0.38
                } else {
                    0.22 // Sutil combinado ao accumulation blur em Nicer!
                };
                for step in (1..=gs.trail_count).rev() {
                    let frac = 1.0 - (step as f32 / (gs.trail_count as f32 + 1.0));
                    let ghost_alpha = frac * frac * max_alpha;
                    for puppet in &gs.puppets {
                        if let Some(frame) = puppet.replay_frame_at(base_off + step) {
                            let hcd = frame.node_hit_cooldown.first().copied().unwrap_or(0);
                            draw_smooth_stickman_pose(
                                puppet,
                                &frame.node_pos,
                                &frame.node_color,
                                &frame.node_hit_cooldown,
                                hcd,
                                frame.spin_phase,
                                frame.facing,
                                &frame.scarf_a,
                                &frame.scarf_b,
                                &frame.weapons,
                                puppet.team == 0,
                                gs.cfg.stage,
                                &map,
                                t,
                                ghost_alpha,
                                true,
                            );
                        }
                    }
                }
            }

            // 1d. Flashes de impacto expansivos originais
            draw_pixel_impact_flashes(gs, &map);

            // 1e. Stickmen principais — SILHUETA TUBULAR CONTÍNUA + RED HIT GRADIENT + ESTRELAS!
            for puppet in &gs.puppets {
                let pose = extract_display_pose(puppet, gs.replay_mode, gs.replay_offset);
                draw_smooth_stickman_pose(
                    puppet,
                    &pose.positions,
                    &pose.colors,
                    &pose.hit_cooldowns,
                    pose.head_hit_cooldown,
                    pose.spin_phase,
                    pose.facing,
                    &pose.scarf_a,
                    &pose.scarf_b,
                    &pose.weapons,
                    puppet.team == 0,
                    gs.cfg.stage,
                    &map,
                    t,
                    1.0,
                    false,
                );
            }

        }
        // 1f. Partículas de impacto + partículas ambiente
        if gs.screen == AppScreen::Playing || gs.cfg.visual_style != VisualStyle::Stack {
            draw_pixel_combat_particles(gs, &map);
        }
        if gs.cfg.visual_style != VisualStyle::Stack {
            draw_stage_foreground_particles(gs.cfg.stage, &arena_rect, t);
        }

        crate::relic::draw_event(gs, vw, vh);

        // Passagem opcional de acúmulo de quadros.
        let use_accum = gs.screen == AppScreen::Playing && gs.cfg.motion_blur == MotionBlurMode::Nicer
            && !gs.replay_mode
            && (gs.blur_scale < 0.995 || gs.time_scale < 0.995);

        let present_tex = if use_accum {
            set_camera(&Camera2D {
                zoom: vec2(2.0 / vw, 2.0 / vh),
                target: vec2(vw * 0.5, vh * 0.5),
                render_target: Some(accum.clone()),
                ..Default::default()
            });
            // `1.0 - (1.0 - blur_scale) * 0.99`
            let blend_alpha = if !self.accum_valid.get() {
                clear_background(Color::new(0.02, 0.03, 0.06, 1.0));
                1.0
            } else {
                (1.0 - (1.0 - gs.blur_scale) * 0.99).clamp(0.11, 1.0)
            };
            draw_texture_ex(
                &rt.texture,
                0.0,
                0.0,
                Color::new(1.0, 1.0, 1.0, blend_alpha),
                DrawTextureParams {
                    dest_size: Some(vec2(vw, vh)),
                    ..Default::default()
                },
            );
            self.accum_valid.set(true);
            &accum.texture
        } else {
            self.accum_valid.set(false);
            &rt.texture
        };

        // Render the stack interface into the *same* grid as the stage. Write
        // it after the history pass so text never accumulates with old frames.
        let native_ui = gs.cfg.visual_style == VisualStyle::Stack;
        let present_tex = if native_ui {
            if use_accum {
                set_camera(&Camera2D {
                    zoom: vec2(2. / vw, 2. / vh),
                    target: vec2(vw * 0.5, vh * 0.5),
                    render_target: Some(rt.clone()),
                    ..Default::default()
                });
                draw_texture(present_tex,0.,0.,WHITE);
            }
            self.overlays(gs,ui,&map,p1_pad_connected,p2_pad_connected,
                (0.,0.,vw,vh),(vw,vh));
            &rt.texture
        } else {
            present_tex
        };
        // PASSO 2: Upscale pixel-perfect NEAREST + Shader Bayer 4×4
        set_default_camera();
        clear_background(Color::new(0.02, 0.03, 0.05, 1.0));

        let slow_t = ((1.0 - gs.blur_scale) / (1.0 - SLOWMO_MIN_SCALE)).clamp(0.0, 1.0);
        self.dither_mat.set_uniform("u_virt_res", (vw, vh));
        self.dither_mat.set_uniform("u_slowmo", slow_t);
        self.dither_mat.set_uniform("u_stack", if gs.cfg.visual_style==VisualStyle::Stack {1.0_f32} else {0.0_f32});

        let (dx, dy, dw, dh) = if gs.cfg.visual_style==VisualStyle::Stack {
            Self::screen_dest_rect()
        } else {Self::legacy_rect()};
        gl_use_material(&self.dither_mat);
        draw_texture_ex(
            present_tex,
            dx,
            dy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
        gl_use_default_material();

        if !native_ui {
            self.overlays(gs,ui,&map,p1_pad_connected,p2_pad_connected,
                (dx,dy,dw,dh),(vw,vh));
        }
    }

    fn overlays(&self,gs:&GameState, ui:&PixelUi, map:&VirtualWorldMap,
        p1_pad_connected:bool,p2_pad_connected:bool,
        (dx,dy,dw,dh):(f32,f32,f32,f32), (vw,vh):(f32,f32)) {
        let stack = gs.cfg.visual_style == VisualStyle::Stack;
        let banner_scale = if stack { 1. } else { ((dw / 640.) * 1.4).round().max(2.) };
        for b in gs.banners.iter().filter(|_| gs.screen == AppScreen::Playing) {
            let (vx, vy) = map.to_virt(b.pos);
            let (sx, sy) = if stack {
                // Float hit callouts above the contact, even next to the stage edges.
                let inset = (ui.font.measure(&b.text, banner_scale).0 * 0.5 + 3.).min(dw * 0.5);
                (vx.clamp(inset, dw - inset).round(), (vy - 29.).clamp(54., dh - 12.).round())
            } else {
                (dx + (vx / vw) * dw, dy + (vy / vh) * dh)
            };
            let alpha = (b.life / 0.75).clamp(0.0, 1.0);
            ui.font.draw_centered_outlined(
                &b.text,
                sx,
                sy,
                banner_scale,
                Color::new(b.color[0], b.color[1], b.color[2], alpha),
                Color::new(0.04, 0.05, 0.09, alpha),
            );
        }

        match gs.screen {
            AppScreen::Menu => ui.draw_menu(gs, p1_pad_connected, p2_pad_connected, false),
            AppScreen::Playing => ui.draw_combat_hud(gs, p1_pad_connected, false),
        }
    }
}

struct VirtualWorldMap {
    camera: Option<stack::Camera>,
    origin_x: f32,
    origin_y: f32,
    scale: f32,
    shake_x: f32,
    shake_y: f32,
}

impl VirtualWorldMap {
    fn new(shake_x: f32, shake_y: f32) -> Self {
        let world_w = CAM_RIGHT - CAM_LEFT; // 200.0
        let world_h = CAM_TOP - CAM_BOTTOM; // 110.0
        let scale = ((VIRT_W - 24.0) / world_w).min((VIRT_H - 22.0) / world_h);
        let used_w = world_w * scale;
        let used_h = world_h * scale;
        Self {
            camera: None,
            origin_x: (VIRT_W - used_w) * 0.5,
            origin_y: (VIRT_H - used_h) * 0.5 - 4.0,
            scale,
            shake_x,
            shake_y,
        }
    }

    #[inline]
    fn to_virt(&self, p: Vec3) -> (f32, f32) {
        if let Some(camera) = self.camera {
            let (x,y) = camera.world(p);
            return (x - stack::VIEW_X as f32 + self.shake_x, y - stack::VIEW_Y as f32 + self.shake_y);
        }
        let vx = self.origin_x + (p.x - CAM_LEFT) * self.scale + self.shake_x;
        let vy = self.origin_y + (CAM_TOP - p.y) * self.scale + self.shake_y;
        (vx, vy)
    }

    fn arena_rect(&self) -> VirtualArenaRect {
        let (x0, y_top) = self.to_virt(Vec3::new(ARENA_MIN_X, ARENA_MAX_Y, 0.0));
        let (x1, y_floor) = self.to_virt(Vec3::new(ARENA_MAX_X, ARENA_MIN_Y, 0.0));
        VirtualArenaRect {
            x0,
            x1,
            y_top,
            y_floor,
        }
    }
}

struct DisplayPose {
    positions: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    hit_cooldowns: Vec<i32>,
    head_hit_cooldown: i32,
    spin_phase: f32,
    facing: f32,
    scarf_a: Vec<Vec3>,
    scarf_b: Vec<Vec3>,
    weapons: Vec<crate::weapon::Weapon>,
}

fn extract_display_pose(puppet: &Puppet, replay: bool, replay_offset: usize) -> DisplayPose {
    if replay {
        if let Some(frame) = puppet.replay_frame_at(replay_offset) {
            let hcd = frame.node_hit_cooldown.first().copied().unwrap_or(0);
            return DisplayPose {
                positions: frame.node_pos.clone(),
                colors: frame.node_color.clone(),
                hit_cooldowns: frame.node_hit_cooldown.clone(),
                head_hit_cooldown: hcd,
                spin_phase: frame.spin_phase,
                facing: frame.facing,
                scarf_a: frame.scarf_a.clone(),
                scarf_b: frame.scarf_b.clone(),
                weapons: frame.weapons.clone(),
            };
        }
    }
    DisplayPose {
        positions: puppet.nodes.iter().map(|n| n.pos).collect(),
        colors: puppet.nodes.iter().map(|n| n.render_color).collect(),
        hit_cooldowns: puppet.nodes.iter().map(|n| n.hit_cooldown).collect(),
        head_hit_cooldown: puppet.nodes.first().map(|n| n.hit_cooldown).unwrap_or(0),
        spin_phase: puppet.spin_phase,
        facing: puppet.facing,
        scarf_a: puppet.scarf_a_pts.clone(),
        scarf_b: puppet.scarf_b_pts.clone(),
        weapons: puppet.weapons.clone(),
    }
}

#[inline]
fn shade_rgb(base: [f32; 4], tint: [f32; 3], amount: f32, alpha: f32) -> Color {
    let inv = 1.0 - amount;
    Color::new(
        (base[0] * inv + tint[0] * amount).clamp(0.0, 1.0),
        (base[1] * inv + tint[1] * amount).clamp(0.0, 1.0),
        (base[2] * inv + tint[2] * amount).clamp(0.0, 1.0),
        alpha,
    )
}

/// Cor de exibição de cada nó.
/// Cada nó atingido acende vermelho vivo localmente e interpola suavemente pelos ossos adjacentes!
#[inline]
fn node_display_rgb(
    puppet: &Puppet,
    node_idx: usize,
    colors: &[[f32; 4]],
    hit_cooldowns: &[i32],
    is_player: bool,
) -> [f32; 4] {
    let raw = colors.get(node_idx).copied().unwrap_or([0.5, 0.5, 0.5, 1.0]);
    if puppet.is_ko() {
        return raw;
    }
    let cd = hit_cooldowns.get(node_idx).copied().unwrap_or(0);
    // `f = min((cd / 140.0) * 10.0, 1.0)`
    let f = ((cd as f32 / COOLDOWN_BODY as f32) * 10.0).clamp(0.0, 1.0);
    let limb_dim = if node_idx >= 5 { 0.88 } else { 1.0 };

    let bc = puppet
        .nodes
        .get(node_idx)
        .map(|n| n.base_color)
        .unwrap_or([1.0, 0.4, 0.0, 1.0]);
    let is_coop_green = bc[1] > bc[0] * 1.4 && bc[1] > bc[2] * 1.25;

    let base = if puppet.is_shadow {
        [0.12 * limb_dim, 0.14 * limb_dim, 0.20 * limb_dim]
    } else if puppet.is_boss {
        [0.92 * limb_dim, 0.16 * limb_dim, 0.14 * limb_dim]
    } else if is_coop_green {
        [0.14 * limb_dim, 0.82 * limb_dim, 0.38 * limb_dim]
    } else if is_player {
        [0.10 * limb_dim, 0.50 * limb_dim, 0.98 * limb_dim]
    } else {
        // Laranja clássico vibrante (ou cor de time multi-equipe)
        if bc[0] > 0.7 && bc[2] < 0.3 {
            [0.96 * limb_dim, 0.45 * limb_dim, 0.10 * limb_dim]
        } else {
            [bc[0], bc[1], bc[2]]
        }
    };

    // No Red Boss (já vermelho), o ponto atingido brilha laranja-incandescente para leitura clara!
    let hit_col = if puppet.is_boss {
        [1.0, 0.48, 0.16]
    } else {
        // Cor de impacto `(1.0, 0.1, 0.1)`!
        [1.0, 0.10, 0.10]
    };

    let inv = 1.0 - f;
    [
        (base[0] * inv + hit_col[0] * f).clamp(0.0, 1.0),
        (base[1] * inv + hit_col[1] * f).clamp(0.0, 1.0),
        (base[2] * inv + hit_col[2] * f).clamp(0.0, 1.0),
        1.0,
    ]
}

/// Desenha uma cápsula contínua (linha + extremidades com EXATAMENTE o mesmo raio)
/// sem deixar nenhuma emenda ou "bolinha" visível!
#[inline]
fn draw_capsule(x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, col: Color) {
    draw_line(x0, y0, x1, y1, radius * 2.0, col);
    draw_circle(x0, y0, radius, col);
    draw_circle(x1, y1, radius, col);
}

/// Cápsula tubular com GRADIENTE DE COR POR VÉRTICE em hardware OpenGL (`draw_mesh`),
/// Interpola suavemente do nó `a` para o nó `b`!
#[inline]
fn draw_gradient_capsule(
    x0: f32,
    y0: f32,
    c0: Color,
    x1: f32,
    y1: f32,
    c1: Color,
    radius: f32,
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    if len > 1e-4 {
        let px = -dy / len * radius;
        let py = dx / len * radius;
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
    draw_circle(x0, y0, radius, c0);
    draw_circle(x1, y1, radius, c1);
}

/// Reflexo suave no piso + sombra projetada exata
fn draw_stickman_reflection_and_shadow(
    puppet: &Puppet,
    map: &VirtualWorldMap,
    replay: bool,
    replay_offset: usize,
) {
    let pose = extract_display_pose(puppet, replay, replay_offset);
    if pose.positions.is_empty() {
        return;
    }

    // Sombra projetada no chão.
    let shadow_col = Color::new(0.03, 0.05, 0.09, 0.34);
    let limb_r = (puppet.nodes[puppet.torso_start].radius * map.scale * 0.72).max(1.2);
    for b in &puppet.bones {
        let pa = pose.positions[b.a];
        let pb = pose.positions[b.b];
        let ha = (pa.y - ARENA_MIN_Y).max(0.0);
        let hb = (pb.y - ARENA_MIN_Y).max(0.0);
        let sa = map.to_virt(Vec3::new(pa.x + ha * 0.5, ARENA_MIN_Y + ha * 0.1, 0.0));
        let sb = map.to_virt(Vec3::new(pb.x + hb * 0.5, ARENA_MIN_Y + hb * 0.1, 0.0));
        draw_line(sa.0, sa.1, sb.0, sb.1, limb_r * 1.4, shadow_col);
    }

    // Espelha a altura dos pontos abaixo do piso.
    let is_player = puppet.team == 0;
    let base_rgb = node_display_rgb(puppet, 0, &pose.colors, &pose.hit_cooldowns, is_player);
    let refl_col = Color::new(base_rgb[0], base_rgb[1], base_rgb[2], 0.14);
    for b in &puppet.bones {
        let mut p0 = pose.positions[b.a];
        let mut p1 = pose.positions[b.b];
        p0.y = ARENA_MIN_Y - (p0.y - ARENA_MIN_Y) * 0.55;
        p1.y = ARENA_MIN_Y - (p1.y - ARENA_MIN_Y) * 0.55;
        let (x0, y0) = map.to_virt(p0);
        let (x1, y1) = map.to_virt(p1);
        draw_line(x0, y0, x1, y1, limb_r * 1.6, refl_col);
    }
}

/// Estrelas giratórias indicam atordoamento.
fn draw_dizzy_stars_pixel(
    head_pos: Vec3,
    neck_pos: Vec3,
    head_world_r: f32,
    spin_phase: f32,
    map: &VirtualWorldMap,
    alpha: f32,
) {
    let mut down = neck_pos.sub(head_pos).normalized();
    if down.len_sq() < 1e-4 {
        down = Vec3::new(0.0, -1.0, 0.0);
    }
    let up = down.scale(-1.0);
    let perp = Vec3::new(down.y, -down.x, 0.0);

    // Faixa orbital de `0.7*r .. 1.4*r` acima da cabeça, largura `±r`
    let center = head_pos.add(up.scale(head_world_r * 1.18));
    let rx = head_world_r * 1.32;
    let ry = head_world_r * 0.38;

    // Aro orbital pontilhado sutil em dourado
    for k in 0..10 {
        let ang = (k as f32 / 10.0) * std::f32::consts::TAU + spin_phase * std::f32::consts::TAU;
        let wp = center
            .add(perp.scale(ang.cos() * rx))
            .add(up.scale(ang.sin() * ry));
        let (vx, vy) = map.to_virt(wp);
        draw_rectangle(
            vx.floor(),
            vy.floor(),
            1.0,
            1.0,
            Color::new(1.0, 0.86, 0.36, 0.42 * alpha),
        );
    }

    // 5 estrelas pixel-art giratórias (traseiras primeiro, dianteiras depois!)
    const STAR_COUNT: usize = 5;
    let mut stars: [(f32, f32, f32); STAR_COUNT] = [(0.0, 0.0, 0.0); STAR_COUNT];
    for k in 0..STAR_COUNT {
        let ang =
            spin_phase * std::f32::consts::TAU + (k as f32) * (std::f32::consts::TAU / STAR_COUNT as f32);
        let wp = center
            .add(perp.scale(ang.cos() * rx))
            .add(up.scale(ang.sin() * ry));
        let (vx, vy) = map.to_virt(wp);
        stars[k] = (ang.sin(), vx, vy);
    }
    stars.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    for (depth, vx, vy) in stars {
        let sx = vx.floor();
        let sy = vy.floor();
        let front = depth >= 0.0;
        let outline = Color::new(0.14, 0.09, 0.04, 0.95 * alpha);
        let gold = if front {
            Color::new(1.0, 0.90, 0.24, alpha)
        } else {
            Color::new(0.92, 0.64, 0.14, 0.88 * alpha)
        };
        let core = Color::new(1.0, 0.99, 0.86, alpha);

        if front {
            // Estrela pixel-art de 4 pontas brilhante com contorno nítido (5×5 px)
            draw_rectangle(sx - 2.0, sy - 1.0, 5.0, 3.0, outline);
            draw_rectangle(sx - 1.0, sy - 2.0, 3.0, 5.0, outline);
            draw_rectangle(sx - 2.0, sy, 5.0, 1.0, gold);
            draw_rectangle(sx, sy - 2.0, 1.0, 5.0, gold);
            draw_rectangle(sx, sy, 1.0, 1.0, core);
        } else {
            // Estrela de trás menor (3×3 px) para profundidade 3D da órbita!
            draw_rectangle(sx - 1.0, sy - 1.0, 3.0, 3.0, outline);
            draw_rectangle(sx - 1.0, sy, 3.0, 1.0, gold);
            draw_rectangle(sx, sy - 1.0, 1.0, 3.0, gold);
            draw_rectangle(sx, sy, 1.0, 1.0, core);
        }
    }
}

/// Desenha um Stickman com SILHUETA TUBULAR CONTÍNUA E LISA (zero bolinhas!)
/// + GRADIENTE VERMELHO LOCALIZADO POR NÓ
/// + ESTRELAS GIRATÓRIAS NA CABEÇA TONTA!
#[allow(clippy::too_many_arguments)]
fn draw_smooth_stickman_pose(
    puppet: &Puppet,
    positions: &[Vec3],
    colors: &[[f32; 4]],
    hit_cooldowns: &[i32],
    head_hit_cooldown: i32,
    spin_phase: f32,
    facing: f32,
    scarf_a: &[Vec3],
    scarf_b: &[Vec3],
    weapons: &[crate::weapon::Weapon],
    is_player: bool,
    stage: StageTheme,
    map: &VirtualWorldMap,
    time_s: f32,
    alpha: f32,
    is_ghost: bool,
) {
    if positions.is_empty() {
        return;
    }

    let key_tint = stage.key_light_tint();
    let shadow_tint = stage.shadow_tint();

    // Calcula cor individual de CADA um dos 17 nós (vermelho vivo apenas nos pontos atingidos!)
    let node_rgb: Vec<[f32; 4]> = (0..positions.len())
        .map(|i| node_display_rgb(puppet, i, colors, hit_cooldowns, is_player))
        .collect();
    let node_shadow: Vec<Color> = node_rgb
        .iter()
        .map(|&rgb| shade_rgb(rgb, shadow_tint, 0.42, alpha))
        .collect();
    let node_mid: Vec<Color> = node_rgb
        .iter()
        .map(|&rgb| Color::new(rgb[0], rgb[1], rgb[2], alpha))
        .collect();
    let node_lit: Vec<Color> = node_rgb
        .iter()
        .map(|&rgb| shade_rgb(rgb, key_tint, 0.38, alpha))
        .collect();

    let outline_col = Color::new(0.07, 0.09, 0.14, alpha);

    // Converte todas as posições para espaço virtual 480×270 uma vez só
    let pts: Vec<(f32, f32)> = positions.iter().map(|p| map.to_virt(*p)).collect();

    // Raio uniforme de tubo dos membros (exatamente como o stickman liso do original!)
    let limb_r = (puppet.nodes[puppet.torso_start].radius * map.scale * 0.88).max(1.7);
    let head_r = (puppet.nodes[0].radius * map.scale * 0.96).max(3.0);
    let outline_pad = 1.05;

    // Paleta de tecido da faixa ninja (alinhada aos retratos do HUD e ao mockup!)
    let (hb_dark, hb_mid, hb_hi) = ninja_headband_palette(puppet, is_player, alpha);

    // -----------------------------------------------------------------------
    // PASSADA 0: DUAS PONTAS VERLET DA FAIXA NINJA (atrás do corpo/cabeça!)
    // -----------------------------------------------------------------------
    let ribbon_w = (head_r * 0.34).clamp(1.25, 2.9);
    if scarf_b.len() >= 2 {
        draw_scarf_ribbon(
            scarf_b,
            ribbon_w * 0.86,
            hb_dark,
            hb_mid,
            hb_hi,
            outline_col,
            map,
            is_ghost,
        );
    }
    if scarf_a.len() >= 2 {
        draw_scarf_ribbon(
            scarf_a,
            ribbon_w,
            hb_dark,
            hb_mid,
            hb_hi,
            outline_col,
            map,
            is_ghost,
        );
    }

    // -----------------------------------------------------------------------
    // PASSADA 1: SILHUETA ÚNICA DE CONTORNO ESCURO (une todos os tubos sem emendas!)
    // -----------------------------------------------------------------------
    if !is_ghost {
        for b in &puppet.bones {
            let (x0, y0) = pts[b.a];
            let (x1, y1) = pts[b.b];
            draw_capsule(x0, y0, x1, y1, limb_r + outline_pad, outline_col);
        }
        draw_circle(pts[0].0, pts[0].1, head_r + outline_pad, outline_col);
    }

    // -----------------------------------------------------------------------
    // PASSADA 2: PREENCHIMENTO TUBULAR COM GRADIENTE POR NÓ (SOMBRA BASE)
    // -----------------------------------------------------------------------
    for b in &puppet.bones {
        let (x0, y0) = pts[b.a];
        let (x1, y1) = pts[b.b];
        draw_gradient_capsule(x0, y0, node_shadow[b.a], x1, y1, node_shadow[b.b], limb_r);
    }
    draw_circle(pts[0].0, pts[0].1, head_r, node_shadow[0]);

    // -----------------------------------------------------------------------
    // PASSADA 3: COR PRINCIPAL POR NÓ DESLOCADA PARA LUZ (CEL SHADING + RED BRUISE!)
    // -----------------------------------------------------------------------
    let mid_r = (limb_r - 0.32).max(1.0);
    for b in &puppet.bones {
        let (x0, y0) = pts[b.a];
        let (x1, y1) = pts[b.b];
        draw_gradient_capsule(
            x0 - 0.35,
            y0 - 0.35,
            node_mid[b.a],
            x1 - 0.35,
            y1 - 0.35,
            node_mid[b.b],
            mid_r,
        );
    }

    // -----------------------------------------------------------------------
    // PASSADA 4: HIGHLIGHT CONTÍNUO + CABEÇA LISA POR CIMA DO PESCOÇO
    // -----------------------------------------------------------------------
    if !is_ghost {
        let hi_r = (limb_r * 0.32).max(0.62);
        for b in &puppet.bones {
            let (x0, y0) = pts[b.a];
            let (x1, y1) = pts[b.b];
            draw_gradient_capsule(
                x0 - 0.62,
                y0 - 0.62,
                node_lit[b.a],
                x1 - 0.62,
                y1 - 0.62,
                node_lit[b.b],
                hi_r,
            );
        }
    }
    // Cabeça desenhada por cima dos ossos usando node_mid[0] (fica vermelha ao levar headshot!)
    draw_circle(pts[0].0, pts[0].1, head_r, node_shadow[0]);
    draw_circle(
        pts[0].0 - 0.4,
        pts[0].1 - 0.4,
        (head_r - 0.35).max(2.0),
        node_mid[0],
    );
    if !is_ghost {
        draw_circle(
            pts[0].0 - head_r * 0.32,
            pts[0].1 - head_r * 0.36,
            head_r * 0.34,
            node_lit[0],
        );

        // Faixa ninja envolta na testa + nó traseiro + olhos expressivos!
        draw_ninja_headband_and_eyes(
            puppet,
            positions[0],
            positions[puppet.torso_start],
            head_r,
            facing,
            head_hit_cooldown,
            spin_phase,
            hb_dark,
            hb_mid,
            hb_hi,
            outline_col,
            map,
            alpha,
        );

        // ESTRELAS GIRATÓRIAS NA CABEÇA QUANDO TONTO!
        if head_hit_cooldown > 0 {
            draw_dizzy_stars_pixel(
                positions[0],
                positions[puppet.torso_start],
                puppet.nodes[0].radius,
                spin_phase,
                map,
                alpha,
            );
        }
    }

    // -----------------------------------------------------------------------
    // PASSADA 5: ARMAS FÍSICAS (tão limpas quanto o chicote da foto Level 11!)
    // -----------------------------------------------------------------------
    for w in weapons {
        let wpts: Vec<_> = w.points.iter().map(|p| p.pos).collect();
        if wpts.len() >= 2 {
            draw_pixel_weapon(
                w.kind,
                &wpts,
                puppet.headband_color,
                map,
                w.nunchaku_chain_links,
                time_s,
                alpha,
                is_ghost,
            );
        }
    }
}

/// Paleta de 3 tons (sombra, principal, brilho) da faixa ninja sincronizada ao HUD.
fn ninja_headband_palette(puppet: &Puppet, is_player: bool, alpha: f32) -> (Color, Color, Color) {
    if puppet.is_ko() {
        return (
            Color::new(0.24, 0.26, 0.31, alpha),
            Color::new(0.36, 0.38, 0.44, alpha),
            Color::new(0.54, 0.56, 0.62, alpha),
        );
    }
    let bc = puppet
        .nodes
        .first()
        .map(|n| n.base_color)
        .unwrap_or([0.5, 0.5, 0.5, 1.0]);
    let is_coop_green = bc[1] > bc[0] * 1.4 && bc[1] > bc[2] * 1.25;
    let rgb = if puppet.is_boss {
        [0.98, 0.80, 0.20]
    } else if puppet.is_shadow {
        if is_player {
            [0.14, 0.72, 0.98]
        } else {
            [0.88, 0.16, 0.24]
        }
    } else if is_coop_green {
        [0.10, 0.60, 0.30]
    } else if is_player {
        [0.08, 0.36, 0.84]
    } else {
        let hc = puppet.headband_color;
        if hc[0] > 0.85 && hc[1] > 0.35 && hc[1] < 0.60 && hc[2] < 0.25 {
            [0.84, 0.26, 0.08]
        } else {
            [hc[0], hc[1], hc[2]]
        }
    };
    let dark = Color::new(rgb[0] * 0.55, rgb[1] * 0.52, rgb[2] * 0.60, alpha);
    let mid = Color::new(rgb[0], rgb[1], rgb[2], alpha);
    let hi = Color::new(
        (rgb[0] * 0.65 + 0.35).min(1.0),
        (rgb[1] * 0.65 + 0.35).min(1.0),
        (rgb[2] * 0.65 + 0.35).min(1.0),
        alpha,
    );
    (dark, mid, hi)
}

/// Desenha uma fita Verlet afilada com contorno escuro e dobra iluminada.
#[allow(clippy::too_many_arguments)]
fn draw_scarf_ribbon(
    pts: &[Vec3],
    base_half_w: f32,
    hb_dark: Color,
    hb_mid: Color,
    hb_hi: Color,
    outline_col: Color,
    map: &VirtualWorldMap,
    is_ghost: bool,
) {
    if pts.len() < 2 {
        return;
    }
    let vpts: Vec<(f32, f32)> = pts.iter().map(|p| map.to_virt(*p)).collect();
    let n = (vpts.len() - 1) as f32;

    let width_at = |idx: usize| -> f32 {
        let t = (idx as f32) / n;
        let profile = if t < 0.45 {
            0.90 + t * 0.42
        } else {
            (1.09 - (t - 0.45) * 1.10).max(0.32)
        };
        (base_half_w * profile).max(0.55)
    };

    if !is_ghost {
        for i in 0..(vpts.len() - 1) {
            let (x0, y0) = vpts[i];
            let (x1, y1) = vpts[i + 1];
            let w0 = width_at(i) + 0.85;
            let w1 = width_at(i + 1) + 0.85;
            draw_tapered_quad(x0, y0, w0, x1, y1, w1, outline_col);
            draw_circle(x0, y0, w0 * 0.92, outline_col);
        }
        if let Some(&(lx, ly)) = vpts.last() {
            draw_circle(lx, ly, width_at(vpts.len() - 1) + 0.70, outline_col);
        }
    }

    for i in 0..(vpts.len() - 1) {
        let (x0, y0) = vpts[i];
        let (x1, y1) = vpts[i + 1];
        let w0 = width_at(i);
        let w1 = width_at(i + 1);
        draw_tapered_quad(x0, y0, w0, x1, y1, w1, hb_dark);
        draw_tapered_quad(
            x0,
            y0 - 0.25,
            (w0 * 0.82).max(0.45),
            x1,
            y1 - 0.25,
            (w1 * 0.82).max(0.45),
            hb_mid,
        );
        if !is_ghost {
            draw_line(x0, y0 - w0 * 0.45, x1, y1 - w1 * 0.45, 0.75, hb_hi);
        }
    }
}

/// Quad afilado entre dois pontos com meias-larguras distintas (para fitas, lâminas e chamas).
fn draw_tapered_quad(x0: f32, y0: f32, w0: f32, x1: f32, y1: f32, w1: f32, col: Color) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-4 {
        draw_circle(x0, y0, w0.max(w1), col);
        return;
    }
    let nx = -dy / len;
    let ny = dx / len;
    let a = vec2(x0 + nx * w0, y0 + ny * w0);
    let b = vec2(x0 - nx * w0, y0 - ny * w0);
    let c = vec2(x1 - nx * w1, y1 - ny * w1);
    let d = vec2(x1 + nx * w1, y1 + ny * w1);
    draw_triangle(a, b, c, col);
    draw_triangle(a, c, d, col);
}

/// Faixa ninja na testa + nó traseiro + olhos expressivos (normal / tonto / KO).
#[allow(clippy::too_many_arguments)]
fn draw_ninja_headband_and_eyes(
    puppet: &Puppet,
    head_pos: Vec3,
    neck_pos: Vec3,
    head_r: f32,
    facing: f32,
    head_hit_cooldown: i32,
    spin_phase: f32,
    hb_dark: Color,
    hb_mid: Color,
    hb_hi: Color,
    outline_col: Color,
    map: &VirtualWorldMap,
    alpha: f32,
) {
    let r = puppet.nodes[0].radius;
    let (hx, hy) = map.to_virt(head_pos);

    let mut up = head_pos.sub(neck_pos).normalized();
    if up.len_sq() < 1e-4 {
        up = Vec3::new(0.0, 1.0, 0.0);
    }
    let mut right = Vec3::new(up.y, -up.x, 0.0);
    if right.x < 0.0 {
        right = right.scale(-1.0);
    }
    let fwd = right.scale(facing);
    let back_dir = right.scale(-facing);

    // 1. Tira da faixa ninja cruzando a testa acima dos olhos (corda exata dentro do círculo!)
    let band_y0: f32 = 0.16;
    let band_y1: f32 = 0.45;
    let rc = r * 0.91;
    let hx0 = rc * (1.0 - band_y0 * band_y0).max(0.0).sqrt();
    let hx1 = rc * (1.0 - band_y1 * band_y1).max(0.0).sqrt();

    let bl = map.to_virt(head_pos.sub(right.scale(hx0)).add(up.scale(rc * band_y0)));
    let br = map.to_virt(head_pos.add(right.scale(hx0)).add(up.scale(rc * band_y0)));
    let tl = map.to_virt(head_pos.sub(right.scale(hx1)).add(up.scale(rc * band_y1)));
    let tr = map.to_virt(head_pos.add(right.scale(hx1)).add(up.scale(rc * band_y1)));

    let p_bl = vec2(bl.0, bl.1);
    let p_br = vec2(br.0, br.1);
    let p_tl = vec2(tl.0, tl.1);
    let p_tr = vec2(tr.0, tr.1);
    draw_triangle(p_bl, p_br, p_tr, hb_mid);
    draw_triangle(p_bl, p_tr, p_tl, hb_mid);

    let ml = vec2((bl.0 + tl.0) * 0.5, (bl.1 + tl.1) * 0.5);
    let mr = vec2((br.0 + tr.0) * 0.5, (br.1 + tr.1) * 0.5);
    draw_triangle(p_bl, p_br, mr, hb_dark);
    draw_triangle(p_bl, mr, ml, hb_dark);

    draw_line(
        tl.0 * 0.78 + bl.0 * 0.22,
        tl.1 * 0.78 + bl.1 * 0.22,
        tr.0 * 0.78 + br.0 * 0.22,
        tr.1 * 0.78 + br.1 * 0.22,
        0.75,
        hb_hi,
    );
    let border_w = (head_r * 0.12).clamp(0.8, 1.25);
    draw_line(bl.0, bl.1, br.0, br.1, border_w, outline_col);
    draw_line(tl.0, tl.1, tr.0, tr.1, border_w * 0.9, outline_col);

    // Contorno circular externo da cabeça redesenhado por cima para arrematar a faixa com perfeição
    draw_circle_lines(hx, hy, head_r + 0.35, 1.15, outline_col);

    // 2. Nó traseiro da faixa preso na nuca (`knot`, mesma âncora das pontas Verlet!)
    let knot_w = head_pos.add(back_dir.scale(r * 0.92)).add(up.scale(r * 0.16));
    let (kx, ky) = map.to_virt(knot_w);
    let knot_r = (head_r * 0.27).clamp(1.2, 2.8);
    draw_circle(kx, ky, knot_r + 0.85, outline_col);
    draw_circle(kx, ky, knot_r, hb_mid);
    draw_circle(kx - 0.3, ky - 0.3, knot_r * 0.45, hb_hi);

    // 3. Olhos expressivos logo abaixo da borda da faixa, voltados para `facing`!
    let eye_back_w = head_pos.add(fwd.scale(r * 0.12)).add(up.scale(r * -0.02));
    let eye_front_w = head_pos.add(fwd.scale(r * 0.56)).add(up.scale(r * -0.02));
    let (eb_x, eb_y) = map.to_virt(eye_back_w);
    let (ef_x, ef_y) = map.to_virt(eye_front_w);

    let (up_x, up_y) = {
        let p = map.to_virt(head_pos.add(up.scale(r)));
        let dx = p.0 - hx;
        let dy = p.1 - hy;
        let l = (dx * dx + dy * dy).sqrt().max(1e-4);
        (dx / l, dy / l)
    };
    let (fw_x, fw_y) = {
        let p = map.to_virt(head_pos.add(fwd.scale(r)));
        let dx = p.0 - hx;
        let dy = p.1 - hy;
        let l = (dx * dx + dy * dy).sqrt().max(1e-4);
        (dx / l, dy / l)
    };

    if puppet.is_ko() {
        let s = (head_r * 0.19).clamp(0.95, 2.2);
        let x_col = Color::new(0.06, 0.08, 0.12, alpha);
        let x_hi = Color::new(0.86, 0.88, 0.92, alpha * 0.75);
        for &(ex, ey) in &[(eb_x, eb_y), (ef_x, ef_y)] {
            draw_line(ex - s, ey - s, ex + s, ey + s, 1.5, x_hi);
            draw_line(ex + s, ey - s, ex - s, ey + s, 1.5, x_hi);
            draw_line(ex - s, ey - s, ex + s, ey + s, 0.95, x_col);
            draw_line(ex + s, ey - s, ex - s, ey + s, 0.95, x_col);
        }
    } else if head_hit_cooldown > 0 {
        let er = (head_r * 0.22).clamp(1.15, 2.6);
        let sclera = Color::new(1.0, 0.97, 0.78, alpha);
        let pupil_ang = spin_phase * std::f32::consts::TAU * 2.0;
        for (idx, &(ex, ey)) in [(eb_x, eb_y), (ef_x, ef_y)].iter().enumerate() {
            let r_here = if idx == 0 { er } else { er * 0.88 };
            draw_circle(ex, ey, r_here + 0.7, outline_col);
            draw_circle(ex, ey, r_here, sclera);
            let a = pupil_ang + (idx as f32) * 1.9;
            let px = ex + a.cos() * (r_here * 0.35);
            let py = ey + a.sin() * (r_here * 0.35);
            draw_circle(px, py, (r_here * 0.42).max(0.55), outline_col);
        }
    } else {
        let eye_col = if puppet.is_shadow {
            Color::new(1.0, 0.26, 0.24, alpha)
        } else if puppet.is_boss {
            Color::new(1.0, 0.92, 0.34, alpha)
        } else {
            Color::new(0.98, 0.99, 1.0, alpha)
        };

        if head_r < 4.5 {
            draw_rectangle(
                (eb_x - 1.0).floor(),
                (eb_y - 1.0).floor(),
                2.6,
                2.2,
                outline_col,
            );
            draw_rectangle(
                (ef_x - 0.8).floor(),
                (ef_y - 1.0).floor(),
                2.2,
                2.2,
                outline_col,
            );
            draw_rectangle(eb_x.floor(), eb_y.floor(), 1.3, 1.1, eye_col);
            draw_rectangle(ef_x.floor(), ef_y.floor(), 1.1, 1.1, eye_col);
        } else {
            let slit_w = (head_r * 0.28).clamp(1.6, 3.2);
            draw_line(
                eb_x - fw_x * (head_r * 0.16),
                eb_y - fw_y * (head_r * 0.16),
                ef_x + fw_x * (head_r * 0.16),
                ef_y + fw_y * (head_r * 0.16),
                slit_w,
                outline_col,
            );

            let ew_b = head_r * 0.22;
            let eh_b = head_r * 0.14;
            let b_outer_top = vec2(
                eb_x - fw_x * ew_b + up_x * (eh_b * 0.95),
                eb_y - fw_y * ew_b + up_y * (eh_b * 0.95),
            );
            let b_outer_bot = vec2(
                eb_x - fw_x * (ew_b * 0.70) - up_x * (eh_b * 0.75),
                eb_y - fw_y * (ew_b * 0.70) - up_y * (eh_b * 0.75),
            );
            let b_inner_mid = vec2(
                eb_x + fw_x * (ew_b * 0.95) - up_x * (eh_b * 0.22),
                eb_y + fw_y * (ew_b * 0.95) - up_y * (eh_b * 0.22),
            );
            let b_inner_top = vec2(
                eb_x + fw_x * (ew_b * 0.85) + up_x * (eh_b * 0.35),
                eb_y + fw_y * (ew_b * 0.85) + up_y * (eh_b * 0.35),
            );
            draw_triangle(b_outer_top, b_outer_bot, b_inner_mid, eye_col);
            draw_triangle(b_outer_top, b_inner_mid, b_inner_top, eye_col);

            let ew_f = head_r * 0.18;
            let eh_f = head_r * 0.14;
            let f_outer_top = vec2(
                ef_x + fw_x * ew_f + up_x * (eh_f * 0.95),
                ef_y + fw_y * ew_f + up_y * (eh_f * 0.95),
            );
            let f_outer_bot = vec2(
                ef_x + fw_x * (ew_f * 0.65) - up_x * (eh_f * 0.75),
                ef_y + fw_y * (ew_f * 0.65) - up_y * (eh_f * 0.75),
            );
            let f_inner_mid = vec2(
                ef_x - fw_x * (ew_f * 0.95) - up_x * (eh_f * 0.22),
                ef_y - fw_y * (ew_f * 0.95) - up_y * (eh_f * 0.22),
            );
            let f_inner_top = vec2(
                ef_x - fw_x * (ew_f * 0.85) + up_x * (eh_f * 0.35),
                ef_y - fw_y * (ew_f * 0.85) + up_y * (eh_f * 0.35),
            );
            draw_triangle(f_outer_top, f_outer_bot, f_inner_mid, eye_col);
            draw_triangle(f_outer_top, f_inner_mid, f_inner_top, eye_col);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_pixel_weapon(
    kind: WeaponKind,
    pts: &[Vec3],
    accent: [f32; 4],
    map: &VirtualWorldMap,
    nunchaku_links: usize,
    time_s: f32,
    alpha: f32,
    is_ghost: bool,
) {
    let dark = Color::new(0.06, 0.08, 0.14, alpha);
    match kind {
        WeaponKind::None => {}
        WeaponKind::Chain => {
            for i in 0..(pts.len() - 1) {
                let (x0, y0) = map.to_virt(pts[i]);
                let (x1, y1) = map.to_virt(pts[i + 1]);
                if !is_ghost {
                    draw_line(x0, y0, x1, y1, 2.7, dark);
                }
                let col = if i % 2 == 0 {
                    Color::new(0.80, 0.88, 0.96, alpha)
                } else {
                    Color::new(0.46, 0.54, 0.66, alpha)
                };
                draw_line(x0, y0, x1, y1, 1.4, col);
            }
            let (tx, ty) = map.to_virt(*pts.last().unwrap());
            if !is_ghost {
                draw_circle(tx, ty, 3.0, dark);
            }
            draw_circle(tx, ty, 2.1, Color::new(0.62, 0.70, 0.82, alpha));
            draw_circle(tx - 0.5, ty - 0.5, 0.9, Color::new(0.92, 0.96, 1.0, alpha));
        }
        WeaponKind::Whip => {
            let n = (pts.len() - 1).max(1) as f32;
            for i in 0..(pts.len() - 1) {
                let t = i as f32 / n;
                let (x0, y0) = map.to_virt(pts[i]);
                let (x1, y1) = map.to_virt(pts[i + 1]);
                let w = ((1.0 - t * 0.58) * 2.0).max(0.85);
                if !is_ghost {
                    draw_line(x0, y0, x1, y1, w + 0.9, dark);
                }
                let col = if i == 0 {
                    Color::new(0.46, 0.25, 0.12, alpha)
                } else if i + 2 >= pts.len() {
                    Color::new(0.92, 0.28, 0.22, alpha)
                } else {
                    Color::new(0.76, 0.48, 0.26, alpha)
                };
                draw_line(x0, y0, x1, y1, w * 0.78, col);
            }
        }
        WeaponKind::Nunchaku => {
            for i in 0..(pts.len() - 1) {
                let (x0, y0) = map.to_virt(pts[i]);
                let (x1, y1) = map.to_virt(pts[i + 1]);
                let is_rod = i == 0 || i >= nunchaku_links + 1;
                if is_rod {
                    if !is_ghost {
                        draw_capsule(x0, y0, x1, y1, 1.9, dark);
                    }
                    draw_capsule(x0, y0, x1, y1, 1.2, Color::new(0.66, 0.36, 0.16, alpha));
                    draw_line(
                        x0 - 0.3,
                        y0 - 0.3,
                        x1 - 0.3,
                        y1 - 0.3,
                        0.75,
                        Color::new(0.92, 0.64, 0.32, alpha),
                    );
                    if !is_ghost {
                        draw_circle(x1, y1, 1.15, Color::new(0.78, 0.84, 0.92, alpha));
                    }
                } else {
                    if !is_ghost {
                        draw_line(x0, y0, x1, y1, 1.9, dark);
                    }
                    draw_line(x0, y0, x1, y1, 1.0, Color::new(0.84, 0.90, 0.98, alpha));
                }
            }
        }
        WeaponKind::Sword => {
            // KATANA DE ENERGIA COM CHAMAS CIANO (inspirada no Ninja Azul do mockup!)
            let vpts: Vec<(f32, f32)> = pts.iter().map(|p| map.to_virt(*p)).collect();
            let (hx0, hy0) = vpts[0];
            let (hx1, hy1) = vpts[1];
            let (gdx, gdy) = {
                let dx = hx1 - hx0;
                let dy = hy1 - hy0;
                let l = (dx * dx + dy * dy).sqrt().max(1e-4);
                (dx / l, dy / l)
            };
            let (px, py) = (-gdy, gdx);

            let blade = &vpts[1..];
            if blade.len() >= 2 {
                // Aura ciano envolvente ao redor da lâmina inteira
                let aura_outer = Color::new(0.05, 0.62, 1.0, 0.28 * alpha);
                let aura_mid = Color::new(0.14, 0.84, 1.0, 0.44 * alpha);
                let aura_inner = Color::new(0.55, 0.95, 1.0, 0.50 * alpha);
                for i in 0..(blade.len() - 1) {
                    let (x0, y0) = blade[i];
                    let (x1, y1) = blade[i + 1];
                    draw_capsule(x0, y0, x1, y1, 4.4, aura_outer);
                    draw_capsule(x0, y0, x1, y1, 2.9, aura_mid);
                    draw_capsule(x0, y0, x1, y1, 2.0, aura_inner);
                }

                // Chamas espirituais contínuas e orgânicas envolvendo a lâmina (como no mockup!)
                if !is_ghost {
                    let segs = blade.len() - 1;
                    let flame_count = 13usize;
                    for fi in 0..flame_count {
                        let u = 0.06 + (fi as f32 / (flame_count as f32 - 1.0)) * 0.94;
                        let pos_f = u * (segs as f32);
                        let si = (pos_f.floor() as usize).min(segs - 1);
                        let frac = pos_f - (si as f32);
                        let bx = blade[si].0 + (blade[si + 1].0 - blade[si].0) * frac;
                        let by = blade[si].1 + (blade[si + 1].1 - blade[si].1) * frac;
                        let seg_dx = blade[si + 1].0 - blade[si].0;
                        let seg_dy = blade[si + 1].1 - blade[si].1;
                        let seg_l = (seg_dx * seg_dx + seg_dy * seg_dy).sqrt().max(1e-4);
                        let bdx = seg_dx / seg_l;
                        let bdy = seg_dy / seg_l;

                        let phase = time_s * 12.0 + (fi as f32) * 1.47;
                        let wave = phase.sin();
                        let wave2 = (time_s * 18.5 - (fi as f32) * 2.13).cos();
                        let side_sign = if fi % 2 == 0 { 1.0 } else { -0.75 };

                        // Línguas mais cheias e levemente inclinadas para cima + trás da ponta
                        let body_weight = 0.72 + 0.45 * (u * std::f32::consts::PI).sin() + 0.40 * u;
                        let h = (2.8 + (wave * 0.5 + 0.5) * 4.4) * body_weight;
                        let drift_x = -bdx * (1.2 + u * 1.8) + px * side_sign * (0.9 + 0.6 * wave2);
                        let drift_y = -bdy * 0.8 - h;
                        let fx = bx + drift_x;
                        let fy = by + drift_y;

                        let flame_deep = Color::new(0.06, 0.56, 1.0, (0.62 + 0.18 * wave.abs()) * alpha);
                        let flame_bright = Color::new(0.24, 0.88, 1.0, (0.80 + 0.15 * wave.abs()) * alpha);
                        let flame_core = Color::new(0.80, 0.98, 1.0, 0.88 * alpha);

                        draw_tapered_quad(bx, by, 2.35, fx, fy, 0.45, flame_deep);
                        draw_tapered_quad(
                            bx,
                            by,
                            1.65,
                            bx + drift_x * 0.78,
                            by + drift_y * 0.78,
                            0.35,
                            flame_bright,
                        );
                        draw_tapered_quad(
                            bx,
                            by,
                            0.95,
                            bx + drift_x * 0.52,
                            by + drift_y * 0.52,
                            0.25,
                            flame_core,
                        );

                        if (fi + (time_s * 10.0) as usize) % 4 == 0 {
                            draw_rectangle(
                                (fx + wave * 0.9).floor(),
                                (fy - 1.4 - (wave2 * 0.5 + 0.5) * 1.5).floor(),
                                1.2,
                                1.2,
                                Color::new(0.68, 0.96, 1.0, 0.85 * alpha),
                            );
                        }
                    }
                }

                // Lâmina física com presença forte: contorno escuro + gume ciano + núcleo branco-gelo
                let blade_segs = blade.len() - 1;
                for i in 0..blade_segs {
                    let t0 = i as f32 / blade_segs as f32;
                    let t1 = (i + 1) as f32 / blade_segs as f32;
                    let (x0, y0) = blade[i];
                    let (x1, y1) = blade[i + 1];
                    let w0 = 1.72 - t0 * 0.42;
                    let w1 = 1.72 - t1 * 0.42;
                    if !is_ghost {
                        draw_tapered_quad(x0, y0, w0 + 0.85, x1, y1, w1 + 0.85, dark);
                    }
                    draw_tapered_quad(
                        x0,
                        y0,
                        w0,
                        x1,
                        y1,
                        w1,
                        Color::new(0.24, 0.88, 1.0, alpha),
                    );
                    draw_tapered_quad(
                        x0,
                        y0,
                        w0 * 0.54,
                        x1,
                        y1,
                        w1 * 0.54,
                        Color::new(0.95, 0.99, 1.0, alpha),
                    );
                }

                let (p_prev, p_tip) = (blade[blade.len() - 2], blade[blade.len() - 1]);
                let (tdx, tdy) = {
                    let dx = p_tip.0 - p_prev.0;
                    let dy = p_tip.1 - p_prev.1;
                    let l = (dx * dx + dy * dy).sqrt().max(1e-4);
                    (dx / l, dy / l)
                };
                let (tpx, tpy) = (-tdy, tdx);
                let razor_x = p_tip.0 + tdx * 3.5;
                let razor_y = p_tip.1 + tdy * 3.5;
                if !is_ghost {
                    draw_triangle(
                        vec2(p_tip.0 + tpx * 2.1, p_tip.1 + tpy * 2.1),
                        vec2(p_tip.0 - tpx * 2.1, p_tip.1 - tpy * 2.1),
                        vec2(razor_x + tdx * 0.9, razor_y + tdy * 0.9),
                        dark,
                    );
                }
                draw_triangle(
                    vec2(p_tip.0 + tpx * 1.28, p_tip.1 + tpy * 1.28),
                    vec2(p_tip.0 - tpx * 1.28, p_tip.1 - tpy * 1.28),
                    vec2(razor_x, razor_y),
                    Color::new(0.45, 0.93, 1.0, alpha),
                );
                draw_line(
                    p_tip.0,
                    p_tip.1,
                    razor_x - tdx * 0.5,
                    razor_y - tdy * 0.5,
                    1.0,
                    Color::new(0.97, 1.0, 1.0, alpha),
                );
            }

            let butt_x = hx0 - gdx * 3.6;
            let butt_y = hy0 - gdy * 3.6;
            if !is_ghost {
                draw_capsule(butt_x, butt_y, hx1, hy1, 1.75, dark);
            }
            draw_capsule(
                butt_x,
                butt_y,
                hx1,
                hy1,
                1.05,
                Color::new(0.18, 0.24, 0.34, alpha),
            );
            if !is_ghost {
                draw_circle(butt_x, butt_y, 1.15, Color::new(0.68, 0.78, 0.88, alpha));
                let g_half = 3.4;
                let gx0 = hx1 - px * g_half;
                let gy0 = hy1 - py * g_half;
                let gx1 = hx1 + px * g_half;
                let gy1 = hy1 + py * g_half;
                draw_line(gx0, gy0, gx1, gy1, 3.0, dark);
                draw_line(gx0, gy0, gx1, gy1, 1.7, Color::new(0.62, 0.74, 0.86, alpha));
                draw_line(
                    gx0,
                    gy0 - 0.3,
                    gx1,
                    gy1 - 0.3,
                    0.75,
                    Color::new(0.90, 0.96, 1.0, alpha),
                );
            }
        }
        WeaponKind::Staff => {
            // BASTÃO BO DE MADEIRA (inspirado no Ninja Laranja do mockup!)
            let vpts: Vec<(f32, f32)> = pts.iter().map(|p| map.to_virt(*p)).collect();
            let (hx, hy) = vpts[0];
            let (tx, ty) = *vpts.last().unwrap();
            let dx = tx - hx;
            let dy = ty - hy;
            let fwd_len = (dx * dx + dy * dy).sqrt().max(1.0);
            let dir_x = dx / fwd_len;
            let dir_y = dy / fwd_len;
            let back_len = fwd_len * 0.56;
            let bx = hx - dir_x * back_len;
            let by = hy - dir_y * back_len;

            let mut full_pts = Vec::with_capacity(vpts.len() + 1);
            full_pts.push((bx, by));
            full_pts.extend_from_slice(&vpts);

            let wood_shadow = Color::new(0.32, 0.16, 0.07, alpha);
            let wood_mid = Color::new(0.58, 0.32, 0.14, alpha);
            let wood_hi = Color::new(0.84, 0.54, 0.26, alpha);

            if !is_ghost {
                for i in 0..(full_pts.len() - 1) {
                    let (x0, y0) = full_pts[i];
                    let (x1, y1) = full_pts[i + 1];
                    draw_capsule(x0, y0, x1, y1, 2.05, dark);
                }
            }
            for i in 0..(full_pts.len() - 1) {
                let (x0, y0) = full_pts[i];
                let (x1, y1) = full_pts[i + 1];
                draw_capsule(x0, y0, x1, y1, 1.28, wood_shadow);
                draw_line(x0 - 0.2, y0 - 0.25, x1 - 0.2, y1 - 0.25, 1.6, wood_mid);
                if !is_ghost {
                    draw_line(x0 - 0.45, y0 - 0.45, x1 - 0.45, y1 - 0.45, 0.72, wood_hi);
                }
            }

            if !is_ghost {
                let g0x = hx - dir_x * 3.4;
                let g0y = hy - dir_y * 3.4;
                let g1x = hx + dir_x * 3.4;
                let g1y = hy + dir_y * 3.4;
                draw_line(g0x, g0y, g1x, g1y, 2.5, Color::new(0.16, 0.12, 0.12, alpha));
                draw_line(g0x, g0y, g1x, g1y, 1.0, Color::new(0.36, 0.26, 0.22, alpha));

                let cap_col = Color::new(0.66, 0.74, 0.84, alpha);
                let cap_hi = Color::new(0.92, 0.96, 1.0, alpha);
                for &(ex, ey, sgn) in &[(bx, by, 1.0f32), (tx, ty, -1.0f32)] {
                    let ex2 = ex + dir_x * sgn * 2.2;
                    let ey2 = ey + dir_y * sgn * 2.2;
                    draw_line(ex, ey, ex2, ey2, 2.4, cap_col);
                    draw_line(ex - 0.3, ey - 0.3, ex2 - 0.3, ey2 - 0.3, 0.85, cap_hi);
                }
            }
        }
        WeaponKind::Flag => {
            let banner = Color::new(accent[0], accent[1], accent[2], alpha * 0.96);
            let banner_hi = Color::new(
                (accent[0] + 0.28).min(1.0),
                (accent[1] + 0.28).min(1.0),
                (accent[2] + 0.28).min(1.0),
                alpha * 0.90,
            );
            for i in 0..(pts.len() - 1) {
                let (x0, y0) = map.to_virt(pts[i]);
                let (x1, y1) = map.to_virt(pts[i + 1]);
                if i < 4 {
                    if !is_ghost {
                        draw_line(x0, y0, x1, y1, 2.8, dark);
                    }
                    draw_line(x0, y0, x1, y1, 1.6, Color::new(0.68, 0.42, 0.22, alpha));
                } else {
                    if !is_ghost {
                        draw_line(x0, y0, x1, y1, 5.4, dark);
                    }
                    draw_line(x0, y0, x1, y1, 3.8, banner);
                    draw_line(x0, y0 - 0.8, x1, y1 - 0.8, 1.0, banner_hi);
                }
            }
        }
    }
}

/// Flashes de impacto com cores diferentes para cabeça e corpo.
fn draw_pixel_impact_flashes(gs: &GameState, map: &VirtualWorldMap) {
    let size_mult = match gs.active_size_idx {
        0 => 0.04,
        1 => 0.5,
        _ => 1.0,
    };
    for fl in &gs.flashes {
        let alpha = (fl.life * 0.02).clamp(0.0, 1.0);
        let (vx, vy) = map.to_virt(fl.pos);
        let grow = (size_mult * fl.life) * 0.2;
        let rx = (grow + 10.0) * map.scale * 0.48;
        let ry = (grow + 5.0) * map.scale * 0.48;
        let (outer, inner) = if fl.event_type == 1 {
            (
                Color::new(1.0, 0.12, 0.10, alpha * 0.42),
                Color::new(1.0, 0.72, 0.45, alpha * 0.65),
            )
        } else {
            (
                Color::new(1.0, 0.62, 0.18, alpha * 0.34),
                Color::new(1.0, 0.92, 0.58, alpha * 0.52),
            )
        };
        draw_ellipse(vx, vy, rx, ry, 0.0, outer);
        draw_ellipse_lines(vx, vy, rx, ry, 0.0, 1.0, inner);
    }
}

fn draw_pixel_combat_particles(gs: &GameState, map: &VirtualWorldMap) {
    for pt in &gs.particles {
        let alpha = (pt.life / pt.max_life).clamp(0.0, 1.0);
        let (vx, vy) = map.to_virt(pt.pos);
        if pt.event_type == 5 {
            if !gs.replay_mode {
                let size=if alpha > 0.55 { 2. } else { 1. };
                let c=if alpha>0.5 {0xfff2ba}else{0xffb341};
                draw_rectangle(vx.round(),vy.round(),size,size,Color::from_hex(c));
            }
            continue;
        }
        if pt.event_type == 4 {
            // Nuvens pixel-art de poeira nos pés ao correr/empurrar o chão!
            let expand = 1.0 - alpha;
            let sz = (2.0 + expand * 3.0).floor().max(2.0);
            let px = vx.floor();
            let py = vy.floor();
            let shade = Color::new(0.56, 0.48, 0.36, 0.52 * alpha);
            let body = Color::new(0.84, 0.77, 0.63, 0.76 * alpha);
            let hi = Color::new(0.96, 0.92, 0.80, 0.70 * alpha);
            draw_rectangle(px - sz * 0.5, py - sz * 0.35 + 1.0, sz, sz * 0.85, shade);
            draw_rectangle(px - sz * 0.5, py - sz * 0.5, sz, sz * 0.85, body);
            draw_rectangle(
                px - sz * 0.3,
                py - sz * 0.55,
                (sz * 0.55).max(1.0),
                1.2,
                hi,
            );
            continue;
        }
        let (halo, core) = match pt.event_type {
            1 => (
                Color::new(1.0, 0.42, 0.16, 0.36 * alpha),
                Color::new(1.0, 0.94, 0.64, alpha),
            ),
            2 => (
                Color::new(1.0, 0.78, 0.26, 0.28 * alpha),
                Color::new(1.0, 0.96, 0.74, alpha),
            ),
            _ => (
                Color::new(0.55, 0.88, 1.0, 0.30 * alpha),
                Color::new(0.95, 0.98, 1.0, alpha),
            ),
        };
        draw_circle(vx, vy, 3.5 * alpha, halo);
        let sz = (1.2 + alpha * 1.4).floor().max(1.0);
        draw_rectangle(vx.floor(), vy.floor(), sz, sz, core);
    }
}
