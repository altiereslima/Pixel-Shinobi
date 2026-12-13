//! Fonte 100% Pixel-Art (bitmap 5×9 arcade em atlas `FilterMode::Nearest`)
//! com acentuação completa de Português (`Á À Ã Â É Ê Í Ó Ô Õ Ú Ç`) e dos outros idiomas latinos
//! do jogo (`Ñ Ü Ä Ö Ë Ï È Ì Ò Ù Î Û Ÿ ¿ ¡`) —
//! zero fontes vetoriais/normais em toda a interface, HUD, menus e banners!

use macroquad::prelude::*;
mod display;

const GLYPH_W: usize = 5;
const GLYPH_H: usize = 9; // linhas 0..1: acentos; linhas 2..8: corpo 5×7 (com cedilha na linha 8)
const CELL_W: usize = 6;
const CELL_H: usize = 10;
const COLS: usize = 16;
const ROWS: usize = 9; // 96 ASCII + 13 glifos PT-BR (96..=108) + 15 glifos ES/FR/DE/IT (112..=126)
const GLYPH_COUNT: usize = 127;

/// Atlas de fonte pixel-art pré-renderizado em textura `Nearest` (nítido em qualquer escala).
pub struct PixelFont {
    atlas: Texture2D,
    display: Texture2D,
}

impl PixelFont {
    pub fn new() -> Self {
        let tex_w = (COLS * CELL_W) as u16;
        let tex_h = (ROWS * CELL_H) as u16;
        let mut img = Image::gen_image_color(tex_w, tex_h, Color::new(0.0, 0.0, 0.0, 0.0));

        for idx in 0usize..GLYPH_COUNT {
            let cx = (idx % COLS) * CELL_W;
            let cy = (idx / COLS) * CELL_H;
            let bitmap = glyph_rows_by_index(idx);
            for (ry, &bits) in bitmap.iter().enumerate() {
                for rx in 0..GLYPH_W {
                    if (bits >> (4 - rx)) & 1 != 0 {
                        img.set_pixel((cx + rx) as u32, (cy + ry) as u32, WHITE);
                    }
                }
            }
        }

        let atlas = Texture2D::from_image(&img);
        atlas.set_filter(FilterMode::Nearest);
        Self { atlas, display: display::atlas() }
    }

    /// Largura e altura do corpo visual em pixels de tela para a string dada na escala `scale`.
    #[inline]
    pub fn measure(&self, text: &str, scale: f32) -> (f32, f32) {
        let count = text.chars().count();
        if count == 0 {
            return (0.0, 7.0 * scale);
        }
        let w = (count as f32 * 6.0 - 1.0) * scale;
        let h = 7.0 * scale;
        (w, h)
    }

    /// Desenha texto pixel-art puro (alinhado a pixels inteiros, zero borramento).
    /// `y` representa o topo do corpo das letras maiúsculas (os acentos ficam 2*scale acima).
    pub fn draw(&self, text: &str, x: f32, y: f32, scale: f32, color: Color) {
        let s = scale.max(1.0);
        let mut cursor_x = x.floor();
        let py = (y - 2.0 * s).floor();
        let step_x = 6.0 * s;

        for ch in text.chars() {
            if ch != ' ' {
                let idx = char_to_atlas_index(ch);
                let gx = ((idx % COLS) * CELL_W) as f32;
                let gy = ((idx / COLS) * CELL_H) as f32;
                draw_texture_ex(
                    &self.atlas,
                    cursor_x,
                    py,
                    color,
                    DrawTextureParams {
                        dest_size: Some(vec2(GLYPH_W as f32 * s, GLYPH_H as f32 * s)),
                        source: Some(Rect::new(gx, gy, GLYPH_W as f32, GLYPH_H as f32)),
                        ..Default::default()
                    },
                );
            }
            cursor_x += step_x;
        }
    }

    /// Desenha texto pixel-art estilo arcade com contorno preto 8-direções + sombra inferior.
    pub fn draw_outlined(
        &self,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        fill: Color,
        outline: Color,
    ) {
        let s = scale.max(1.0);
        let o = (s * 0.65).ceil().max(1.0);
        let bx = x.floor();
        let by = y.floor();

        let shadow = Color::new(outline.r, outline.g, outline.b, outline.a * 0.85);
        self.draw(text, bx + o, by + o * 1.5, s, shadow);

        for &(ox, oy) in &[
            (-o, -o),
            (0.0, -o),
            (o, -o),
            (-o, 0.0),
            (o, 0.0),
            (-o, o),
            (0.0, o),
            (o, o),
        ] {
            self.draw(text, bx + ox, by + oy, s, outline);
        }

        self.draw(text, bx, by, s, fill);
    }

    /// Desenha texto pixel-art com contorno + destaque luminoso no topo (efeito arcade 16-bit!).
    pub fn draw_arcade(
        &self,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        top_highlight: Color,
        main_fill: Color,
        outline: Color,
    ) {
        let s = scale.max(1.0);
        let bx = x.floor();
        let by = y.floor();
        self.draw_outlined(text, bx, by, s, main_fill, outline);

        // Faixa superior de brilho 16-bit usando recorte das linhas 0..4 do glifo (acento + topo)
        let mut cursor_x = bx;
        let py = (by - 2.0 * s).floor();
        let step_x = 6.0 * s;
        for ch in text.chars() {
            if ch != ' ' {
                let idx = char_to_atlas_index(ch);
                let gx = ((idx % COLS) * CELL_W) as f32;
                let gy = ((idx / COLS) * CELL_H) as f32;
                draw_texture_ex(
                    &self.atlas,
                    cursor_x,
                    py,
                    top_highlight,
                    DrawTextureParams {
                        dest_size: Some(vec2(GLYPH_W as f32 * s, 4.0 * s)),
                        source: Some(Rect::new(gx, gy, GLYPH_W as f32, 4.0)),
                        ..Default::default()
                    },
                );
            }
            cursor_x += step_x;
        }
    }

    /// Helper para desenhar centralizado horizontalmente em `cx`.
    pub fn draw_centered_outlined(
        &self,
        text: &str,
        cx: f32,
        y: f32,
        scale: f32,
        fill: Color,
        outline: Color,
    ) {
        let (w, _) = self.measure(text, scale);
        self.draw_outlined(text, cx - w * 0.5, y, scale, fill, outline);
    }

    /// Helper para desenhar centralizado com estilo arcade 16-bit.
    pub fn draw_centered_arcade(
        &self,
        text: &str,
        cx: f32,
        y: f32,
        scale: f32,
        top_highlight: Color,
        main_fill: Color,
        outline: Color,
    ) {
        let (w, _) = self.measure(text, scale);
        self.draw_arcade(text, cx - w * 0.5, y, scale, top_highlight, main_fill, outline);
    }

    /// Helper para desenhar alinhado à direita em `right_x`.
    pub fn draw_right_outlined(
        &self,
        text: &str,
        right_x: f32,
        y: f32,
        scale: f32,
        fill: Color,
        outline: Color,
    ) {
        let (w, _) = self.measure(text, scale);
        self.draw_outlined(text, right_x - w, y, scale, fill, outline);
    }
}

#[inline]
fn char_to_atlas_index(ch: char) -> usize {
    match ch {
        'Á' | 'á' => 96,
        'À' | 'à' => 97,
        'Ã' | 'ã' => 98,
        'Â' | 'â' => 99,
        'É' | 'é' => 100,
        'Ê' | 'ê' => 101,
        'Í' | 'í' => 102,
        'Ó' | 'ó' => 103,
        'Ô' | 'ô' => 104,
        'Õ' | 'õ' => 105,
        'Ú' | 'ú' => 106,
        'Ç' | 'ç' => 107,
        '·' | '•' => 108,
        'Ñ' | 'ñ' => 112,
        'Ü' | 'ü' => 113,
        'Ä' | 'ä' => 114,
        'Ö' | 'ö' => 115,
        'Ë' | 'ë' => 116,
        'Ï' | 'ï' => 117,
        'È' | 'è' => 118,
        'Ì' | 'ì' => 119,
        'Ò' | 'ò' => 120,
        'Ù' | 'ù' => 121,
        'Î' | 'î' => 122,
        'Û' | 'û' => 123,
        'Ÿ' | 'ÿ' => 124,
        '¿' => 125,
        '¡' => 126,
        '×' => (b'X' - 32) as usize,
        '—' | '–' => (b'-' - 32) as usize,
        other => {
            let b = other as u32;
            if (32..=126).contains(&b) {
                (b - 32) as usize
            } else {
                (b'?' - 32) as usize
            }
        }
    }
}

fn pack_7_to_9(accent: [u8; 2], body: [u8; 7]) -> [u8; 9] {
    [
        accent[0], accent[1], body[0], body[1], body[2], body[3], body[4], body[5], body[6],
    ]
}

fn glyph_rows_by_index(idx: usize) -> [u8; 9] {
    if idx < 96 {
        return pack_7_to_9([0, 0], ascii_glyph_rows((idx + 32) as u8));
    }
    const ACUTE: [u8; 2] = [0b00010, 0b00100];
    const GRAVE: [u8; 2] = [0b01000, 0b00100];
    const TILDE: [u8; 2] = [0b01010, 0b10100];
    const CIRC: [u8; 2] = [0b00100, 0b01010];
    const DIAER: [u8; 2] = [0b01010, 0b00000];

    match idx {
        96 => pack_7_to_9(ACUTE, ascii_glyph_rows(b'A')),
        97 => pack_7_to_9(GRAVE, ascii_glyph_rows(b'A')),
        98 => pack_7_to_9(TILDE, ascii_glyph_rows(b'A')),
        99 => pack_7_to_9(CIRC, ascii_glyph_rows(b'A')),
        100 => pack_7_to_9(ACUTE, ascii_glyph_rows(b'E')),
        101 => pack_7_to_9(CIRC, ascii_glyph_rows(b'E')),
        102 => pack_7_to_9(ACUTE, ascii_glyph_rows(b'I')),
        103 => pack_7_to_9(ACUTE, ascii_glyph_rows(b'O')),
        104 => pack_7_to_9(CIRC, ascii_glyph_rows(b'O')),
        105 => pack_7_to_9(TILDE, ascii_glyph_rows(b'O')),
        106 => pack_7_to_9(ACUTE, ascii_glyph_rows(b'U')),
        // Ç: corpo do C + cedilha nítida na base
        107 => [
            0b00000,
            0b00000,
            0b01110,
            0b10001,
            0b10000,
            0b10000,
            0b10001,
            0b01110,
            0b00110,
        ],
        // · ponto central elegante
        108 => [
            0b00000,
            0b00000,
            0b00000,
            0b00000,
            0b00100,
            0b00100,
            0b00000,
            0b00000,
            0b00000,
        ],
        // Espanhol, francês, alemão e italiano
        112 => pack_7_to_9(TILDE, ascii_glyph_rows(b'N')),
        113 => pack_7_to_9(DIAER, ascii_glyph_rows(b'U')),
        114 => pack_7_to_9(DIAER, ascii_glyph_rows(b'A')),
        115 => pack_7_to_9(DIAER, ascii_glyph_rows(b'O')),
        116 => pack_7_to_9(DIAER, ascii_glyph_rows(b'E')),
        117 => pack_7_to_9(DIAER, ascii_glyph_rows(b'I')),
        118 => pack_7_to_9(GRAVE, ascii_glyph_rows(b'E')),
        119 => pack_7_to_9(GRAVE, ascii_glyph_rows(b'I')),
        120 => pack_7_to_9(GRAVE, ascii_glyph_rows(b'O')),
        121 => pack_7_to_9(GRAVE, ascii_glyph_rows(b'U')),
        122 => pack_7_to_9(CIRC, ascii_glyph_rows(b'I')),
        123 => pack_7_to_9(CIRC, ascii_glyph_rows(b'U')),
        124 => pack_7_to_9(DIAER, ascii_glyph_rows(b'Y')),
        // ¿ e ¡ invertidos (espanhol)
        125 => pack_7_to_9([0, 0], [0b00100, 0b00000, 0b00100, 0b01100, 0b10000, 0b10001, 0b01110]),
        126 => pack_7_to_9([0, 0], [0b00100, 0b00000, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100]),
        _ => pack_7_to_9([0, 0], ascii_glyph_rows(b'?')),
    }
}

/// Glifos 5×7 em estilo pixel-art arcade encorpado (ASCII 32..=127).
fn ascii_glyph_rows(code: u8) -> [u8; 7] {
    if code.is_ascii_lowercase() {
        return lower_glyph_rows(code);
    }
    match code {
        b' ' => [0, 0, 0, 0, 0, 0, 0],
        b'!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        b'"' => [0b01010, 0b01010, 0b01010, 0b00000, 0b00000, 0b00000, 0b00000],
        b'#' => [0b01010, 0b11111, 0b01010, 0b01010, 0b11111, 0b01010, 0b00000],
        b'$' => [0b00100, 0b01111, 0b10100, 0b01110, 0b00101, 0b11110, 0b00100],
        b'%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        b'&' => [0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101],
        b'\'' => [0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000, 0b00000],
        b'(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        b')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        b'*' => [0b00000, 0b00100, 0b10101, 0b01110, 0b10101, 0b00100, 0b00000],
        b'+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        b',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        b'-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        b'.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        b'/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        b'0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        b'1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        b'3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        b'4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        b'5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        b'6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        b'7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        b'8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        b'9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        b':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        b';' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b01000],
        b'<' => [0b00010, 0b00100, 0b01000, 0b10000, 0b01000, 0b00100, 0b00010],
        b'=' => [0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000],
        b'>' => [0b01000, 0b00100, 0b00010, 0b00001, 0b00010, 0b00100, 0b01000],
        b'?' => [0b01110, 0b10001, 0b00001, 0b00110, 0b00100, 0b00000, 0b00100],
        b'@' => [0b01110, 0b10001, 0b10111, 0b10101, 0b10110, 0b10000, 0b01110],
        b'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        b'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        b'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        b'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        b'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        b'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        b'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111],
        b'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        b'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        b'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        b'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        b'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        b'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        b'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        b'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        b'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        b'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        b'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        b'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        b'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        b'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        b'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        b'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        b'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        b'[' => [0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110],
        b'\\' => [0b10000, 0b01000, 0b01000, 0b00100, 0b00010, 0b00010, 0b00001],
        b']' => [0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110],
        b'^' => [0b00100, 0b01010, 0b10001, 0b00000, 0b00000, 0b00000, 0b00000],
        b'_' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111],
        b'`' => [0b01000, 0b00100, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
        b'{' => [0b00110, 0b00100, 0b00100, 0b01000, 0b00100, 0b00100, 0b00110],
        b'|' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        b'}' => [0b01100, 0b00100, 0b00100, 0b00010, 0b00100, 0b00100, 0b01100],
        b'~' => [0b00000, 0b00000, 0b01001, 0b10110, 0b00000, 0b00000, 0b00000],
        _ => [0b01110, 0b10001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100],
    }
}

fn lower_glyph_rows(c: u8) -> [u8; 7] {
    match c {
        b'a' => [0b00000, 0b00000, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111],
        b'b' => [0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b11110],
        b'c' => [0b00000, 0b00000, 0b01110, 0b10000, 0b10000, 0b10001, 0b01110],
        b'd' => [0b00001, 0b00001, 0b01111, 0b10001, 0b10001, 0b10001, 0b01111],
        b'e' => [0b00000, 0b00000, 0b01110, 0b10001, 0b11111, 0b10000, 0b01110],
        b'f' => [0b00110, 0b01001, 0b01000, 0b11100, 0b01000, 0b01000, 0b01000],
        b'g' => [0b00000, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b01110],
        b'h' => [0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b10001],
        b'i' => [0b00100, 0b00000, 0b01100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'j' => [0b00010, 0b00000, 0b00110, 0b00010, 0b00010, 0b10010, 0b01100],
        b'k' => [0b10000, 0b10000, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010],
        b'l' => [0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        b'm' => [0b00000, 0b00000, 0b11010, 0b10101, 0b10101, 0b10001, 0b10001],
        b'n' => [0b00000, 0b00000, 0b11110, 0b10001, 0b10001, 0b10001, 0b10001],
        b'o' => [0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110],
        b'p' => [0b00000, 0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000],
        b'q' => [0b00000, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001],
        b'r' => [0b00000, 0b00000, 0b10110, 0b11001, 0b10000, 0b10000, 0b10000],
        b's' => [0b00000, 0b00000, 0b01111, 0b10000, 0b01110, 0b00001, 0b11110],
        b't' => [0b01000, 0b01000, 0b11100, 0b01000, 0b01000, 0b01001, 0b00110],
        b'u' => [0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b10011, 0b01101],
        b'v' => [0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        b'w' => [0b00000, 0b00000, 0b10001, 0b10001, 0b10101, 0b10101, 0b01010],
        b'x' => [0b00000, 0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001],
        b'y' => [0b00000, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        b'z' => [0b00000, 0b00000, 0b11111, 0b00010, 0b00100, 0b01000, 0b11111],
        _ => [0, 0, 0, 0, 0, 0, 0],
    }
}
