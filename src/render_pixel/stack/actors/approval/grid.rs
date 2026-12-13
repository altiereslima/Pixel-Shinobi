//! Native-resolution art study. Build only with cargo test and export by setting
//! TMNP_GRID_PREVIEW to the desired directory. No display or GPU is required.
use super::lake::{nearest, PLANKS};
use super::*;

fn extent(s: &Surface, ids: &[u16]) -> (usize, usize) {
    let (mut l, mut t, mut r, mut b) = (W, H, 0, 0);
    for (i, p) in s.pix.iter().enumerate() {
        if ids.contains(&p.id) {
            l = l.min(i % W);
            r = r.max(i % W);
            t = t.min(i / W);
            b = b.max(i / W);
        }
    }
    assert!(r >= l && b >= t);
    // edge_pass adds a one-cell ink border outside the ID buffer.
    (r - l + 3, b - t + 3)
}

#[test]
fn render_grid() {
    let cam = Camera::new(0., 3.05);
    let mut base = Surface::new();
    let gs = GameState::new();
    let p = &gs.puppets[0];
    let pose = extract_display_pose(p, false, 0);
    draw(&mut base, cam, p, &pose, 1, 0.);
    base.edge_pass();
    println!(
        "game at spawn, head radius {}: head {:?}, body {:?}",
        p.nodes[0].radius,
        extent(&base, &[7]),
        extent(&base, &[1, 2, 3, 4, 5, 6, 7])
    );
    let head = extent(&base, &[7]);
    assert_eq!(head, (32, 32));
    assert_eq!((W, H), (640, 360));
    let mut s = Surface::new();
    static_stage(&mut s, cam, StageTheme::AutumnLake);
    let dir = std::env::var("TMNP_GRID_PREVIEW").ok();
    let full = (0, 0, W, H);
    if let Some(dir) = &dir {
        export(&s, dir, "cenario", full, 1);
    }
    let under = s.pix.clone();
    study(&mut s, cam, mask);
    effects(&mut s, &under);
    assert_eq!(extent(&s, &[7]), head);
    assert_eq!(extent(&s, &[18]), head);
    assert!(s.pix.iter().all(|px| px.rgb != 0), "unpainted cell");
    // Atmospheric gradients are continuous. Only the actors and their
    // accessories should use a limited palette of solid colors.
    let palette: std::collections::HashSet<_> =
        s.pix.iter().filter(|p| p.id != 0).map(|p| p.rgb).collect();
    assert!(palette.len() <= 160, "unexpected actor shading");
    let blue = extent(&s, &[1, 2, 3, 5, 6, 7]);
    let orange = extent(&s, &[11, 12, 13, 14, 16, 17, 18]);
    println!(
        "blue {:?} head {:?}, orange {:?} head {:?}",
        blue,
        extent(&s, &[7]),
        orange,
        extent(&s, &[18])
    );
    if let Some(dir) = &dir {
        export(&s, dir, "nativo", full, 1);
        export(&s, dir, "lago", full, 2);
        export(&s, dir, "lago-1080p", full, 3);
        export(&s, dir, "duelo", (0, 76, W, 215), 2);
        export(&s, dir, "detalhe", (180, 136, 280, 157), 4);

        // Same unarmed menu poses, colors, occlusion and camera as the game.
        let mut menu = Surface::new();
        static_stage(&mut menu, cam, StageTheme::AutumnLake);
        for (i, p) in title_cast().iter().enumerate() {
            let pose = title_pose(p, 0., cam, false);
            draw(&mut menu, cam, p, &pose, 1 + i as u16 * 12, 0.);
        }
        menu.edge_pass();
        export(&menu, dir, "rostos", (346, 144, 218, 94), 4);
    }
}

// Thirty filled cells plus the engine's one-cell outline on both sides.
// Centering on the join between cells gives a symmetric, even-width mask.
fn mask(b: &mut Brush, center: Vec3, _r: f32, dir: f32, pal: Ramp, band: Ramp) {
    let (sx, sy) = b.cam.project(center);
    let x0 = sx.round() as i32;
    let y0 = sy.round() as i32 - 2;
    let mirror = dir as i32;
    let ribbon = |a: i32, d: i32| {
        (
            (x0 - mirror * a) as f32 - W as f32 / 2.,
            FLOOR - (y0 + d) as f32,
        )
    };
    for (points, r) in [
        (
            [
                ribbon(13, -3),
                ribbon(19, -8),
                ribbon(25, -8),
                ribbon(30, -11),
            ],
            1.65,
        ),
        (
            [ribbon(13, -3), ribbon(20, 1), ribbon(25, 1), ribbon(28, 3)],
            1.46,
        ),
    ] {
        path(b, &points, -4., r, band);
    }
    path(b, &[ribbon(14, -3), ribbon(16, -3)], -1., 2.24, band);
    b.id += 1;
    b.head(
        center.add(Vec3::new(0., 2., 0.)),
        14.42,
        dir,
        pal,
        band,
        false,
        false,
    );
}

// Limit the tiny regions where the pose study used tinted translucent effects.
fn effects(s: &mut Surface, under: &[Pixel]) {
    const LIGHT: [u32; 11] = [
        0x33536b, 0x235983, 0x1c6d9d, 0x1988c0, 0x15a9ea, 0x13cdf5, 0x34ebff, 0x7ef8ff, 0xaefbff,
        0xceffff, 0xf5ffff,
    ];
    const DUST: [u32; 7] = [
        0x875034, 0xa37550, 0xc39868, 0xdfb57d, 0xf3d69c, 0xff9231, 0xffcf64,
    ];
    for (i, (px, old)) in s.pix.iter_mut().zip(under).enumerate() {
        if px.rgb == old.rgb || px.id != 0 || px.rgb == INK {
            continue;
        }
        let (x, y) = (i % W, i / W);
        if x < 265 && y < 236 {
            px.rgb = if (px.rgb & 255) > (old.rgb & 255) + 25 {
                nearest(px.rgb, &LIGHT)
            } else {
                old.rgb
            };
        } else if x > 346 && (y < 267 || x > 411 || px.rgb == 0xff9231 || px.rgb == 0xffcf64) {
            px.rgb = nearest(px.rgb, &DUST);
        } else {
            px.rgb = nearest(px.rgb, &PLANKS);
        }
    }
}

#[test]
fn native_arenas() {
    let cam = Camera::new(0., 3.05);
    let dir = std::env::var("TMNP_GRID_PREVIEW").ok();
    for (stage, name) in StageTheme::ALL.into_iter().zip([
        "santuario",
        "lago-outono",
        "cachoeiras",
        "dojo",
        "caldeira",
    ]) {
        let mut s = Surface::new();
        static_stage(&mut s, cam, stage);
        let palette: std::collections::HashSet<_> = s.pix.iter().map(|p| p.rgb).collect();
        println!("{name}: {} colors", palette.len());
        assert!(
            s.pix.iter().all(|p| p.rgb != 0),
            "{name} has unpainted cells"
        );
        if stage == StageTheme::AutumnLake {
            // Sample open sky between the maple canopy and the birds.
            let sky: Vec<_> = (2..62).map(|y| s.pix[432 + y * W].rgb).collect();
            let tones: std::collections::HashSet<_> = sky.iter().collect();
            assert!(tones.len() > 45, "visible horizontal sky bands");
            for pair in sky.windows(2) {
                for shift in [0, 8, 16] {
                    let channel = |v: u32| (v >> shift) & 255u32;
                    assert!(
                        channel(pair[0]).abs_diff(channel(pair[1])) <= 9,
                        "speckled sky"
                    );
                }
            }
        } else {
            assert!(palette.len() <= 160, "{name}: unbounded stage palette");
        }
        scenery::animate(&mut s, stage, 0.);
        if let Some(dir) = &dir {
            export(&s, dir, name, (0, 0, W, H), 1);
        }
        let mut gs = GameState::new();
        gs.start_campaign_mission(if stage == StageTheme::CrimsonAbyss {
            20
        } else {
            1
        });
        for (i, p) in gs.puppets.iter().enumerate() {
            let pose = extract_display_pose(p, false, 0);
            draw(&mut s, cam, p, &pose, 1 + i as u16 * 12, 0.);
        }
        s.edge_pass();
        if let Some(dir) = &dir {
            export(&s, dir, &format!("{name}-sticks"), (0, 0, W, H), 2);
        }
    }
}

/// Evaluate the stage with the live unarmed menu poses and player shadows
/// centered on the deck. No HUD, logos or scaled actor sprites.
#[test]
fn autumn_approval() {
    let cam = Camera::new(0., 3.05);
    let mut s = Surface::new();
    static_stage(&mut s, cam, StageTheme::AutumnLake);
    scenery::animate(&mut s, StageTheme::AutumnLake, 0.);
    guard_preview(s, cam, "01-lago-do-outono");
}

/// Optional art review only. The reference file is never packaged with the game.
/// TMNP_DOJO_STUDY points to the user-provided 16:9 environment, with the
/// tatami floor spanning the lower third. Keep the actors at actual game size.
#[test]
#[ignore = "manual comparison with an external dojo reference"]
fn dojo_reference() {
    let src = std::env::var_os("TMNP_DOJO_STUDY").expect("set TMNP_DOJO_STUDY");
    let art = ::image::open(src).expect("dojo reference").into_rgb8();
    assert_eq!(art.width() * 9, art.height() * 16);
    let mut s = Surface::new();
    for (i, px) in s.pix.iter_mut().enumerate() {
        let (x, y) = (i % W, i / W);
        let sx = ((2 * x + 1) * art.width() as usize / (2 * W)) as u32;
        let sy = ((2 * y + 1) * art.height() as usize / (2 * H)) as u32;
        let c = art.get_pixel(sx, sy);
        px.rgb = u32::from_be_bytes([0, c[0], c[1], c[2]]);
        if i / W >= 236 {
            px.height = 0;
        }
    }
    guard_preview(s, Camera::new(0., 3.05), "dojo-pixel");
}

fn guard_preview(mut s: Surface, cam: Camera, name: &str) {
    draw_guards(&mut s, cam, 66., 32);
    if let Ok(dir) = std::env::var("TMNP_GRID_PREVIEW") {
        export(&s, &dir, name, (0, 0, W, H), 2);
        export(&s, &dir, &format!("{name}-640x360"), (0, 0, W, H), 1);
    }
}

fn draw_guards(s: &mut Surface, cam: Camera, spacing: f32, expected_head: usize) {
    let cast = title_cast();
    let gs = GameState::new();
    // The guard pose's local coordinates are authored at the full game
    // scale. Varying the view must not silently change limb lengths.
    let base_cam = Camera::new(0., 3.05);
    let poses = cast.each_ref().map(|p| {
        let mut pose = title_pose(p, 0., base_cam, false);
        for v in pose
            .positions
            .iter_mut()
            .chain(&mut pose.scarf_a)
            .chain(&mut pose.scarf_b)
        {
            let (base, shift) = if p.team == 0 {
                (56., -spacing)
            } else {
                (216., spacing)
            };
            v.x += shift / cam.scale - base / base_cam.scale;
        }
        pose
    });
    for (p, pose) in cast.iter().zip(&poses) {
        shadow_and_trails(s, cam, p, pose, &gs);
    }
    for (i, (p, pose)) in cast.iter().zip(&poses).enumerate() {
        draw(s, cam, p, pose, 1 + i as u16 * 12, 0.);
    }
    s.edge_pass();
    for id in [7, 19] {
        assert_eq!(extent(s, &[id]), (expected_head, expected_head));
        let ids: Vec<u16> = (id - 5..=id).collect();
        println!(
            "head {:?}, full pose {:?}",
            extent(s, &[id]),
            extent(s, &ids)
        );
    }
}

mod emerald;

#[cfg(feature = "art480")]
#[test]
fn review_campaign_arenas() {
    let cam = Camera::new(0., VIEW_SCALE);
    let dir = std::env::var("TMNP_GRID_PREVIEW").ok();
    assert_eq!((VIEW_W, VIEW_H), (480, 270));
    for (stage, valley, label, spacing) in [
        (StageTheme::SanctuaryIsle, false, "01-pico-templo", 68.),
        (StageTheme::SanctuaryIsle, true, "01-pico-vale", 68.),
        (StageTheme::AutumnLake, false, "02-lago-do-outono", 69.),
        (StageTheme::EmeraldFalls, false, "03-cachoeiras", 92.),
        (StageTheme::MoonlitDojo, false, "04-dojo-ao-luar", 69.),
        (StageTheme::CrimsonAbyss, false, "05-caldeira-carmesim", 72.),
    ] {
        let mut s = Surface::new();
        arenas::build(&mut s, cam, stage, valley);
        let visible = s
            .pix
            .chunks_exact(W)
            .skip(VIEW_Y)
            .take(VIEW_H)
            .flat_map(|row| &row[VIEW_X..VIEW_X + VIEW_W]);
        assert!(
            visible.into_iter().all(|p| p.rgb != 0),
            "{label}: missing cells"
        );
        for x in 114..=526 {
            assert_eq!(s.pix[FLOOR as usize * W + x].height, 0, "{label} floor {x}");
        }
        draw_guards(&mut s, cam, spacing, 18);
        for ids in [2..=7, 14..=19] {
            let (_, height) = extent(&s, &ids.collect::<Vec<_>>());
            assert_eq!(height, 56);
        }
        if let Some(dest) = &dir {
            for (scale, width) in [(1, 480), (3, 1440), (4, 1920)] {
                if scale > 1 && std::env::var_os("TMNP_QUICK_GRID").is_some() {
                    continue;
                }
                export(
                    &s,
                    dest,
                    &format!("{label}-{width}"),
                    (VIEW_X, VIEW_Y, VIEW_W, VIEW_H),
                    scale,
                );
            }
        }
    }
}

/// Regenerate the desktop and window icons using the same face as the cast.
#[test]
#[ignore = "writes the icon source sprites to assets"]
fn export_blue_icon() {
    for (size, radius, cx) in [(16u32, 5.9f32, 9), (32, 11.9, 18)] {
        let cam = Camera::new(0., 1.);
        let mut s = Surface::new();
        let mid = size as i32 / 2;
        let mut b = Brush {
            s: &mut s,
            cam,
            id: 1,
        };
        let center = Vec3::new((cx - mid) as f32, FLOOR - 120., 0.);
        let point = |x: f32, y: f32| center.add(Vec3::new(-x * radius, y * radius, -1.));
        b.tube(point(0.8, 0.18), point(1.12, 0.36), radius * 0.17, INDIGO);
        b.tube(point(1.12, 0.36), point(1.36, 0.33), radius * 0.14, INDIGO);
        b.head(center, radius, 1., BLUE, INDIGO, false, false);
        s.edge_pass();
        let mut image = ::image::RgbaImage::new(size, size);
        for (x, y, p) in image.enumerate_pixels_mut() {
            let i = (120 + y as usize - mid as usize) * W + W / 2 - mid as usize + x as usize;
            let c = s.pix[i].rgb;
            if c != 0 {
                let [_, r, g, b] = c.to_be_bytes();
                *p = ::image::Rgba([r, g, b, 255]);
            } else if [i - 1, i + 1, i - W, i + W]
                .iter()
                .any(|&j| s.pix[j].rgb != 0)
            {
                *p = ::image::Rgba([231, 246, 255, 255]);
            }
        }
        image.save(format!("assets/icon{size}.png")).unwrap();
    }
}
