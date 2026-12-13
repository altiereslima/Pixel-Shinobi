//! A live articulated stack, sharing the pixel renderer's render target and post effects.
//! Local X is horizontal, Y is height in art pixels and Z points towards the viewer.
use super::*;

mod actors;
#[cfg(feature = "art480")]
mod arenas;
pub(crate) use actors::portrait;
#[cfg(any(feature = "art480", test))]
mod bridge;
mod deck;
mod lake;
mod scenery;

pub(super) const W: usize = 640;
pub(super) const H: usize = 360;
// The review build uses a pixel-aligned window on the original stack surface.
// Keep the simulation and all 3D objects in the same local coordinate system.
pub(super) const VIEW_W: usize = if cfg!(feature = "art480") { 480 } else { W };
pub(super) const VIEW_H: usize = if cfg!(feature = "art480") { 270 } else { H };
pub(super) const VIEW_X: usize = (W - VIEW_W) / 2;
pub(super) const VIEW_Y: usize = if cfg!(feature = "art480") { 56 } else { 0 };
const VIEW_RATIO: f32 = VIEW_W as f32 / W as f32;
// The old auto-fit reached this framing when the head was near the ceiling.
// One orthographic scale for the entire fight, including replay and landings.
// The 640 layout has less headroom relative to its floor and HUD.
const VIEW_SCALE: f32 = if cfg!(feature = "art480") { 1.65 } else { 2.12 };
const FLOOR: f32 = 272.;
const PITCH: f32 = 0.38;
const INK: u32 = 0x100e20;
const VOID: i16 = i16::MIN;

#[derive(Clone, Copy)]
pub(super) struct Camera {
    sin: f32,
    cos: f32,
    step: i32,
    scale: f32,
}

impl Camera {
    fn new(degrees: f32, scale: f32) -> Self {
        let step = (degrees * 2.).round() as i32;
        let (sin, cos) = (step as f32 * 0.5).to_radians().sin_cos();
        Self {
            sin,
            cos,
            step,
            scale,
        }
    }
    fn local(self, p: Vec3) -> Vec3 {
        Vec3::new(p.x, p.y - ARENA_MIN_Y, p.z).scale(self.scale)
    }
    fn rotate(self, p: Vec3) -> Vec3 {
        Vec3::new(
            p.x * self.cos + p.z * self.sin + W as f32 * 0.5,
            p.y,
            p.z * self.cos - p.x * self.sin,
        )
    }
    fn project(self, p: Vec3) -> (f32, f32) {
        let q = self.rotate(p);
        (q.x, FLOOR - q.y + PITCH * q.z)
    }
    pub(super) fn world(self, p: Vec3) -> (f32, f32) {
        self.project(self.local(p))
    }
}

#[inline]
fn mix(a: u32, b: u32, k: u32) -> u32 {
    // Packed RGB, interpolated with eight fractional bits.
    let j = 256 - k;
    ((((a & 0xff00ff) * j + (b & 0xff00ff) * k) & 0xff00ff00)
        | (((a & 0xff00) * j + (b & 0xff00) * k) & 0xff0000))
        >> 8
}

#[inline]
fn hash(x: i32, y: i32) -> u32 {
    let mut v = (x as u32).wrapping_mul(0x7feb352d) ^ (y as u32).wrapping_mul(0x846ca68b);
    v = (v ^ (v >> 16)).wrapping_mul(0x45d9f3b);
    v ^ (v >> 16)
}

#[inline]
fn index(x: i32, y: i32) -> Option<usize> {
    if (x as usize) < W && (y as usize) < H {
        Some(y as usize * W + x as usize)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
struct Pixel {
    rgb: u32,
    height: i16,
    id: u16,
}
const EMPTY: Pixel = Pixel {
    rgb: 0,
    height: VOID,
    id: 0,
};

struct Surface {
    pix: Vec<Pixel>,
    // Only moving parts need an outline pass each frame.
    touched: Vec<usize>,
}

impl Surface {
    fn new() -> Self {
        Self {
            pix: vec![EMPTY; W * H],
            touched: Vec::with_capacity(8192),
        }
    }
    #[inline]
    fn put(&mut self, x: i32, y: i32, h: i16, rgb: u32, id: u16) {
        if let Some(i) = index(x, y) {
            let old = &mut self.pix[i];
            if h >= old.height {
                if id > 0 && old.id == 0 {
                    self.touched.push(i)
                }
                *old = Pixel { rgb, height: h, id };
            }
        }
    }
    fn edge_pass(&mut self) {
        for &i in &self.touched {
            if i < W + 1 || i + W + 1 >= W * H || i % W == 0 || i % W == W - 1 {
                continue;
            }
            let p = self.pix[i];
            for j in [
                i - W - 1,
                i - W,
                i - W + 1,
                i - 1,
                i + 1,
                i + W - 1,
                i + W,
                i + W + 1,
            ] {
                let n = &mut self.pix[j];
                if (n.id == 0 && n.height <= p.height) || (n.id != p.id && n.height + 3 < p.height)
                {
                    n.rgb = INK;
                }
            }
        }
    }
}

// Static layers are built only when changing stage or the preview angle.
fn static_stage(s: &mut Surface, cam: Camera, stage: StageTheme) {
    s.pix.fill(EMPTY);
    scenery::paint(s, stage);
    deck::build(s, cam, stage);
    if cam.step == 0
        && matches!(
            stage,
            StageTheme::AutumnLake | StageTheme::MoonlitDojo | StageTheme::EmeraldFalls
        )
    {
        lake::boards(s, stage);
    }
}

pub(super) struct Scene {
    pub(super) preview_angle: Option<f32>,
    #[cfg(feature = "art480")]
    valley: bool,
    cast: [Puppet; 2],
    frame: Surface,
    platform: Surface,
    stage: Option<StageTheme>,
    last_step: i32,
    image: Image,
    texture: Texture2D,
}

impl Scene {
    pub(super) fn new() -> Self {
        let image = Image::gen_image_color(VIEW_W as u16, VIEW_H as u16, BLACK);
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        Self {
            preview_angle: None,
            #[cfg(feature = "art480")]
            valley: false,
            cast: actors::title_cast(),
            frame: Surface::new(),
            platform: Surface::new(),
            stage: None,
            last_step: i32::MIN,
            image,
            texture,
        }
    }
    pub(super) fn render(&mut self, gs: &GameState, t: f32, map: &mut VirtualWorldMap) {
        let menu = gs.screen == AppScreen::Menu;
        let cast = if menu {
            &self.cast[..]
        } else {
            &gs.puppets[..]
        };
        let poses: Vec<_> = cast
            .iter()
            .map(|p| {
                if menu {
                    actors::title_pose(
                        p,
                        t,
                        Camera::new(0., VIEW_SCALE / VIEW_RATIO),
                        gs.menu_page != crate::game::MenuPage::Main,
                    )
                } else {
                    extract_display_pose(p, gs.replay_mode, gs.replay_offset)
                }
            })
            .collect();
        let cam = Camera::new(self.preview_angle.unwrap_or(0.), VIEW_SCALE);
        map.camera = Some(cam);
        map.scale = cam.scale;
        let stage = gs.visible_stage();
        #[cfg(feature = "art480")]
        if gs.can_change_stage() && stage == StageTheme::SanctuaryIsle && is_key_pressed(KeyCode::F7) {
            self.valley = !self.valley;
            self.stage = None;
        }
        if self.stage != Some(stage) || self.last_step != cam.step {
            self.stage = Some(stage);
            self.last_step = cam.step;
            if cfg!(feature = "art480") {
                #[cfg(feature = "art480")]
                arenas::build(&mut self.platform, cam, stage, self.valley);
            } else {
                static_stage(&mut self.platform, cam, stage);
            }
        }
        self.frame.touched.clear();
        self.frame.pix.copy_from_slice(&self.platform.pix);
        if cfg!(feature = "art480") {
            #[cfg(feature = "art480")]
            arenas::animate(&mut self.frame, stage, t);
        } else {
            scenery::animate(&mut self.frame, stage, t);
        }
        for (p, pose) in cast.iter().zip(&poses) {
            actors::shadow_and_trails(&mut self.frame, cam, p, pose, gs);
        }
        for (i, (p, pose)) in cast.iter().zip(&poses).enumerate() {
            actors::draw(&mut self.frame, cam, p, pose, 1 + i as u16 * 12, t);
        }
        self.frame.edge_pass();
        for (row, bytes) in self
            .frame
            .pix
            .chunks_exact(W)
            .skip(VIEW_Y)
            .take(VIEW_H)
            .zip(self.image.bytes.chunks_exact_mut(VIEW_W * 4))
        {
            for (p, rgba) in row[VIEW_X..VIEW_X + VIEW_W]
                .iter()
                .zip(bytes.chunks_exact_mut(4))
            {
                rgba.copy_from_slice(&[(p.rgb >> 16) as u8, (p.rgb >> 8) as u8, p.rgb as u8, 255]);
            }
        }
        self.texture.update(&self.image);
        draw_texture(&self.texture, map.shake_x, map.shake_y, WHITE);
        for (p, pose) in cast.iter().zip(&poses) {
            if pose.head_hit_cooldown > 0 && !p.is_ko() {
                draw_dizzy_stars_pixel(
                    pose.positions[0],
                    pose.positions[p.torso_start],
                    p.nodes[0].radius * 1.36,
                    pose.spin_phase,
                    map,
                    1.,
                );
            }
        }
        if !menu {
            draw_pixel_impact_flashes(gs, map);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_framing_at_jump_and_landing() {
        let cam = Camera::new(0., VIEW_SCALE);
        let span = |y| {
            let a = cam.world(Vec3::new(-4., y, 0.));
            let b = cam.world(Vec3::new(4., y + 28., 0.));
            (b.0 - a.0, a.1 - b.1)
        };
        let grounded = span(ARENA_MIN_Y);
        let airborne = span(ARENA_MAX_Y - 28.);
        assert!((airborne.0 - grounded.0).abs() < 0.001);
        assert!((airborne.1 - grounded.1).abs() < 0.001);
        let ceiling = cam.world(Vec3::new(0., ARENA_MAX_Y, 0.)).1 - VIEW_Y as f32;
        assert!(ceiling >= VIEW_H as f32 * 0.19);
        let expected = if cfg!(feature = "art480") { 46.2 } else { 59.36 };
        assert!((grounded.1 - expected).abs() < 0.001);
    }

    #[test]
    fn shared_floor_and_yaw() {
        for angle in [-13., 0., 12.] {
            let cam = Camera::new(angle, 2.3);
            assert_eq!(cam.world(Vec3::new(0., ARENA_MIN_Y, 0.)), (320., FLOOR));
            let a = cam.project(Vec3::new(35., 9., 5.));
            let b = cam.project(Vec3::new(35., 10., 5.));
            assert_eq!(a.0, b.0);
            assert!((a.1 - b.1 - 1.).abs() < 0.001);
            assert!(cam.project(Vec3::new(0., 0., 3.)).1 > FLOOR);
        }
    }
    #[test]
    fn height_order_and_clipping() {
        let mut s = Surface::new();
        for x in [-1, 0, W as i32] {
            s.put(x, 0, 5, 42, 1);
            s.put(x, 0, 1, 12, 2)
        }
        assert_eq!(s.pix[0].rgb, 42);
        assert_eq!(s.touched, vec![0]);
    }
}
