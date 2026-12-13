//! Large capitals for the native HUD. Each bit is one game pixel, including
//! the corners, diagonal stems, accents and the two rows below the baseline.
use super::*;

const WIDTH: usize = 9;
const HEIGHT: usize = 18;
const TRACK: usize = 11;
const TOP: usize = 4;

fn glyph(ch: char) -> [u16; HEIGHT] {
    let mut rows = [0; HEIGHT];
    let base = match ch {
        'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        'Ñ' => 'N',
        'Ç' => 'C',
        'Ÿ' => 'Y',
        _ => ch,
    };
    let accent = match ch {
        'Á' | 'É' | 'Í' | 'Ó' | 'Ú' => [0x00c, 0x018, 0x030],
        'À' | 'È' | 'Ì' | 'Ò' | 'Ù' => [0x060, 0x030, 0x018],
        'Ã' | 'Ñ' | 'Õ' => [0x000, 0x072, 0x09c],
        'Â' | 'Ê' | 'Î' | 'Ô' | 'Û' => [0x010, 0x038, 0x06c],
        'Ä' | 'Ë' | 'Ï' | 'Ö' | 'Ü' | 'Ÿ' => [0, 0x06c, 0x06c],
        _ => [0; 3],
    };
    rows[..3].copy_from_slice(&accent);
    let body = match base {
        'A' => [
            0x07c, 0x0fe, 0x1c7, 0x183, 0x183, 0x183, 0x1ff, 0x1ff, 0x183, 0x183, 0x183, 0x183,
        ],
        'B' => [
            0x1fc, 0x1fe, 0x187, 0x183, 0x187, 0x1fe, 0x1fe, 0x187, 0x183, 0x187, 0x1fe, 0x1fc,
        ],
        'C' => [
            0x07c, 0x0fe, 0x1c7, 0x183, 0x180, 0x180, 0x180, 0x180, 0x183, 0x1c7, 0x0fe, 0x07c,
        ],
        'D' => [
            0x1f8, 0x1fc, 0x18e, 0x187, 0x183, 0x183, 0x183, 0x183, 0x187, 0x18e, 0x1fc, 0x1f8,
        ],
        'E' => [
            0x1ff, 0x1ff, 0x180, 0x180, 0x180, 0x1fc, 0x1fc, 0x180, 0x180, 0x180, 0x1ff, 0x1ff,
        ],
        'F' => [
            0x1ff, 0x1ff, 0x180, 0x180, 0x180, 0x1fc, 0x1fc, 0x180, 0x180, 0x180, 0x180, 0x180,
        ],
        'G' => [
            0x07c, 0x0fe, 0x1c7, 0x183, 0x180, 0x19f, 0x19f, 0x183, 0x183, 0x1c7, 0x0ff, 0x07f,
        ],
        'H' => [
            0x183, 0x183, 0x183, 0x183, 0x183, 0x1ff, 0x1ff, 0x183, 0x183, 0x183, 0x183, 0x183,
        ],
        'I' => [
            0x0fe, 0x0fe, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038, 0x0fe, 0x0fe,
        ],
        'J' => [
            0x03f, 0x03f, 0x006, 0x006, 0x006, 0x006, 0x006, 0x006, 0x186, 0x1ce, 0x0fc, 0x078,
        ],
        'K' => [
            0x183, 0x187, 0x18e, 0x19c, 0x1b8, 0x1f0, 0x1f0, 0x1b8, 0x19c, 0x18e, 0x187, 0x183,
        ],
        'L' => [
            0x180, 0x180, 0x180, 0x180, 0x180, 0x180, 0x180, 0x180, 0x180, 0x180, 0x1ff, 0x1ff,
        ],
        'M' => [
            0x183, 0x1c7, 0x1c7, 0x1ef, 0x1ef, 0x1bb, 0x193, 0x183, 0x183, 0x183, 0x183, 0x183,
        ],
        'N' => [
            0x183, 0x1c3, 0x1e3, 0x1e3, 0x1b3, 0x1bb, 0x19b, 0x19b, 0x18f, 0x18f, 0x187, 0x183,
        ],
        'O' => [
            0x07c, 0x0fe, 0x1c7, 0x183, 0x183, 0x183, 0x183, 0x183, 0x183, 0x1c7, 0x0fe, 0x07c,
        ],
        'P' => [
            0x1fc, 0x1fe, 0x187, 0x183, 0x183, 0x187, 0x1fe, 0x1fc, 0x180, 0x180, 0x180, 0x180,
        ],
        'Q' => [
            0x07c, 0x0fe, 0x1c7, 0x183, 0x183, 0x183, 0x183, 0x193, 0x1bb, 0x1de, 0x0ff, 0x073,
        ],
        'R' => [
            0x1fc, 0x1fe, 0x187, 0x183, 0x187, 0x1fe, 0x1fc, 0x1b8, 0x19c, 0x18e, 0x187, 0x183,
        ],
        'S' => [
            0x07e, 0x0ff, 0x1c0, 0x180, 0x1c0, 0x0fc, 0x07e, 0x007, 0x003, 0x007, 0x1fe, 0x0fc,
        ],
        'T' => [
            0x1ff, 0x1ff, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038,
        ],
        'U' => [
            0x183, 0x183, 0x183, 0x183, 0x183, 0x183, 0x183, 0x183, 0x183, 0x1c7, 0x0fe, 0x07c,
        ],
        'V' => [
            0x183, 0x183, 0x183, 0x183, 0x183, 0x0c6, 0x0c6, 0x0c6, 0x06c, 0x06c, 0x038, 0x010,
        ],
        'W' => [
            0x183, 0x183, 0x183, 0x183, 0x183, 0x193, 0x1bb, 0x1ef, 0x1ef, 0x1c7, 0x1c7, 0x183,
        ],
        'X' => [
            0x183, 0x183, 0x0c6, 0x0ee, 0x07c, 0x038, 0x038, 0x07c, 0x0ee, 0x0c6, 0x183, 0x183,
        ],
        'Y' => [
            0x183, 0x183, 0x0c6, 0x0ee, 0x07c, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038,
        ],
        'Z' => [
            0x1ff, 0x1ff, 0x007, 0x00e, 0x01c, 0x038, 0x070, 0x0e0, 0x1c0, 0x180, 0x1ff, 0x1ff,
        ],
        '1' => [
            0x018, 0x038, 0x078, 0x0d8, 0x018, 0x018, 0x018, 0x018, 0x018, 0x018, 0x0ff, 0x0ff,
        ],
        '2' => [
            0x07c, 0x0fe, 0x1c7, 0x183, 0x007, 0x00e, 0x01c, 0x038, 0x070, 0x0e0, 0x1ff, 0x1ff,
        ],
        '!' => [
            0x038, 0x038, 0x038, 0x038, 0x038, 0x038, 0x010, 0x010, 0, 0, 0x038, 0x038,
        ],
        '¡' => [
            0x038, 0x038, 0, 0, 0x010, 0x010, 0x038, 0x038, 0x038, 0x038, 0x038, 0x038,
        ],
        '-' => [0, 0, 0, 0, 0, 0x07c, 0x07c, 0, 0, 0, 0, 0],
        '.' => [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x038, 0x038],
        _ => [0; 12],
    };
    rows[TOP..TOP + 12].copy_from_slice(&body);
    if ch == 'Ç' {
        rows[16] = 0x018;
        rows[17] = 0x038;
    }
    rows
}

const CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZÁÀÂÃÄÉÈÊËÍÌÎÏÓÒÔÕÖÚÙÛÜÑÇŸ12!¡-.";

pub(super) fn atlas() -> Texture2D {
    let mut img = Image::gen_image_color((COLS * TRACK) as u16, (ROWS * HEIGHT) as u16, BLANK);
    for ch in CHARS.chars() {
        let idx = char_to_atlas_index(ch);
        for (y, bits) in glyph(ch).into_iter().enumerate() {
            for x in 0..WIDTH {
                if bits & (1 << (WIDTH - 1 - x)) != 0 {
                    img.set_pixel(
                        ((idx % COLS) * TRACK + x) as u32,
                        ((idx / COLS) * HEIGHT + y) as u32,
                        WHITE,
                    );
                }
            }
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    tex
}

impl PixelFont {
    pub fn display_width(text: &str) -> f32 {
        (text.chars().count() * TRACK).saturating_sub(TRACK - WIDTH) as f32
    }

    pub fn display_text(&self, text: &str, x: f32, y: f32, fill: Color, highlight: Option<Color>) {
        let paint = |dx: f32, dy: f32, color: Color, h: f32| {
            for (i, ch) in text.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let idx = char_to_atlas_index(ch);
                let area = Rect::new(
                    ((idx % COLS) * TRACK) as f32,
                    ((idx / COLS) * HEIGHT) as f32,
                    WIDTH as f32,
                    h,
                );
                draw_texture_ex(
                    &self.display,
                    x.round() + dx + (i * TRACK) as f32,
                    y.round() + dy - TOP as f32,
                    color,
                    DrawTextureParams {
                        source: Some(area),
                        dest_size: Some(vec2(area.w, area.h)),
                        ..Default::default()
                    },
                );
            }
        };
        if highlight.is_some() {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx != 0 || dy != 0 {
                        paint(dx as f32, dy as f32, BLACK, HEIGHT as f32);
                    }
                }
            }
            paint(0., 2., BLACK, HEIGHT as f32);
        }
        paint(0., 0., fill, HEIGHT as f32);
        if let Some(c) = highlight {
            paint(0., 0., c, (TOP + 3) as f32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capitals_use_the_native_grid() {
        for ch in CHARS.chars() {
            let rows = glyph(ch);
            assert!(rows.iter().all(|&bits| bits < (1 << WIDTH)));
            assert!(rows.iter().any(|&bits| bits != 0));
            assert!(char_to_atlas_index(ch) < COLS * ROWS);
        }
        assert_eq!(glyph('O')[TOP], 0x07c);
        assert_eq!(glyph('O')[TOP + 1], 0x0fe);
    }
}
