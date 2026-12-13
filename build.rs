//! Import painted stage art once, never at window resolution. Each entry in
//! the packed RGB map is one cell in the same grid used by the stack renderer.
use std::{env, fs, path::PathBuf};

const W: u32 = 640;
const H: u32 = 360;

fn main() {
    bundle_icon();
    #[cfg(feature = "art480")]
    import_arenas();
    let src = "assets/stages/lake-sunset.png";
    println!("cargo:rerun-if-changed={src}");
    let art = image::open(src).expect("lake artwork").into_rgb8();
    let (w, h) = art.dimensions();
    assert!((w as f32 / h as f32 - W as f32 / H as f32).abs() < 0.01);
    let mut data = Vec::with_capacity((W * H * 3) as usize);
    // Integrate each cell, giving the central pigment priority at contours.
    // A flat gradient retains the full channel precision. No diffusion or noise.
    let bound = |v, size, cells| (v * size + cells / 2) / cells;
    for y in 0..H {
        for x in 0..W {
            let center = art.get_pixel((2 * x + 1) * w / (2 * W), (2 * y + 1) * h / (2 * H));
            let mut sum = [0_u32; 3];
            let mut total = 0;
            for j in bound(y, h, H)..bound(y + 1, h, H) {
                for i in bound(x, w, W)..bound(x + 1, w, W) {
                    let c = art.get_pixel(i, j);
                    let delta = (0..3).map(|k| c[k].abs_diff(center[k])).max().unwrap();
                    let weight = match delta {
                        0..=24 => 10,
                        25..=54 => 5,
                        _ => 1,
                    };
                    for k in 0..3 {
                        sum[k] += u32::from(c[k]) * weight;
                    }
                    total += weight;
                }
            }
            data.extend(sum.map(|v| ((v + total / 2) / total) as u8));
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("lake.rgb"), data).expect("native lake");
}

#[cfg(feature = "art480")]
const COLS: usize = 480;
#[cfg(feature = "art480")]
const ROWS: usize = 270;

#[cfg(feature = "art480")]
fn import_arenas() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for name in [
        "pico-vale",
        "pico-templo",
        "lago",
        "cachoeiras",
        "dojo",
        "caldeira",
    ] {
        let file = format!("assets/stages/review/{name}.jpeg");
        println!("cargo:rerun-if-changed={file}");
        let art = image::open(&file)
            .unwrap_or_else(|e| panic!("{file}: {e}"))
            .into_rgb8();
        assert_eq!(
            art.dimensions(),
            (2720, 1530),
            "{name} has a different grid"
        );
        let mut data = Vec::with_capacity(COLS * ROWS * 3);
        for y in 0..ROWS {
            for x in 0..COLS {
                data.extend(source_cell(&art, x, y));
            }
        }
        fs::write(out.join(format!("{name}.rgb")), data).expect("native arena");
    }
}

#[cfg(feature = "art480")]
// The supplied artwork repeats every 17/3 source samples in both axes.
// Select a real sample from the interior of each tile, avoiding JPEG edge
// fringes and never averaging across two differently colored tiles.
fn source_cell(art: &::image::RgbImage, x: usize, y: usize) -> [u8; 3] {
    let sx = ((2 * x + 1) * art.width() as usize / (2 * COLS)) as u32;
    let sy = ((2 * y + 1) * art.height() as usize / (2 * ROWS)) as u32;
    let mut samples: [[u8; 3]; 9] = std::array::from_fn(|i| {
        art.get_pixel(sx + (i % 3) as u32 - 1, sy + (i / 3) as u32 - 1)
            .0
    });
    samples.sort_unstable_by_key(|&[r, g, b]| 3 * u16::from(r) + 6 * u16::from(g) + u16::from(b));
    samples[4]
}

// Encode the two hand-sized sprites at integer scales. Windows picks the
// nearest ICO entry, and miniquad uses the raw RGBA data for the live window.
fn bundle_icon() {
    use std::io::Cursor;
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sizes = [16u32, 32, 48, 64, 96, 128, 256];
    let mut directory = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut pixels = Vec::new();
    println!("cargo:rerun-if-changed=assets/icon16.png");
    println!("cargo:rerun-if-changed=assets/icon32.png");
    for size in sizes {
        let src = if size % 32 == 0 { 32 } else { 16 };
        let sprite = image::open(format!("assets/icon{src}.png")).unwrap();
        let scaled = sprite.resize_exact(size, size, image::imageops::FilterType::Nearest);
        if matches!(size, 16 | 32 | 64) {
            fs::write(
                out.join(format!("icon{size}.rgba")),
                scaled.to_rgba8().as_raw(),
            )
            .unwrap();
        }
        let mut data = Cursor::new(Vec::new());
        scaled
            .write_to(&mut data, image::ImageOutputFormat::Png)
            .unwrap();
        let data = data.into_inner();
        directory.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        directory.extend((data.len() as u32).to_le_bytes());
        directory.extend(((6 + sizes.len() * 16 + pixels.len()) as u32).to_le_bytes());
        pixels.extend(data);
    }
    directory.extend(pixels);
    fs::write(out.join("shinobi.ico"), directory).unwrap();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let rc = fs::read_dir(kits)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path().join("x64/rc.exe"))
        .filter(|p| p.exists())
        .max()
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    fs::write(out.join("icon.rc"), r#"1 ICON "shinobi.ico""#).unwrap();
    let result = std::process::Command::new(rc)
        .current_dir(&out)
        .args(["/nologo", "/fo", "icon.res", "icon.rc"])
        .status();
    if result.is_ok_and(|code| code.success()) {
        println!(
            "cargo:rustc-link-arg-bin=pixel-shinobi={}",
            out.join("icon.res").display()
        );
    } else {
        println!("cargo:warning=Windows SDK unavailable, using only the runtime window icon");
    }
}
