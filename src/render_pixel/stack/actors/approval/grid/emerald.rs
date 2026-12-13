//! One-to-one stage art study using the project's unarmed cast, depth buffer
//! and wooden deck. This file is only compiled for the visual approval tests.
use super::*;

const COLS: usize = 480;
const ROWS: usize = 270;
const X0: usize = (W - COLS) / 2;
const Y0: usize = 56;

// The supplied artwork repeats every 17/3 source samples in both axes.
// Select a real sample from the interior of each tile, avoiding JPEG edge
// fringes and never averaging across two differently colored tiles.
fn source_cell(art: &::image::RgbImage, x: usize, y: usize) -> u32 {
    let sx = ((2 * x + 1) * art.width() as usize / (2 * COLS)) as u32;
    let sy = ((2 * y + 1) * art.height() as usize / (2 * ROWS)) as u32;
    let mut samples: [[u8; 3]; 9] = std::array::from_fn(|i| {
        art.get_pixel(sx + (i % 3) as u32 - 1, sy + (i / 3) as u32 - 1)
            .0
    });
    samples.sort_unstable_by_key(|&[r, g, b]| 3 * u16::from(r) + 6 * u16::from(g) + u16::from(b));
    let [r, g, b] = samples[4];
    u32::from_be_bytes([0, r, g, b])
}

#[test]
#[ignore = "manual scene approval with the supplied waterfall JPEG"]
fn emerald_reference() {
    let dir = std::env::var("TMNP_GRID_PREVIEW").expect("set TMNP_GRID_PREVIEW");
    let src = std::env::var_os("TMNP_FALLS_STUDY").expect("set TMNP_FALLS_STUDY");
    let art = ::image::open(src).expect("waterfall reference").into_rgb8();
    assert_eq!(art.dimensions(), (2720, 1530));
    let cam = Camera::new(0., 3.05);
    let mut s = Surface::new();
    for y in 0..ROWS {
        for x in 0..COLS {
            s.pix[(y + Y0) * W + x + X0].rgb = source_cell(&art, x, y);
        }
    }
    bridge::draw(&mut s, cam, false);
    let frame = (X0, Y0, COLS, ROWS);
    let original = s.pix.clone();
    draw_guards(&mut s, cam, 104., 32);
    export(&s, &dir, "cachoeiras-proporcao-maior", frame, 3);
    s.pix = original;
    s.touched.clear();
    assert_eq!(W * ROWS, H * COLS);
    let zoom = COLS as f32 / W as f32;
    draw_guards(&mut s, Camera::new(0., cam.scale * zoom), 92., 24);
    for (scale, name) in [
        (1, "cachoeiras-480x270"),
        (3, "cachoeiras-1440x810"),
        (4, "cachoeiras-1080p"),
    ] {
        export(&s, &dir, name, frame, scale);
    }
}
