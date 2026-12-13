//! Interface 100% Pixel-Art (Menus Profissionais, Opções de Vídeo, HUD Rebitado com Retratos
//! e Botões Pixel-Art de Controle Xbox & PlayStation) — ZERO fontes normais em todo o jogo!

mod arcade;
use crate::i18n::{tr, trf};
use macroquad::prelude::*;

use crate::constants::*;
use crate::game::{
    GameMode, GameState, MatchOutcome, MenuPage, OptionsTab, PausePage,
};
use crate::gamepad::ControllerStyle;
use crate::pixel_font::PixelFont;
use crate::video::{monitor_resolution, DisplayMode};

/// Identificadores de ícones pixel-art de controle (renderizados em estilo Xbox ou PlayStation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum PadIcon {
    Confirm, // Xbox A (verde) | PS Cross (azul)
    Back,    // Xbox B (vermelho) | PS Circle (vermelho)
    ActionX, // Xbox X (azul) | PS Square (rosa)
    ActionY, // Xbox Y (amarelo) | PS Triangle (verde)
    DPad,
    Lb, // LB | L1
    Rb, // RB | R1
    Lt, // LT | L2
    Rt, // RT | R2
    Menu,
}

/// Teclas mostradas nos prompts quando o jogador está no teclado (nenhum controle conectado).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyIcon {
    Wasd,
    Q,
    F3,
    Esc,
    Enter,
    Tab,
}

impl KeyIcon {
    pub const ALL: [KeyIcon; 6] = [
        KeyIcon::Wasd,
        KeyIcon::Q,
        KeyIcon::F3,
        KeyIcon::Esc,
        KeyIcon::Enter,
        KeyIcon::Tab,
    ];

    pub fn label(self) -> &'static str {
        match self {
            KeyIcon::Wasd => "WASD",
            KeyIcon::Q => "Q",
            KeyIcon::F3 => "F3",
            KeyIcon::Esc => "ESC",
            KeyIcon::Enter => "ENTER",
            KeyIcon::Tab => "TAB",
        }
    }
}

/// Um prompt das barras inferiores: botão de controle (Xbox/PS) ou tecla do teclado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prompt {
    Pad(PadIcon),
    Key(KeyIcon),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortraitKind {
    BlueNinja,
    OrangeNinja,
    GreenNinja,
    ShadowNinja,
    CrimsonBoss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PortraitMood {
    Normal,
    Stunned,
    Ko,
}

/// Todos os sprites e a fonte pixel-art pré-renderizados em textura `FilterMode::Nearest`.
pub struct PixelUi {
    pub font: PixelFont,
    heads: [Texture2D; 5],
    // Botões Xbox
    xb_a: Texture2D,
    xb_b: Texture2D,
    xb_x: Texture2D,
    xb_y: Texture2D,
    xb_lb: Texture2D,
    xb_rb: Texture2D,
    xb_lt: Texture2D,
    xb_rt: Texture2D,
    // Botões PlayStation
    ps_cross: Texture2D,
    ps_circle: Texture2D,
    ps_square: Texture2D,
    ps_triangle: Texture2D,
    ps_l1: Texture2D,
    ps_r1: Texture2D,
    ps_l2: Texture2D,
    ps_r2: Texture2D,
    // Compartilhados
    dpad: Texture2D,
    menu_btn: Texture2D,
    // Teclas do teclado (na ordem de `KeyIcon::ALL`)
    keys: [Texture2D; 6],
    katana_emblem: Texture2D,
    // Retratos [kind: 5][mood: 3]
    portraits: [[Texture2D; 3]; 5],
}

impl PixelUi {
    pub fn new() -> Self {
        let font = PixelFont::new();

        // Botões de face: tecla clara com glifo colorido (Xbox: letras | PlayStation: símbolos)
        let xb_a = bake_face_btn(&GLYPH_A, Color::from_hex(0x35a046));
        let xb_b = bake_face_btn(&GLYPH_B, Color::from_hex(0xd23c36));
        let xb_x = bake_face_btn(&GLYPH_X, Color::from_hex(0x3672d2));
        let xb_y = bake_face_btn(&GLYPH_Y, Color::from_hex(0xd08e12));

        let ps_cross = bake_face_btn(&GLYPH_CROSS, Color::from_hex(0x3a80d6));
        let ps_circle = bake_face_btn(&GLYPH_CIRCLE, Color::from_hex(0xd84242));
        let ps_square = bake_face_btn(&GLYPH_SQUARE, Color::from_hex(0xc84aac));
        let ps_triangle = bake_face_btn(&GLYPH_TRIANGLE, Color::from_hex(0x2c9e6e));

        let xb_lb = bake_bumper_btn("LB", true);
        let xb_rb = bake_bumper_btn("RB", false);
        let xb_lt = bake_trigger_btn("LT", true);
        let xb_rt = bake_trigger_btn("RT", false);

        let ps_l1 = bake_bumper_btn("L1", true);
        let ps_r1 = bake_bumper_btn("R1", false);
        let ps_l2 = bake_trigger_btn("L2", true);
        let ps_r2 = bake_trigger_btn("R2", false);

        let dpad = bake_dpad_icon();
        let menu_btn = bake_menu_icon();
        let keys = KeyIcon::ALL.map(|k| finalize_nearest(&keycap_image(k.label())));
        let katana_emblem = bake_katana_emblem();

        let kinds = [
            PortraitKind::BlueNinja,
            PortraitKind::OrangeNinja,
            PortraitKind::GreenNinja,
            PortraitKind::ShadowNinja,
            PortraitKind::CrimsonBoss,
        ];
        let moods = [PortraitMood::Normal, PortraitMood::Stunned, PortraitMood::Ko];
        let portraits = kinds.map(|k| moods.map(|m| bake_ninja_portrait(k, m)));

        Self {
            font,
            heads: std::array::from_fn(crate::render_pixel::portrait),
            xb_a,
            xb_b,
            xb_x,
            xb_y,
            xb_lb,
            xb_rb,
            xb_lt,
            xb_rt,
            ps_cross,
            ps_circle,
            ps_square,
            ps_triangle,
            ps_l1,
            ps_r1,
            ps_l2,
            ps_r2,
            dpad,
            menu_btn,
            keys,
            katana_emblem,
            portraits,
        }
    }

    pub fn icon_texture(&self, style: ControllerStyle, icon: PadIcon) -> &Texture2D {
        match (style, icon) {
            (ControllerStyle::Xbox, PadIcon::Confirm) => &self.xb_a,
            (ControllerStyle::Xbox, PadIcon::Back) => &self.xb_b,
            (ControllerStyle::Xbox, PadIcon::ActionX) => &self.xb_x,
            (ControllerStyle::Xbox, PadIcon::ActionY) => &self.xb_y,
            (ControllerStyle::Xbox, PadIcon::Lb) => &self.xb_lb,
            (ControllerStyle::Xbox, PadIcon::Rb) => &self.xb_rb,
            (ControllerStyle::Xbox, PadIcon::Lt) => &self.xb_lt,
            (ControllerStyle::Xbox, PadIcon::Rt) => &self.xb_rt,
            (ControllerStyle::PlayStation, PadIcon::Confirm) => &self.ps_cross,
            (ControllerStyle::PlayStation, PadIcon::Back) => &self.ps_circle,
            (ControllerStyle::PlayStation, PadIcon::ActionX) => &self.ps_square,
            (ControllerStyle::PlayStation, PadIcon::ActionY) => &self.ps_triangle,
            (ControllerStyle::PlayStation, PadIcon::Lb) => &self.ps_l1,
            (ControllerStyle::PlayStation, PadIcon::Rb) => &self.ps_r1,
            (ControllerStyle::PlayStation, PadIcon::Lt) => &self.ps_l2,
            (ControllerStyle::PlayStation, PadIcon::Rt) => &self.ps_r2,
            (_, PadIcon::DPad) => &self.dpad,
            (_, PadIcon::Menu) => &self.menu_btn,
        }
    }

    /// Desenha o ícone centrado verticalmente na faixa `[y, y + height]`; devolve a largura usada.
    pub fn draw_icon(&self, style: ControllerStyle, icon: PadIcon, x: f32, y: f32, height: f32) -> f32 {
        self.draw_prompt_icon(style, Prompt::Pad(icon), x, y, height)
    }

    fn prompt_texture(&self, style: ControllerStyle, p: Prompt) -> &Texture2D {
        match p {
            Prompt::Pad(icon) => self.icon_texture(style, icon),
            Prompt::Key(k) => &self.keys[k as usize],
        }
    }

    /// Tamanho em tela de um ícone: escala **inteira** comum a todos os botões e teclas (grade de
    /// 13 px de altura nativa), para nenhum pixel sair esticado — a mesma grade da fonte pixel-art.
    pub fn prompt_size(&self, style: ControllerStyle, p: Prompt, height: f32) -> (f32, f32) {
        let tex = self.prompt_texture(style, p);
        let s = (height / BTN_GRID_H).round().max(1.0);
        (tex.width() * s, tex.height() * s)
    }

    pub fn draw_prompt_icon(&self, style: ControllerStyle, p: Prompt, x: f32, y: f32, height: f32) -> f32 {
        let tex = self.prompt_texture(style, p);
        let (w, h) = self.prompt_size(style, p, height);
        draw_texture_ex(
            tex,
            x.floor(),
            (y + (height - h) * 0.5).floor(),
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
        w
    }

    pub fn draw_portrait(
        &self,
        kind: PortraitKind,
        mood: PortraitMood,
        x: f32,
        y: f32,
        size: f32,
        flip_x: bool,
    ) {
        let ki = match kind {
            PortraitKind::BlueNinja => 0,
            PortraitKind::OrangeNinja => 1,
            PortraitKind::GreenNinja => 2,
            PortraitKind::ShadowNinja => 3,
            PortraitKind::CrimsonBoss => 4,
        };
        let mi = match mood {
            PortraitMood::Normal => 0,
            PortraitMood::Stunned => 1,
            PortraitMood::Ko => 2,
        };
        draw_texture_ex(
            &self.portraits[ki][mi],
            x.floor(),
            y.floor(),
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(size.floor(), size.floor())),
                flip_x,
                ..Default::default()
            },
        );
    }

    /// Placa de aço/ferro rebitada estilo `LEVEL 9: SURVIVAL III` do mockup!
    pub fn draw_riveted_plate(&self, x: f32, y: f32, w: f32, h: f32, dark_fill: Color, frame_hi: Color) {
        let x = x.floor();
        let y = y.floor();
        let w = w.floor();
        let h = h.floor();

        // Sombra projetada pixelada
        draw_rectangle(x + 4.0, y + 4.0, w, h, Color::new(0.02, 0.03, 0.06, 0.62));
        // Contorno preto grosso externo
        draw_rectangle(x - 2.0, y - 2.0, w + 4.0, h + 4.0, Color::new(0.04, 0.05, 0.08, 1.0));
        // Moldura metálica principal
        draw_rectangle(x, y, w, h, Color::new(0.32, 0.35, 0.42, 1.0));
        // Chanfro luminoso topo/esquerda + sombra base/direita
        draw_rectangle(x, y, w, 3.0, frame_hi);
        draw_rectangle(x, y, 3.0, h, frame_hi);
        draw_rectangle(x, y + h - 3.0, w, 3.0, Color::new(0.14, 0.16, 0.21, 1.0));
        draw_rectangle(x + w - 3.0, y, 3.0, h, Color::new(0.14, 0.16, 0.21, 1.0));
        // Interior escuro rebaixado
        let pad = 6.0;
        draw_rectangle(
            x + pad - 1.0,
            y + pad - 1.0,
            w - pad * 2.0 + 2.0,
            h - pad * 2.0 + 2.0,
            Color::new(0.05, 0.06, 0.09, 1.0),
        );
        draw_rectangle(x + pad, y + pad, w - pad * 2.0, h - pad * 2.0, dark_fill);
        // Brilho sutil na linha interna superior
        draw_rectangle(
            x + pad,
            y + pad,
            w - pad * 2.0,
            2.0,
            Color::new(1.0, 1.0, 1.0, 0.06),
        );

        // 4 Rebites metálicos nos cantos
        let r_off = 3.0;
        for &(rx, ry) in &[
            (x + r_off, y + r_off),
            (x + w - r_off - 4.0, y + r_off),
            (x + r_off, y + h - r_off - 4.0),
            (x + w - r_off - 4.0, y + h - r_off - 4.0),
        ] {
            draw_rectangle(rx, ry, 4.0, 4.0, Color::new(0.06, 0.07, 0.10, 1.0));
            draw_rectangle(rx + 1.0, ry + 1.0, 2.0, 2.0, Color::new(0.76, 0.80, 0.88, 1.0));
        }
    }

    /// =========================================================================
    /// MENU PRINCIPAL & SUBMENUS PROFISSIONAIS — PIXEL SHINOBI × DUSK PATROL
    /// =========================================================================
    pub fn draw_menu(
        &self,
        gs: &GameState,
        p1_pad_connected: bool,
        p2_pad_connected: bool,
        classic_bg: bool,
    ) {
        if gs.cfg.visual_style == crate::video::VisualStyle::Stack {
            self.modern_menu(gs,p1_pad_connected);
            return;
        }
        let sw = screen_width();
        let sh = screen_height();
        let ui_s = (sw / 1280.0).min(sh / 720.0).clamp(0.76, 1.48);
        let t = get_time() as f32;

        let top_h = (44.0 * ui_s).round();
        let bot_h = (44.0 * ui_s).round();
        let frame_m = (10.0 * ui_s).round();

        // 1. MOLDURA CINEMATOGRÁFICA DUSK PATROL (deixa a cena pixel-art respirar no palco!)
        let chrome_bg = Color::new(0.075, 0.088, 0.118, 1.0);
        let chrome_line = Color::new(0.24, 0.28, 0.36, 1.0);
        // Barras superior, inferior e filetes laterais grafite escuro
        draw_rectangle(0.0, 0.0, sw, top_h, chrome_bg);
        draw_rectangle(0.0, sh - bot_h, sw, bot_h, chrome_bg);
        draw_rectangle(0.0, top_h, frame_m, sh - top_h - bot_h, chrome_bg);
        draw_rectangle(sw - frame_m, top_h, frame_m, sh - top_h - bot_h, chrome_bg);

        // Véu suave em gradiente horizontal atrás do painel esquerdo (sem corte vertical duro no céu!)
        let veil_w = if gs.menu_page == MenuPage::Main {
            sw * 0.62
        } else {
            sw * 0.72
        };
        let veil_max = if classic_bg { 0.44 } else { 0.28 };
        let steps = 18usize;
        let span = (veil_w - frame_m).max(1.0);
        let strip_w = span / steps as f32 + 1.0;
        for s_i in 0..steps {
            let u = s_i as f32 / steps as f32;
            let a = veil_max * (1.0 - u) * (1.0 - u);
            draw_rectangle(
                frame_m + u * span,
                top_h,
                strip_w,
                sh - top_h - bot_h,
                Color::new(0.03, 0.04, 0.08, a),
            );
        }

        // Moldura hairline nítida ao redor da janela de arte pixelada (assinatura Dusk Patrol!)
        draw_rectangle_lines(
            frame_m,
            top_h,
            sw - frame_m * 2.0,
            sh - top_h - bot_h,
            2.0,
            chrome_line,
        );
        // Detalhes dourados nos 4 cantos da moldura do palco
        let corner = (10.0 * ui_s).round();
        let gold_dim = Color::new(0.92, 0.74, 0.32, 0.85);
        draw_rectangle(frame_m, top_h, corner, 2.0, gold_dim);
        draw_rectangle(frame_m, top_h, 2.0, corner, gold_dim);
        draw_rectangle(sw - frame_m - corner, top_h, corner, 2.0, gold_dim);
        draw_rectangle(sw - frame_m - 2.0, top_h, 2.0, corner, gold_dim);
        draw_rectangle(frame_m, sh - bot_h - 2.0, corner, 2.0, gold_dim);
        draw_rectangle(sw - frame_m - corner, sh - bot_h - 2.0, corner, 2.0, gold_dim);

        // 2. BARRA SUPERIOR EDITORIAL (Emblema + PIXEL SHINOBI à esquerda | Pílulas de Vídeo/Som à direita)
        let emb_sz = (28.0 * ui_s).round();
        let emb_x = frame_m + 4.0;
        let emb_y = ((top_h - emb_sz) * 0.5).floor();
        draw_texture_ex(
            &self.katana_emblem,
            emb_x,
            emb_y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(emb_sz, emb_sz)),
                ..Default::default()
            },
        );
        let brand_sc = (2.4 * ui_s).round().max(2.0);
        self.font.draw_arcade(
            "PIXEL SHINOBI",
            emb_x + emb_sz + 10.0 * ui_s,
            ((top_h - 7.0 * brand_sc) * 0.5).floor(),
            brand_sc,
            Color::new(1.0, 0.96, 0.74, 1.0),
            Color::new(0.96, 0.76, 0.28, 1.0),
            Color::new(0.05, 0.04, 0.02, 1.0),
        );
        let (brand_w, _) = self.font.measure("PIXEL SHINOBI", brand_sc);
        let tag_sc = (1.45 * ui_s).max(1.0).round();
        let stage_tag = format!("//  {}", gs.cfg.stage.name().to_uppercase());
        self.font.draw_outlined(
            &stage_tag,
            emb_x + emb_sz + 24.0 * ui_s + brand_w,
            ((top_h - 7.0 * tag_sc) * 0.5).floor(),
            tag_sc,
            Color::new(0.64, 0.72, 0.84, 1.0),
            Color::new(0.03, 0.04, 0.07, 1.0),
        );

        // Pílulas de telemetria no canto superior direito (estilo Dusk Patrol `Sound off` + fullscreen!)
        let (mon_w, mon_h) = monitor_resolution();
        let disp_pill = match gs.video.display_mode {
            DisplayMode::Fullscreen => trf("TELA CHEIA {}x{}", &[&mon_w, &mon_h]),
            DisplayMode::Windowed => trf("JANELA {}", &[&gs.video.window_res.name()]),
        };
        let vsync_pill = if gs.video.vsync { "VSYNC ON" } else { "VSYNC OFF" };
        let sound_pill = if gs.sound.enabled { tr("SOM ON") } else { tr("SOM OFF") };
        let mut pill_right = sw - frame_m;
        let pill_sc = (1.35 * ui_s).max(1.0).round();
        let pill_h = (24.0 * ui_s).round();
        let pill_y = ((top_h - pill_h) * 0.5).floor();
        for &(txt, col) in &[
            (
                sound_pill,
                if gs.sound.enabled {
                    Color::new(0.84, 0.90, 0.96, 1.0)
                } else {
                    Color::new(0.96, 0.46, 0.44, 1.0)
                },
            ),
            (
                vsync_pill,
                if gs.video.vsync {
                    Color::new(0.46, 0.96, 0.62, 1.0)
                } else {
                    Color::new(1.0, 0.68, 0.30, 1.0)
                },
            ),
            (disp_pill.as_str(), Color::new(0.98, 0.84, 0.42, 1.0)),
        ] {
            let (tw, _) = self.font.measure(txt, pill_sc);
            let pw = tw + 18.0 * ui_s;
            let px = (pill_right - pw).floor();
            draw_rectangle(px, pill_y, pw, pill_h, Color::new(0.12, 0.14, 0.19, 1.0));
            draw_rectangle_lines(px, pill_y, pw, pill_h, 1.5, Color::new(0.28, 0.33, 0.43, 1.0));
            self.font.draw_outlined(
                txt,
                px + 9.0 * ui_s,
                pill_y + (pill_h - 7.0 * pill_sc) * 0.5,
                pill_sc,
                col,
                Color::new(0.03, 0.04, 0.07, 1.0),
            );
            pill_right = px - 8.0 * ui_s;
        }

        // 3. PAINEL LATERAL ESQUERDO ESTILO COCKPIT DUSK PATROL (palco livre à direita!)
        let stage_x = frame_m + 18.0 * ui_s;
        let stage_y = top_h + 16.0 * ui_s;
        let stage_h = sh - top_h - bot_h - 32.0 * ui_s;

        // Bloco de Logotipo Monumental no topo da coluna esquerda
        let panel_w = match gs.menu_page {
            MenuPage::Main => (560.0 * ui_s).min(sw * 0.52),
            _ => (690.0 * ui_s).min(sw * 0.64),
        };
        let hero_h = if gs.menu_page == MenuPage::Main {
            86.0 * ui_s
        } else {
            0.0
        };

        if gs.menu_page == MenuPage::Main {
            let title_sc = (4.2 * ui_s).round().max(2.0);
            self.font.draw_arcade(
                "PIXEL SHINOBI",
                stage_x + 4.0,
                stage_y + 4.0,
                title_sc,
                Color::new(1.0, 0.97, 0.78, 1.0),
                Color::new(0.98, 0.74, 0.22, 1.0),
                Color::new(0.06, 0.04, 0.02, 1.0),
            );
            // Barrinhas segmentadas estilo medidor do cockpit do Dusk Patrol!
            let seg_y = stage_y + 7.0 * title_sc + 12.0 * ui_s;
            for s_i in 0..16 {
                let sx = stage_x + 4.0 + (s_i as f32) * 11.0 * ui_s;
                let active = s_i < 11;
                let col = if s_i < 8 {
                    Color::new(0.96, 0.76, 0.26, 0.95)
                } else if active {
                    Color::new(0.42, 0.88, 1.0, 0.95)
                } else {
                    Color::new(0.24, 0.28, 0.36, 0.75)
                };
                draw_rectangle(sx, seg_y, 7.0 * ui_s, 6.0 * ui_s, col);
            }
            let pad_badge = match (p1_pad_connected, p2_pad_connected) {
                (true, true) => trf("2 CONTROLES {}", &[&gs.controller_style.name()]),
                (true, false) => trf("CONTROLE {} CONECTADO", &[&gs.controller_style.name()]),
                _ => tr("TECLADO / CONTROLE  (MOUSE OFF)").to_string(),
            };
            self.font.draw_outlined(
                &pad_badge,
                stage_x + 4.0,
                seg_y + 13.0 * ui_s,
                (1.4 * ui_s).max(1.0).round(),
                Color::new(0.76, 0.86, 0.96, 1.0),
                Color::new(0.03, 0.04, 0.08, 1.0),
            );
        }

        let panel_y = stage_y + hero_h;
        let panel_h = (stage_h - hero_h).clamp(320.0 * ui_s, 520.0 * ui_s);

        self.draw_riveted_plate(
            stage_x,
            panel_y,
            panel_w,
            panel_h,
            Color::new(0.075, 0.092, 0.135, 0.91),
            Color::new(0.56, 0.62, 0.74, 1.0),
        );

        match gs.menu_page {
            MenuPage::Main => {
                self.draw_menu_page_main(gs, stage_x, panel_y, panel_w, panel_h, ui_s, t)
            }
            MenuPage::Battle => {
                self.draw_menu_page_battle(gs, stage_x, panel_y, panel_w, panel_h, ui_s, t)
            }
            MenuPage::Versus => {
                self.draw_menu_page_versus(gs, stage_x, panel_y, panel_w, panel_h, ui_s, t)
            }
            MenuPage::Coop => {
                self.draw_menu_page_coop(gs, stage_x, panel_y, panel_w, panel_h, ui_s, t)
            }
            MenuPage::Options => self.draw_options_panel(
                gs,
                gs.options_tab,
                gs.menu_cursor,
                stage_x,
                panel_y,
                panel_w,
                panel_h,
                ui_s,
                t,
                false,
            ),
        }

        // 4. CARTÃO PREVIEW COMPACTO NO CANTO SUPERIOR DIREITO (estilo widget `Chase ///` do Dusk Patrol!)
        self.draw_dusk_preview_card(gs, sw, top_h, frame_m, ui_s);

        // 5. BARRA INFERIOR DUSK PATROL (Botões Xbox/PS à esquerda + Atalhos/Shurikens à direita)
        self.draw_menu_footer_bar(gs, p1_pad_connected, sw, sh, bot_h, frame_m, ui_s);

        if gs.video.show_fps {
            self.draw_fps_badge(gs.fps_smoothed, sw, ui_s);
        }
    }

    /// Cartão flutuante discreto no canto superior direito do palco (inspirado no badge `Chase ///` do Dusk Patrol)
    fn draw_dusk_preview_card(
        &self,
        gs: &GameState,
        sw: f32,
        top_h: f32,
        frame_m: f32,
        ui_s: f32,
    ) {
        let card_w = (262.0 * ui_s).min(sw * 0.28);
        let card_h = 104.0 * ui_s;
        let cx = sw - frame_m - card_w - 16.0 * ui_s;
        let cy = top_h + 16.0 * ui_s;

        // Só desenha se não encostar no painel principal
        let panel_right = frame_m
            + 18.0 * ui_s
            + match gs.menu_page {
                MenuPage::Main => (560.0 * ui_s).min(sw * 0.52),
                _ => (690.0 * ui_s).min(sw * 0.64),
            };
        if cx < panel_right + 16.0 * ui_s {
            return;
        }

        draw_rectangle(cx + 3.0, cy + 3.0, card_w, card_h, Color::new(0.02, 0.03, 0.06, 0.58));
        draw_rectangle(cx, cy, card_w, card_h, Color::new(0.08, 0.10, 0.15, 0.88));
        draw_rectangle_lines(cx, cy, card_w, card_h, 2.0, Color::new(0.36, 0.42, 0.54, 0.95));
        draw_rectangle(cx, cy, card_w, 3.0, Color::new(0.95, 0.76, 0.28, 0.95));

        let focus_mode = match gs.menu_page {
            MenuPage::Main => gs.menu_cursor,
            MenuPage::Battle => 1,
            MenuPage::Versus => 2,
            MenuPage::Coop => 3,
            MenuPage::Options => 4,
        };

        let sc = (1.55 * ui_s).max(1.0).round();
        let p_sz = (46.0 * ui_s).round();
        let py = cy + 34.0 * ui_s;

        match focus_mode {
            0 => {
                self.font.draw_outlined(
                    tr("CAMPANHA"),
                    cx + 12.0 * ui_s,
                    cy + 12.0 * ui_s,
                    sc,
                    Color::new(1.0, 0.88, 0.36, 1.0),
                    Color::new(0.03, 0.04, 0.08, 1.0),
                );
                let p_kind = if gs.cfg.campaign_resume >= 14 {
                    PortraitKind::ShadowNinja
                } else {
                    PortraitKind::BlueNinja
                };
                let e_kind = if gs.cfg.campaign_resume == 20 {
                    PortraitKind::CrimsonBoss
                } else if gs.cfg.campaign_resume == 13 || gs.cfg.campaign_resume >= 18 {
                    PortraitKind::ShadowNinja
                } else {
                    PortraitKind::OrangeNinja
                };
                self.draw_portrait(p_kind, PortraitMood::Normal, cx + 18.0 * ui_s, py, p_sz, false);
                self.font.draw_centered_outlined(
                    "VS",
                    cx + card_w * 0.5,
                    py + p_sz * 0.34,
                    (2.0 * ui_s).round().max(1.0),
                    Color::new(1.0, 0.86, 0.30, 1.0),
                    Color::new(0.04, 0.03, 0.02, 1.0),
                );
                self.draw_portrait(e_kind, PortraitMood::Normal, cx + card_w - 18.0 * ui_s - p_sz, py, p_sz, true);
            }
            1 => {
                self.font.draw_outlined(
                    &trf("BATALHA // {} IA", &[&gs.cfg.num_ai]),
                    cx + 12.0 * ui_s,
                    cy + 12.0 * ui_s,
                    sc,
                    Color::new(0.46, 0.88, 1.0, 1.0),
                    Color::new(0.03, 0.04, 0.08, 1.0),
                );
                self.draw_portrait(PortraitKind::BlueNinja, PortraitMood::Normal, cx + 18.0 * ui_s, py, p_sz, false);
                self.font.draw_centered_outlined(
                    "VS",
                    cx + card_w * 0.5,
                    py + p_sz * 0.34,
                    (2.0 * ui_s).round().max(1.0),
                    Color::new(0.46, 0.88, 1.0, 1.0),
                    Color::new(0.03, 0.04, 0.08, 1.0),
                );
                self.draw_portrait(PortraitKind::OrangeNinja, PortraitMood::Normal, cx + card_w - 18.0 * ui_s - p_sz, py, p_sz, true);
            }
            2 => {
                self.font.draw_outlined(
                    tr("CONTRA // LOCAL 2P"),
                    cx + 12.0 * ui_s,
                    cy + 12.0 * ui_s,
                    sc,
                    Color::new(1.0, 0.60, 0.26, 1.0),
                    Color::new(0.03, 0.04, 0.08, 1.0),
                );
                self.draw_portrait(PortraitKind::BlueNinja, PortraitMood::Normal, cx + 18.0 * ui_s, py, p_sz, false);
                self.font.draw_centered_outlined(
                    "P1/P2",
                    cx + card_w * 0.5,
                    py + p_sz * 0.36,
                    (1.6 * ui_s).round().max(1.0),
                    Color::new(1.0, 0.64, 0.28, 1.0),
                    Color::new(0.04, 0.03, 0.02, 1.0),
                );
                self.draw_portrait(PortraitKind::OrangeNinja, PortraitMood::Normal, cx + card_w - 18.0 * ui_s - p_sz, py, p_sz, true);
            }
            3 => {
                self.font.draw_outlined(
                    tr("CO-OP // TIME 2P"),
                    cx + 12.0 * ui_s,
                    cy + 12.0 * ui_s,
                    sc,
                    Color::new(0.40, 0.96, 0.58, 1.0),
                    Color::new(0.03, 0.04, 0.08, 1.0),
                );
                self.draw_portrait(PortraitKind::BlueNinja, PortraitMood::Normal, cx + 18.0 * ui_s, py, p_sz, false);
                self.font.draw_centered_outlined(
                    "+",
                    cx + card_w * 0.5,
                    py + p_sz * 0.32,
                    (2.4 * ui_s).round().max(1.0),
                    Color::new(0.40, 0.96, 0.58, 1.0),
                    Color::new(0.03, 0.05, 0.04, 1.0),
                );
                self.draw_portrait(PortraitKind::GreenNinja, PortraitMood::Normal, cx + card_w - 18.0 * ui_s - p_sz, py, p_sz, false);
            }
            _ => {
                self.font.draw_outlined(
                    tr("VÍDEO // TELEMETRIA"),
                    cx + 12.0 * ui_s,
                    cy + 12.0 * ui_s,
                    sc,
                    Color::new(0.84, 0.90, 1.0, 1.0),
                    Color::new(0.03, 0.04, 0.08, 1.0),
                );
                let l_sc = (1.45 * ui_s).max(1.0).round();
                self.font.draw_outlined(
                    &trf("TELA:  {}", &[&gs.video.display_mode.name()]),
                    cx + 14.0 * ui_s,
                    cy + 38.0 * ui_s,
                    l_sc,
                    Color::new(1.0, 0.88, 0.40, 1.0),
                    Color::new(0.03, 0.04, 0.08, 1.0),
                );
                self.font.draw_outlined(
                    &format!("VSYNC: {}", if gs.video.vsync { tr("LIGADO") } else { tr("DESLIGADO") }),
                    cx + 14.0 * ui_s,
                    cy + 58.0 * ui_s,
                    l_sc,
                    if gs.video.vsync {
                        Color::new(0.42, 0.96, 0.58, 1.0)
                    } else {
                        Color::new(1.0, 0.60, 0.28, 1.0)
                    },
                    Color::new(0.03, 0.04, 0.08, 1.0),
                );
                self.font.draw_outlined(
                    &trf("TAXA:  {:.0} FPS", &[&gs.fps_smoothed.round()]),
                    cx + 14.0 * ui_s,
                    cy + 78.0 * ui_s,
                    l_sc,
                    Color::new(0.56, 0.92, 1.0, 1.0),
                    Color::new(0.03, 0.04, 0.08, 1.0),
                );
            }
        }
    }

    fn draw_page_header(
        &self,
        title: &str,
        right_badge: Option<(&str, Color)>,
        px: f32,
        py: f32,
        pw: f32,
        ui_s: f32,
    ) -> f32 {
        let x=px+22.*ui_s;
        let y=py+23.*ui_s;
        let sc=self.fit(title,(3.*ui_s).round(),pw*0.66);
        self.font.draw(title,x,y,sc,Color::from_hex(0xffe1a3));
        if let Some((badge,_))=right_badge {
            let sc=self.fit(badge,(2.*ui_s).round(),pw*0.27);
            self.font.draw(badge,px+pw-24.*ui_s-self.font.measure(badge,sc).0,y+3.*ui_s,sc,
                Color::from_hex(0xbcbad4));
        }
        draw_rectangle(x,py+54.*ui_s,pw-44.*ui_s,ui_s,Color::from_hex(0x494256));
        py+66.*ui_s
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_menu_row(
        &self,
        label: &str,
        value: &str,
        value_col: Color,
        selected: bool,
        accent: Color,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        ui_s: f32,
        t: f32,
    ) {
        let _ = (value_col, accent, t);
        let (fg,right)=if selected{
            arcade::selection(x,y,w,h,ui_s);
            (Color::from_hex(0xfff6e1),Color::from_hex(0xffdf91))
        }else{
            (Color::from_hex(0xd9d9ea),Color::from_hex(0xb2b6cb))
        };
        let available=w-54.*ui_s;
        let want=(2.1*ui_s).round().max(1.);
        let total=self.font.measure(label,want).0+self.font.measure(value,want).0;
        let sc=if total>available { (want*available/total).max(1.) } else {want};
        let ty=y+(h-7.*sc)*0.5;
        self.font.draw(label,x+20.*ui_s,ty,sc,fg);
        self.font.draw(value,x+w-20.*ui_s-self.font.measure(value,sc).0,ty,sc,right);
    }

    fn draw_desc_box(&self, text: &str, px: f32, py: f32, pw: f32, ph: f32, ui_s: f32) {
        let line_y=py+ph-53.*ui_s;
        draw_rectangle(px+20.*ui_s,line_y,pw-40.*ui_s,ui_s,Color::from_hex(0x393448));
        let sc=(1.8*ui_s).round().max(1.);
        let mut line=String::new();
        let mut lines=Vec::new();
        for word in text.split_whitespace(){
            if !line.is_empty() && self.font.measure(&format!("{line} {word}"),sc).0>pw-44.*ui_s{
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty(){line.push(' ');}
            line.push_str(word);
        }
        lines.push(line);
        for (i,line) in lines.iter().enumerate(){
            self.font.draw(line,px+22.*ui_s,line_y+(10.+i as f32*20.)*ui_s,sc,Color::from_hex(0xe1c7a0));
        }
    }

    fn draw_menu_page_main(
        &self,
        gs: &GameState,
        px: f32,
        py: f32,
        pw: f32,
        ph: f32,
        ui_s: f32,
        t: f32,
    ) {
        let y0 = self.draw_page_header(
            tr("MENU PRINCIPAL"),
            Some((
                gs.cfg.visual_style.name(),
                Color::new(0.45, 0.88, 1.0, 1.0),
            )),
            px,
            py,
            pw,
            ui_s,
        );

        let rows: [(&str, String, Color, Color); 6] = [
            (
                tr("MODO CAMPANHA"),
                String::new(),
                Color::new(1.0, 0.88, 0.36, 1.0),
                Color::new(0.98, 0.78, 0.24, 1.0),
            ),
            (
                tr("MODO BATALHA"),
                trf("1P VS {} IA  >", &[&gs.cfg.num_ai]),
                Color::new(0.42, 0.86, 1.0, 1.0),
                Color::new(0.28, 0.76, 1.0, 1.0),
            ),
            (
                tr("MODO CONTRA"),
                tr("P1 VS P2 (LOCAL)  >").to_string(),
                Color::new(1.0, 0.58, 0.28, 1.0),
                Color::new(1.0, 0.48, 0.18, 1.0),
            ),
            (
                tr("MODO COOPERATIVO"),
                trf("P1 + P2 VS {} IA  >", &[&gs.cfg.num_ai]),
                Color::new(0.36, 0.94, 0.56, 1.0),
                Color::new(0.24, 0.88, 0.48, 1.0),
            ),
            (
                tr("OPÇÕES"),
                format!(
                    "{} | VSYNC {}  >",
                    if gs.video.display_mode == DisplayMode::Fullscreen {
                        tr("TELA CHEIA")
                    } else {
                        tr("JANELA")
                    },
                    if gs.video.vsync { "ON" } else { "OFF" }
                ),
                Color::new(0.86, 0.90, 1.0, 1.0),
                Color::new(0.72, 0.82, 1.0, 1.0),
            ),
            (
                tr("SAIR DO JOGO"),
                tr("FECHAR").to_string(),
                Color::new(1.0, 0.46, 0.44, 1.0),
                Color::new(0.96, 0.34, 0.32, 1.0),
            ),
        ];

        let avail_h = (py + ph - 52.0 * ui_s) - y0;
        let row_gap = 7.0 * ui_s;
        let row_h = ((avail_h - row_gap * 5.0) / 6.0).clamp(36.0 * ui_s, 52.0 * ui_s);

        for (i, (label, val, vcol, acc)) in rows.iter().enumerate() {
            let ry = y0 + (i as f32) * (row_h + row_gap);
            self.draw_menu_row(
                label,
                val,
                *vcol,
                gs.menu_cursor == i,
                *acc,
                px + 20.0 * ui_s,
                ry,
                pw - 40.0 * ui_s,
                row_h,
                ui_s,
                t,
            );
        }

        let desc = match gs.menu_cursor {
            0 => tr("20 MISSÕES EM ORDEM. CONFIRME PARA JOGAR A FASE ATUAL."),
            1 => tr("LUTA LIVRE CONTRA A IA — PERSONALIZE CENÁRIO, TIMES E DIFICULDADE"),
            2 => tr("DUELO 2 JOGADORES: P1 (CONTROLE 1 / WASD) CONTRA P2 (CONTROLE 2 / SETAS)"),
            3 => tr("COOPERATIVO 2 JOGADORES: P1 (AZUL) + P2 (VERDE) JUNTOS CONTRA A IA"),
            4 => tr("VÍDEO (TELA CHEIA, JANELA, RESOLUÇÃO, VSYNC), ESTILO E CONTROLES XBOX/PS"),
            _ => tr("ENCERRA O JOGO COM SEGURANÇA E SALVA SUAS CONFIGURAÇÕES"),
        };
        self.draw_desc_box(desc, px, py, pw, ph, ui_s);
    }

    fn draw_menu_page_battle(
        &self,
        gs: &GameState,
        px: f32,
        py: f32,
        pw: f32,
        ph: f32,
        ui_s: f32,
        t: f32,
    ) {
        let y0 = self.draw_page_header(
            tr("MODO BATALHA"),
            Some((tr("1P VS IA"), Color::new(0.42, 0.86, 1.0, 1.0))),
            px,
            py,
            pw,
            ui_s,
        );

        let size_names = [tr("PEQUENO (1.5)"), tr("MÉDIO (2.5)"), tr("GRANDE (3.5)")];
        let rows: [(&str, String, Color, Color); 8] = [
            (
                tr("INICIAR BATALHA"),
                tr("JOGAR AGORA >>").to_string(),
                Color::new(1.0, 0.90, 0.34, 1.0),
                Color::new(1.0, 0.80, 0.22, 1.0),
            ),
            (
                tr("CENÁRIO"),
                format!("< {} >", gs.cfg.stage.name().to_uppercase()),
                Color::new(0.56, 0.92, 1.0, 1.0),
                Color::new(0.36, 0.82, 1.0, 1.0),
            ),
            (
                tr("INIMIGOS IA"),
                format!("< {} >", gs.cfg.num_ai),
                Color::new(1.0, 0.66, 0.34, 1.0),
                Color::new(0.98, 0.54, 0.22, 1.0),
            ),
            (
                tr("DIFICULDADE"),
                format!("< {} >", gs.cfg.difficulty.name().to_uppercase()),
                Color::new(1.0, 0.78, 0.38, 1.0),
                Color::new(0.98, 0.68, 0.24, 1.0),
            ),
            (
                tr("TAMANHO"),
                format!("< {} >", size_names[gs.cfg.size_idx.min(2)]),
                Color::new(0.86, 0.90, 0.96, 1.0),
                Color::new(0.66, 0.78, 0.96, 1.0),
            ),
            (
                tr("MODO DE TIMES"),
                format!("< {} >", gs.cfg.team_mode.name()),
                Color::new(0.86, 0.90, 0.96, 1.0),
                Color::new(0.66, 0.78, 0.96, 1.0),
            ),
            (
                tr("SLOW MOTION"),
                format!("< {} >", if gs.cfg.slowmo_enabled { tr("LIGADO") } else { tr("DESLIGADO") }),
                if gs.cfg.slowmo_enabled {
                    Color::new(0.40, 0.96, 0.56, 1.0)
                } else {
                    Color::new(1.0, 0.46, 0.42, 1.0)
                },
                Color::new(0.45, 0.88, 1.0, 1.0),
            ),
            (
                tr("< VOLTAR AO MENU"),
                "".to_string(),
                Color::new(0.82, 0.86, 0.92, 1.0),
                Color::new(0.75, 0.80, 0.90, 1.0),
            ),
        ];

        let avail_h = (py + ph - 50.0 * ui_s) - y0;
        let row_gap = 4.0 * ui_s;
        let row_h = ((avail_h - row_gap * (rows.len() - 1) as f32) / rows.len() as f32).clamp(26.0 * ui_s, 36.0 * ui_s);

        for (i, (label, val, vcol, acc)) in rows.iter().enumerate() {
            let ry = y0 + (i as f32) * (row_h + row_gap);
            self.draw_menu_row(
                label,
                val,
                *vcol,
                gs.menu_cursor == i,
                *acc,
                px + 20.0 * ui_s,
                ry,
                pw - 40.0 * ui_s,
                row_h,
                ui_s,
                t,
            );
        }

        self.draw_desc_box(
            tr("USE ESQ/DIR PARA AJUSTAR OPÇÕES E CONFIRME EM INICIAR BATALHA"),
            px,
            py,
            pw,
            ph,
            ui_s,
        );
    }

    fn draw_menu_page_versus(
        &self,
        gs: &GameState,
        px: f32,
        py: f32,
        pw: f32,
        ph: f32,
        ui_s: f32,
        t: f32,
    ) {
        let y0 = self.draw_page_header(
            tr("MODO CONTRA"),
            Some(("P1 VS P2", Color::new(1.0, 0.56, 0.24, 1.0))),
            px,
            py,
            pw,
            ui_s,
        );

        let size_names = [tr("PEQUENO (1.5)"), tr("MÉDIO (2.5)"), tr("GRANDE (3.5)")];
        let rows: [(&str, String, Color, Color); 5] = [
            (
                tr("INICIAR DUELO CONTRA"),
                "P1 VS P2 >>".to_string(),
                Color::new(1.0, 0.88, 0.34, 1.0),
                Color::new(1.0, 0.62, 0.22, 1.0),
            ),
            (
                tr("CENÁRIO"),
                format!("< {} >", gs.cfg.stage.name().to_uppercase()),
                Color::new(0.56, 0.92, 1.0, 1.0),
                Color::new(0.36, 0.82, 1.0, 1.0),
            ),
            (
                tr("TAMANHO DOS NINJAS"),
                format!("< {} >", size_names[gs.cfg.size_idx.min(2)]),
                Color::new(0.86, 0.90, 0.96, 1.0),
                Color::new(0.66, 0.78, 0.96, 1.0),
            ),
            (
                tr("SLOW MOTION"),
                format!("< {} >", if gs.cfg.slowmo_enabled { tr("LIGADO") } else { tr("DESLIGADO") }),
                if gs.cfg.slowmo_enabled {
                    Color::new(0.40, 0.96, 0.56, 1.0)
                } else {
                    Color::new(1.0, 0.46, 0.42, 1.0)
                },
                Color::new(0.45, 0.88, 1.0, 1.0),
            ),
            (
                tr("< VOLTAR AO MENU"),
                "".to_string(),
                Color::new(0.82, 0.86, 0.92, 1.0),
                Color::new(0.75, 0.80, 0.90, 1.0),
            ),
        ];

        let avail_h = (py + ph - 52.0 * ui_s) - y0;
        let row_gap = 6.0 * ui_s;
        let row_h = ((avail_h - row_gap * (rows.len() - 1) as f32) / rows.len() as f32).clamp(32.0 * ui_s, 44.0 * ui_s);

        for (i, (label, val, vcol, acc)) in rows.iter().enumerate() {
            let ry = y0 + (i as f32) * (row_h + row_gap);
            self.draw_menu_row(
                label,
                val,
                *vcol,
                gs.menu_cursor == i,
                *acc,
                px + 20.0 * ui_s,
                ry,
                pw - 40.0 * ui_s,
                row_h,
                ui_s,
                t,
            );
        }

        self.draw_desc_box(
            tr("P1: CONTROLE 1 OU WASD   |   P2: CONTROLE 2 OU SETAS DO TECLADO"),
            px,
            py,
            pw,
            ph,
            ui_s,
        );
    }

    fn draw_menu_page_coop(
        &self,
        gs: &GameState,
        px: f32,
        py: f32,
        pw: f32,
        ph: f32,
        ui_s: f32,
        t: f32,
    ) {
        let y0 = self.draw_page_header(
            tr("MODO COOPERATIVO"),
            Some((tr("P1 + P2 VS IA"), Color::new(0.36, 0.96, 0.54, 1.0))),
            px,
            py,
            pw,
            ui_s,
        );

        let size_names = [tr("PEQUENO (1.5)"), tr("MÉDIO (2.5)"), tr("GRANDE (3.5)")];
        let rows: [(&str, String, Color, Color); 7] = [
            (
                tr("INICIAR COOPERATIVO"),
                "P1 + P2 >>".to_string(),
                Color::new(0.46, 1.0, 0.62, 1.0),
                Color::new(0.28, 0.92, 0.48, 1.0),
            ),
            (
                tr("CENÁRIO"),
                format!("< {} >", gs.cfg.stage.name().to_uppercase()),
                Color::new(0.56, 0.92, 1.0, 1.0),
                Color::new(0.36, 0.82, 1.0, 1.0),
            ),
            (
                tr("INIMIGOS IA"),
                format!("< {} >", gs.cfg.num_ai),
                Color::new(1.0, 0.66, 0.34, 1.0),
                Color::new(0.98, 0.54, 0.22, 1.0),
            ),
            (
                tr("DIFICULDADE"),
                format!("< {} >", gs.cfg.difficulty.name().to_uppercase()),
                Color::new(1.0, 0.78, 0.38, 1.0),
                Color::new(0.98, 0.68, 0.24, 1.0),
            ),
            (
                tr("TAMANHO"),
                format!("< {} >", size_names[gs.cfg.size_idx.min(2)]),
                Color::new(0.86, 0.90, 0.96, 1.0),
                Color::new(0.66, 0.78, 0.96, 1.0),
            ),
            (
                tr("SLOW MOTION"),
                format!("< {} >", if gs.cfg.slowmo_enabled { tr("LIGADO") } else { tr("DESLIGADO") }),
                if gs.cfg.slowmo_enabled {
                    Color::new(0.40, 0.96, 0.56, 1.0)
                } else {
                    Color::new(1.0, 0.46, 0.42, 1.0)
                },
                Color::new(0.45, 0.88, 1.0, 1.0),
            ),
            (
                tr("< VOLTAR AO MENU"),
                "".to_string(),
                Color::new(0.82, 0.86, 0.92, 1.0),
                Color::new(0.75, 0.80, 0.90, 1.0),
            ),
        ];

        let avail_h = (py + ph - 50.0 * ui_s) - y0;
        let row_gap = 4.0 * ui_s;
        let row_h = ((avail_h - row_gap * (rows.len() - 1) as f32) / rows.len() as f32).clamp(26.0 * ui_s, 36.0 * ui_s);

        for (i, (label, val, vcol, acc)) in rows.iter().enumerate() {
            let ry = y0 + (i as f32) * (row_h + row_gap);
            self.draw_menu_row(
                label,
                val,
                *vcol,
                gs.menu_cursor == i,
                *acc,
                px + 20.0 * ui_s,
                ry,
                pw - 40.0 * ui_s,
                row_h,
                ui_s,
                t,
            );
        }

        self.draw_desc_box(
            tr("P1 (CONTROLE 1 / WASD) + P2 (CONTROLE 2 / SETAS) NO MESMO TIME CONTRA A IA"),
            px,
            py,
            pw,
            ph,
            ui_s,
        );
    }

    /// Painel completo de OPÇÕES (reutilizado no Menu Principal e no Menu de Pausa!)
    #[allow(clippy::too_many_arguments)]
    pub fn draw_options_panel(
        &self,
        gs: &GameState,
        tab: OptionsTab,
        cursor: usize,
        px: f32,
        py: f32,
        pw: f32,
        ph: f32,
        ui_s: f32,
        t: f32,
        from_pause: bool,
    ) {
        let fps_badge = gs.cfg.visual_style.name().to_owned();
        let y_tabs = self.draw_page_header(
            tr("OPÇÕES"),
            Some((&fps_badge, Color::new(0.50, 0.94, 0.64, 1.0))),
            px,
            py,
            pw,
            ui_s,
        );

        // Barra de abas: [ VÍDEO ]  [ CONTROLES ]
        let tab_h = 30.0 * ui_s;
        let tab_w = (pw - 48.0 * ui_s) * 0.5;
        let tx0 = px + 20.0 * ui_s;
        let tx1 = tx0 + tab_w + 8.0 * ui_s;
        let tab_sc = (1.9 * ui_s).round().max(1.0);

        for &(tx, label, active) in &[
            (tx0, tr("VÍDEO E EXIBIÇÃO"), tab == OptionsTab::Video),
            (tx1, tr("CONTROLES E JOGO"), tab == OptionsTab::Controls),
        ] {
            let col=if active{Color::from_hex(0xffc464)}else{Color::from_hex(0xa3a3bd)};
            if active {draw_rectangle(tx,y_tabs+tab_h-3.*ui_s,tab_w,3.*ui_s,col);}
            let sc=self.fit(label,tab_sc,tab_w-8.*ui_s);
            self.font.draw(label,tx+(tab_w-self.font.measure(label,sc).0)*0.5,
                y_tabs+(tab_h-7.*sc)*0.5,sc,col);
        }

        let y0 = y_tabs + tab_h + 10.0 * ui_s;
        let back_label = if from_pause {
            tr("< VOLTAR À PAUSA")
        } else {
            tr("< VOLTAR AO MENU")
        };

        match tab {
            OptionsTab::Video => {
                let (mon_w, mon_h) = monitor_resolution();
                let mode_val = match gs.video.display_mode {
                    DisplayMode::Fullscreen => trf("< TELA CHEIA ({}x{}) >", &[&mon_w, &mon_h]),
                    DisplayMode::Windowed => tr("< JANELA >").to_string(),
                };
                let res_val = if gs.video.display_mode == DisplayMode::Fullscreen {
                    trf("< {} (EM JANELA) >", &[&gs.video.window_res.name()])
                } else {
                    format!("< {} >", gs.video.window_res.name())
                };
                let res_col = if gs.video.display_mode == DisplayMode::Fullscreen {
                    Color::new(0.60, 0.66, 0.76, 1.0)
                } else {
                    Color::new(0.56, 0.92, 1.0, 1.0)
                };

                let rows: [(&str, String, Color, Color); 8] = [
                    (
                        tr("MODO DE TELA"),
                        mode_val,
                        Color::new(1.0, 0.88, 0.36, 1.0),
                        Color::new(0.98, 0.78, 0.24, 1.0),
                    ),
                    (
                        tr("RESOLUÇÃO JANELA"),
                        res_val,
                        res_col,
                        Color::new(0.42, 0.86, 1.0, 1.0),
                    ),
                    (
                        "VSYNC",
                        format!("< {} >", if gs.video.vsync { tr("LIGADO") } else { tr("DESLIGADO") }),
                        if gs.video.vsync {
                            Color::new(0.38, 0.96, 0.56, 1.0)
                        } else {
                            Color::new(1.0, 0.58, 0.26, 1.0)
                        },
                        Color::new(0.34, 0.92, 0.56, 1.0),
                    ),
                    (
                        tr("ESTILO VISUAL"),
                        format!(
                            "< {} >",
                            gs.cfg.visual_style.name()
                        ),
                        Color::new(0.56, 0.90, 1.0, 1.0),
                        Color::new(0.38, 0.82, 1.0, 1.0),
                    ),
                    (
                        tr("MOTION BLUR"),
                        format!("< {} >", gs.cfg.motion_blur.name()),
                        Color::new(0.86, 0.90, 1.0, 1.0),
                        Color::new(0.64, 0.82, 1.0, 1.0),
                    ),
                    (
                        tr("MOSTRAR FPS"),
                        format!("< {} >", if gs.video.show_fps { tr("LIGADO") } else { tr("DESLIGADO") }),
                        if gs.video.show_fps {
                            Color::new(0.46, 0.96, 0.62, 1.0)
                        } else {
                            Color::new(0.70, 0.74, 0.82, 1.0)
                        },
                        Color::new(0.50, 0.90, 0.70, 1.0),
                    ),
                    (
                        tr("RESTAURAR PADRÕES"),
                        tr("TELA CHEIA + VSYNC ON").to_string(),
                        Color::new(1.0, 0.74, 0.42, 1.0),
                        Color::new(0.98, 0.66, 0.28, 1.0),
                    ),
                    (
                        back_label,
                        "".to_string(),
                        Color::new(0.82, 0.86, 0.92, 1.0),
                        Color::new(0.75, 0.80, 0.90, 1.0),
                    ),
                ];

                let avail_h = (py + ph - 50.0 * ui_s) - y0;
                let row_gap = 4.0 * ui_s;
                let row_h = ((avail_h - row_gap * 7.0) / 8.0).clamp(25.0 * ui_s, 44.0 * ui_s);

                for (i, (label, val, vcol, acc)) in rows.iter().enumerate() {
                    let ry = y0 + (i as f32) * (row_h + row_gap);
                    self.draw_menu_row(
                        label,
                        val,
                        *vcol,
                        cursor == i,
                        *acc,
                        px + 20.0 * ui_s,
                        ry,
                        pw - 40.0 * ui_s,
                        row_h,
                        ui_s,
                        t,
                    );
                }

                let desc = match cursor {
                    0 => tr("TELA CHEIA É O PADRÃO — ATALHO ALT+ENTER OU F11 ALTERNA A QUALQUER HORA"),
                    1 => tr("DEFINE O TAMANHO DA JANELA QUANDO EM MODO JANELA (CENTRALIZADA)"),
                    2 => tr("SINCRONIZAÇÃO VERTICAL VIA WGL EM TEMPO REAL — REDUZ RASGOS NA IMAGEM"),
                    3 => tr("ESCOLHA ENTRE SPRITE STACK, PIXEL ART E CLÁSSICO (F4)"),
                    4 => tr("MOTION BLUR DE ACUMULAÇÃO NA CÂMERA LENTA (F2 PARA ALTERNAR EM JOGO)"),
                    5 => tr("EXIBE O CONTADOR DE QUADROS POR SEGUNDO EM PIXEL ART NO CANTO DA TELA"),
                    6 => tr("REDEFINE VÍDEO PARA TELA CHEIA, VSYNC LIGADO, SPRITE STACK E BLUR SUAVE"),
                    _ => tr("TODAS AS ALTERAÇÕES DE VÍDEO SÃO APLICADAS E SALVAS AUTOMATICAMENTE"),
                };
                self.draw_desc_box(desc, px, py, pw, ph, ui_s);
            }
            OptionsTab::Controls => {
                let rows: [(&str, String, Color, Color); 5] = [
                    (
                        tr("BOTÕES DO CONTROLE"),
                        format!("< {} >", gs.controller_style.name()),
                        Color::new(0.56, 0.92, 1.0, 1.0),
                        Color::new(0.38, 0.84, 1.0, 1.0),
                    ),
                    (
                        tr("SLOW MOTION"),
                        format!("< {} >", if gs.cfg.slowmo_enabled { tr("LIGADO") } else { tr("DESLIGADO") }),
                        if gs.cfg.slowmo_enabled {
                            Color::new(0.40, 0.96, 0.56, 1.0)
                        } else {
                            Color::new(1.0, 0.46, 0.42, 1.0)
                        },
                        Color::new(0.45, 0.88, 1.0, 1.0),
                    ),
                    (
                        tr("EFEITOS SONOROS"),
                        format!("< {} >", if gs.sound.enabled { tr("LIGADO") } else { tr("DESLIGADO") }),
                        if gs.sound.enabled {
                            Color::new(0.40, 0.96, 0.56, 1.0)
                        } else {
                            Color::new(1.0, 0.46, 0.42, 1.0)
                        },
                        Color::new(0.98, 0.80, 0.32, 1.0),
                    ),
                    (
                        tr("IDIOMA"),
                        format!("< {} >", crate::i18n::lang().native_name()),
                        Color::new(0.98, 0.90, 0.56, 1.0),
                        Color::new(0.62, 0.86, 1.0, 1.0),
                    ),
                    (
                        back_label,
                        "".to_string(),
                        Color::new(0.82, 0.86, 0.92, 1.0),
                        Color::new(0.75, 0.80, 0.90, 1.0),
                    ),
                ];

                let row_h = 33.0 * ui_s;
                let row_gap = 5.0 * ui_s;
                for (i, (label, val, vcol, acc)) in rows.iter().enumerate() {
                    let ry = y0 + (i as f32) * (row_h + row_gap);
                    self.draw_menu_row(
                        label,
                        val,
                        *vcol,
                        cursor == i,
                        *acc,
                        px + 20.0 * ui_s,
                        ry,
                        pw - 40.0 * ui_s,
                        row_h,
                        ui_s,
                        t,
                    );
                }

                // Quadro visual com os ícones pixel-art do estilo selecionado (Xbox ou PlayStation!)
                let map_y = y0 + 5.0 * (row_h + row_gap) + 6.0 * ui_s;
                let map_h = (py + ph - 48.0 * ui_s) - map_y;
                if map_h > 64.0 * ui_s {
                    draw_rectangle(
                        px + 20.0 * ui_s,
                        map_y,
                        pw - 40.0 * ui_s,
                        map_h,
                        Color::new(0.05, 0.08, 0.13, 0.90),
                    );
                    draw_rectangle_lines(
                        px + 20.0 * ui_s,
                        map_y,
                        pw - 40.0 * ui_s,
                        map_h,
                        1.5,
                        Color::new(0.32, 0.44, 0.62, 0.85),
                    );
                    let style = gs.controller_style;
                    let ic_h = (20.0 * ui_s).round().max(15.0);
                    let sc = (1.5 * ui_s).max(1.0).round();
                    let col1 = px + 34.0 * ui_s;
                    let col2 = px + pw * 0.52;
                    let line_step = (map_h / 4.25).clamp(21.0 * ui_s, 30.0 * ui_s);
                    let items_left = [
                        (PadIcon::DPad, tr("MOVER / ATACAR")),
                        (PadIcon::Confirm, tr("CONFIRMAR")),
                        (PadIcon::Back, tr("VOLTAR / PAUSA")),
                        (PadIcon::ActionY, tr("TROCAR CENÁRIO")),
                    ];
                    let items_right = [
                        (PadIcon::Lb, tr("ABA")),
                        (PadIcon::Rb, tr("ABA")),
                        (PadIcon::Lt, tr("REPLAY VOLTAR")),
                        (PadIcon::Rt, tr("REPLAY AVANÇAR")),
                    ];
                    for (idx, &(ic, lbl)) in items_left.iter().enumerate() {
                        let iy = map_y + 8.0 * ui_s + (idx as f32) * line_step;
                        let iw = self.draw_icon(style, ic, col1, iy, ic_h);
                        self.font.draw_outlined(
                            lbl,
                            col1 + iw + 10.0 * ui_s,
                            iy + (ic_h - 7.0 * sc) * 0.5,
                            sc,
                            Color::new(0.90, 0.94, 1.0, 1.0),
                            Color::new(0.03, 0.04, 0.08, 1.0),
                        );
                    }
                    for (idx, &(ic, lbl)) in items_right.iter().enumerate() {
                        let iy = map_y + 8.0 * ui_s + (idx as f32) * line_step;
                        let iw = self.draw_icon(style, ic, col2, iy, ic_h);
                        self.font.draw_outlined(
                            lbl,
                            col2 + iw + 10.0 * ui_s,
                            iy + (ic_h - 7.0 * sc) * 0.5,
                            sc,
                            Color::new(0.90, 0.94, 1.0, 1.0),
                            Color::new(0.03, 0.04, 0.08, 1.0),
                        );
                    }
                }

                self.draw_desc_box(
                    tr("TECLADO: P1 WASD | P2 SETAS | F5 XBOX/PS | ALT+ENTER TELA CHEIA"),
                    px,
                    py,
                    pw,
                    ph,
                    ui_s,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_menu_footer_bar(
        &self,
        gs: &GameState,
        pad_connected: bool,
        sw: f32,
        sh: f32,
        bot_h: f32,
        frame_m: f32,
        ui_s: f32,
    ) {
        let style = gs.controller_style;
        let by = sh - bot_h;

        let ic_h = (22.0 * ui_s).round().max(16.0);
        let sc = (1.5 * ui_s).max(1.0).round();
        let options = gs.menu_page == MenuPage::Options;
        let prompts: Vec<(Prompt, &str)> = match (pad_connected, options) {
            (true, true) => vec![
                (Prompt::Pad(PadIcon::DPad), tr("NAVEGAR")),
                (Prompt::Pad(PadIcon::Confirm), tr("APLICAR")),
                (Prompt::Pad(PadIcon::Lb), tr("ABA")),
                (Prompt::Pad(PadIcon::Rb), tr("ABA")),
                (Prompt::Pad(PadIcon::Back), tr("VOLTAR")),
            ],
            (true, false) => vec![
                (Prompt::Pad(PadIcon::DPad), tr("NAVEGAR")),
                (Prompt::Pad(PadIcon::Confirm), tr("CONFIRMAR")),
                (Prompt::Pad(PadIcon::Back), tr("VOLTAR")),
                (Prompt::Pad(PadIcon::ActionY), tr("CENÁRIO")),
            ],
            (false, true) => vec![
                (Prompt::Key(KeyIcon::Wasd), tr("NAVEGAR")),
                (Prompt::Key(KeyIcon::Enter), tr("APLICAR")),
                (Prompt::Key(KeyIcon::Tab), tr("ABA")),
                (Prompt::Key(KeyIcon::Esc), tr("VOLTAR")),
            ],
            (false, false) => vec![
                (Prompt::Key(KeyIcon::Wasd), tr("NAVEGAR")),
                (Prompt::Key(KeyIcon::Enter), tr("CONFIRMAR")),
                (Prompt::Key(KeyIcon::Esc), tr("VOLTAR")),
                (Prompt::Key(KeyIcon::F3), tr("CENÁRIO")),
            ],
        };

        // Prompts alinhados à esquerda igual ao rodapé minimalista do Dusk Patrol!
        let mut x = (frame_m + 6.0).floor();
        let iy = (by + (bot_h - ic_h) * 0.5).floor();
        let ty = (iy + (ic_h - 7.0 * sc) * 0.5).floor();
        for &(ic, lbl) in &prompts {
            let iw = self.draw_prompt_icon(style, ic, x, iy, ic_h);
            x += iw + 6.0 * ui_s;
            self.font.draw_outlined(
                lbl,
                x,
                ty,
                sc,
                Color::new(0.86, 0.90, 0.96, 1.0),
                Color::new(0.03, 0.04, 0.07, 1.0),
            );
            let (tw, _) = self.font.measure(lbl, sc);
            x += tw + 18.0 * ui_s;
        }

        // Lado direito: atalhos discretos + marcadores dourados (assinatura Dusk Patrol!)
        let right_hint = tr("ALT+ENTER TELA  |  F5 XBOX/PS");
        let r_sc = (1.35 * ui_s).max(1.0).round();
        self.font.draw_right_outlined(
            right_hint,
            sw - frame_m - 6.0,
            (by + (bot_h - 7.0 * r_sc) * 0.5).floor(),
            r_sc,
            Color::new(0.68, 0.74, 0.84, 1.0),
            Color::new(0.03, 0.04, 0.07, 1.0),
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_prompt_strip(
        &self,
        style: ControllerStyle,
        prompts: &[(Prompt, &str)],
        center_x: f32,
        y: f32,
        ic_h: f32,
        text_scale: f32,
        ui_s: f32,
    ) {
        let gap_icon_txt = 7.0 * ui_s;
        let gap_item = 22.0 * ui_s;
        let mut total_w = 0.0f32;
        for (idx, &(ic, lbl)) in prompts.iter().enumerate() {
            let (iw, _) = self.prompt_size(style, ic, ic_h);
            let (tw, _) = self.font.measure(lbl, text_scale);
            total_w += iw + gap_icon_txt + tw;
            if idx + 1 < prompts.len() {
                total_w += gap_item;
            }
        }

        let mut x = (center_x - total_w * 0.5).floor();
        let ty = y + (ic_h - 7.0 * text_scale) * 0.5;
        for &(ic, lbl) in prompts {
            let iw = self.draw_prompt_icon(style, ic, x, y, ic_h);
            x += iw + gap_icon_txt;
            self.font.draw_outlined(
                lbl,
                x,
                ty,
                text_scale,
                Color::new(0.94, 0.96, 1.0, 1.0),
                Color::new(0.03, 0.04, 0.08, 1.0),
            );
            let (tw, _) = self.font.measure(lbl, text_scale);
            x += tw + gap_item;
        }
    }

    /// =========================================================================
    /// HUD DE COMBATE 100% PIXEL-ART (COM RETRATOS, AÇO REBITADO E BOTÕES XBOX/PS)
    /// =========================================================================
    pub fn draw_combat_hud(
        &self,
        gs: &GameState,
        p1_pad_connected: bool,
        classic_mode: bool,
    ) {
        let stack = gs.cfg.visual_style == crate::video::VisualStyle::Stack;
        let (sw,sh) = if stack {
            let (w,h) = crate::render_pixel::STACK_SIZE;
            (w as f32,h as f32)
        } else {
            (screen_width(),screen_height())
        };
        let ui_s = (sw / 1280.0).min(sh / 720.0);
        let t = get_time() as f32;
        if stack {
            self.stack_hud(gs);
        } else if classic_mode {
            self.draw_classic_combat_hud(gs, sw, sh, ui_s);
        } else {
            self.draw_arcade_combat_hud(gs, p1_pad_connected, sw, sh, ui_s);
        }

        // Anúncio clássico de combo `"%d in a row !"`
        if gs.combo_timer > 0.0 && gs.combo_count > 1 {
            if let Some(p_idx) = gs.combo_puppet {
                let alpha = gs.combo_timer.min(1.0);
                let bang = if p_idx < gs.active_num_players { " !" } else { "" };
                let msg = trf("{} IN A ROW{}", &[&gs.combo_count, &bang]);
                let col = if p_idx == 0 {
                    Color::new(0.36, 0.84, 1.0, alpha)
                } else if p_idx == 1 && gs.cfg.mode == GameMode::Coop {
                    Color::new(0.36, 0.98, 0.56, alpha)
                } else {
                    Color::new(1.0, 0.56, 0.20, alpha)
                };
                self.font.draw_centered_outlined(
                    &msg,
                    sw * 0.5,
                    sh * 0.25,
                    (3.4 * ui_s).round().max(2.0),
                    col,
                    Color::new(0.04, 0.05, 0.09, alpha),
                );
            }
        }

        // Contagem regressiva `- 3 - 2 - 1 - FIGHT!`
        if gs.elapsed_secs < INTRO_GRACE_SECS {
            let rem = (INTRO_GRACE_SECS - gs.elapsed_secs).ceil() as i32;
            let msg = if rem > 1 {
                format!("- {} -", rem - 1)
            } else {
                tr("FIGHT!").to_string()
            };
            self.font.draw_centered_arcade(
                &msg,
                sw * 0.5,
                sh * 0.30,
                (6.0 * ui_s).round().max(3.0),
                Color::new(1.0, 0.98, 0.78, 1.0),
                Color::new(1.0, 0.76, 0.22, 1.0),
                Color::new(0.06, 0.03, 0.02, 1.0),
            );
        }

        // Barra inferior: Replay OU ícones pixel-art de controle Xbox/PlayStation
        if gs.replay_mode {
            let msg = format!("<< REPLAY (-{}F) >>", gs.replay_offset);
            let rw = 360.0 * ui_s;
            let rh = 44.0 * ui_s;
            self.draw_riveted_plate(
                (sw - rw) * 0.5,
                sh - rh - 10.0 * ui_s,
                rw,
                rh,
                Color::new(0.08, 0.10, 0.16, 0.95),
                Color::new(0.98, 0.80, 0.30, 1.0),
            );
            self.font.draw_centered_outlined(
                &msg,
                sw * 0.5,
                sh - rh + 4.0 * ui_s,
                self.fit(&msg, (2.1 * ui_s).round(), rw-8.),
                Color::new(1.0, 0.88, 0.34, 1.0),
                Color::new(0.04, 0.05, 0.08, 1.0),
            );
        } else if !stack {
            let bar_h = 40.0 * ui_s;
            let by = sh - bar_h;
            draw_rectangle(0.0, by, sw, bar_h, Color::new(0.04, 0.06, 0.10, 0.86));
            draw_rectangle(0.0, by, sw, 2.0, Color::new(0.46, 0.54, 0.68, 0.75));
            let ic_h = (22.0 * ui_s).round().max(16.0);
            let sc = (1.5 * ui_s).max(1.0).round();
            let prompts: Vec<(Prompt, &str)> = if p1_pad_connected {
                vec![
                    (Prompt::Pad(PadIcon::DPad), tr("MOVER")),
                    (Prompt::Pad(PadIcon::Lt), "REPLAY"),
                    (Prompt::Pad(PadIcon::ActionY), tr("CENÁRIO")),
                    (Prompt::Pad(PadIcon::Menu), tr("PAUSA")),
                ]
            } else {
                vec![
                    (Prompt::Key(KeyIcon::Wasd), tr("MOVER")),
                    (Prompt::Key(KeyIcon::Q), "REPLAY"),
                    (Prompt::Key(KeyIcon::F3), tr("CENÁRIO")),
                    (Prompt::Key(KeyIcon::Esc), tr("PAUSA")),
                ]
            };
            let mut prompts = prompts;
            if gs.cfg.mode == GameMode::Campaign { prompts.remove(2); }
            self.draw_prompt_strip(
                gs.controller_style,
                &prompts,
                sw * 0.5,
                by + (bar_h - ic_h) * 0.5,
                ic_h,
                sc,
                ui_s,
            );
        }

        if gs.video.show_fps {
            self.draw_fps_badge(gs.fps_smoothed, sw, ui_s);
        }

        // Menu de Pausa interativo ou Modais de Vitória / Derrota (100% Pixel Art!)
        if gs.paused {
            self.draw_pause_overlay(gs, sw, sh, ui_s, t);
        } else if gs.outcome != MatchOutcome::Ongoing {
            self.draw_outcome_modal(gs, sw, sh, ui_s);
        }
    }

    fn draw_arcade_combat_hud(
        &self,
        gs: &GameState,
        p1_pad_connected: bool,
        sw: f32,
        _sh: f32,
        ui_s: f32,
    ) {
        let margin = 14.0 * ui_s;
        let top_y = 10.0 * ui_s;
        let port_box = 68.0 * ui_s;
        let lbl_sc = (2.2 * ui_s).round().max(1.5).round().max(1.0);
        let sub_sc = (1.5 * ui_s).max(1.0).round();

        // --- ESQUERDA: JOGADOR 1 (+ JOGADOR 2 no Cooperativo!) ---
        if let Some(p1) = gs.puppets.first() {
            let hp = p1.hp_ratio();
            let p1_kind = if p1.is_shadow {
                PortraitKind::ShadowNinja
            } else {
                PortraitKind::BlueNinja
            };
            let p1_mood = if p1.is_ko() {
                PortraitMood::Ko
            } else if p1.is_head_stunned() {
                PortraitMood::Stunned
            } else {
                PortraitMood::Normal
            };

            let tag_x = margin;
            self.font.draw_arcade(
                tr("PLAYER 1"),
                tag_x,
                top_y,
                lbl_sc,
                Color::new(1.0, 0.98, 0.72, 1.0),
                Color::new(1.0, 0.80, 0.22, 1.0),
                Color::new(0.05, 0.04, 0.02, 1.0),
            );
            let pad_tag = if p1_pad_connected {
                format!("[{}]", gs.controller_style.name())
            } else {
                tr("[KB]").to_string()
            };
            // a etiqueta vem logo depois do nome, que muda de tamanho conforme o idioma
            let (name_w, _) = self.font.measure(tr("PLAYER 1"), lbl_sc);
            self.font.draw_outlined(
                &pad_tag,
                tag_x + (126.0 * ui_s).max(name_w + 14.0 * ui_s),
                top_y + 2.0 * ui_s,
                sub_sc,
                Color::new(0.42, 0.86, 1.0, 1.0),
                Color::new(0.03, 0.05, 0.09, 1.0),
            );

            let box_y = top_y + 22.0 * ui_s;
            self.draw_riveted_plate(
                margin,
                box_y,
                port_box,
                port_box,
                Color::new(0.08, 0.14, 0.24, 1.0),
                Color::new(0.76, 0.82, 0.92, 1.0),
            );
            self.draw_portrait(p1_kind, p1_mood, margin + 8.0, box_y + 8.0, port_box - 16.0, false);

            // Barras de HP do lado esquerdo (ZERO barra amarela falsa!)
            // Se houver 1 lutador no Time 0: barra única grossa + percentual limpo.
            // Se houver vários aliados no Time 0 (Co-op ou time azul): barrinhas individuais empilhadas!
            let bar_x = margin + port_box + 6.0 * ui_s;
            let bar_w = 228.0 * ui_s;
            let team0_members: Vec<(usize, &crate::puppet::Puppet)> = gs
                .puppets
                .iter()
                .enumerate()
                .filter(|(idx, p)| {
                    if gs.cfg.mode == GameMode::Versus {
                        *idx == 0
                    } else {
                        p.team == 0
                    }
                })
                .collect();

            if team0_members.len() <= 1 {
                let bar_h = 22.0 * ui_s;
                self.draw_beveled_bar(
                    bar_x,
                    box_y + 6.0 * ui_s,
                    bar_w,
                    bar_h,
                    hp,
                    if hp > 0.35 {
                        Color::new(0.14, 0.72, 0.98, 1.0)
                    } else {
                        Color::new(0.96, 0.24, 0.22, 1.0)
                    },
                    Color::new(0.68, 0.95, 1.0, 0.85),
                    false,
                );
                self.font.draw_outlined(
                    &format!("{}%", (hp * 100.0).round() as i32),
                    bar_x + 2.0 * ui_s,
                    box_y + 34.0 * ui_s,
                    (1.9 * ui_s).round().max(1.0),
                    Color::new(1.0, 0.98, 0.92, 1.0),
                    Color::new(0.03, 0.04, 0.07, 1.0),
                );
            } else {
                let n = team0_members.len();
                let stack_top = box_y + 6.0 * ui_s;
                let stack_h = 56.0 * ui_s;
                let gap = if n <= 4 { 4.0 * ui_s } else { 2.0 * ui_s };
                let each_h = ((stack_h - gap * (n as f32 - 1.0)) / n as f32)
                    .clamp(3.0 * ui_s, 22.0 * ui_s);
                for (row_i, (p_idx, ally)) in team0_members.iter().enumerate() {
                    let ahp = ally.hp_ratio();
                    let ry = stack_top + (row_i as f32) * (each_h + gap);
                    let is_p2_green = gs.cfg.mode == GameMode::Coop && *p_idx == 1;
                    let (fill, hi) = if is_p2_green {
                        (
                            Color::new(0.20, 0.86, 0.44, 1.0),
                            Color::new(0.68, 1.0, 0.76, 0.85),
                        )
                    } else if ahp > 0.35 {
                        (
                            Color::new(0.14, 0.72, 0.98, 1.0),
                            Color::new(0.68, 0.95, 1.0, 0.85),
                        )
                    } else {
                        (
                            Color::new(0.96, 0.24, 0.22, 1.0),
                            Color::new(1.0, 0.70, 0.65, 0.85),
                        )
                    };
                    let w_here = if is_p2_green && n == 2 {
                        bar_w * 0.72
                    } else {
                        bar_w
                    };
                    self.draw_beveled_bar(bar_x, ry, w_here, each_h, ahp, fill, hi, false);
                    if is_p2_green && n == 2 {
                        self.font.draw_outlined(
                            &format!("P2 {}%", (ahp * 100.0).round() as i32),
                            bar_x + w_here + 8.0 * ui_s,
                            ry + 2.0 * ui_s,
                            sub_sc,
                            Color::new(0.46, 0.98, 0.60, 1.0),
                            Color::new(0.03, 0.05, 0.08, 1.0),
                        );
                    }
                }
            }

            if p1.is_head_stunned() {
                self.font.draw_outlined(
                    tr("TONTO!"),
                    margin + 4.0,
                    box_y + port_box + 8.0 * ui_s,
                    (2.0 * ui_s).round().max(1.0),
                    Color::new(1.0, 0.88, 0.24, 1.0),
                    Color::new(0.05, 0.03, 0.02, 1.0),
                );
            }
        }

        // --- CENTRO: PLACA DE AÇO REBITADA DO NÍVEL / MODO ---
        let center_w = (430.0 * ui_s).min(sw * 0.38);
        let center_h = 54.0 * ui_s;
        let cx = sw * 0.5;
        self.draw_riveted_plate(
            cx - center_w * 0.5,
            top_y,
            center_w,
            center_h,
            Color::new(0.14, 0.13, 0.15, 0.96),
            Color::new(0.68, 0.72, 0.80, 1.0),
        );
        self.font.draw_centered_arcade(
            &gs.active_mission_title,
            cx,
            top_y + 18.0 * ui_s,
            (2.2 * ui_s).round().max(1.5).round().max(1.0),
            Color::new(1.0, 0.96, 0.74, 1.0),
            Color::new(0.96, 0.76, 0.28, 1.0),
            Color::new(0.05, 0.03, 0.02, 1.0),
        );

        let sub = trf("{} | SLOWMO:{} | {}", &[&gs.cfg.stage.name().to_uppercase(), &if gs.cfg.slowmo_enabled { "ON" } else { "OFF" }, &gs.cfg.motion_blur.short_name()]);
        self.font.draw_centered_outlined(
            &sub,
            cx,
            top_y + center_h + 6.0 * ui_s,
            (1.35 * ui_s).max(1.0).round(),
            Color::new(0.95, 0.92, 0.84, 1.0),
            Color::new(0.03, 0.04, 0.07, 1.0),
        );

        if gs.time_scale < 0.95 && !gs.replay_mode {
            let badge = trf("SLOW-MO {:.1}X", &[&gs.time_scale]);
            self.font.draw_centered_outlined(
                &badge,
                cx,
                top_y + center_h + 24.0 * ui_s,
                (1.8 * ui_s).round().max(1.0),
                Color::new(0.56, 0.92, 1.0, 1.0),
                Color::new(0.03, 0.04, 0.08, 1.0),
            );
        }

        // --- DIREITA: JOGADOR 2 (MODO CONTRA) OU INIMIGOS ---
        let right_box_x = sw - margin - port_box;
        let box_y = top_y + 22.0 * ui_s;
        let bar_w = 228.0 * ui_s;
        let bar_x = right_box_x - 6.0 * ui_s - bar_w;

        if gs.cfg.mode == GameMode::Versus && gs.puppets.len() >= 2 {
            let p2 = &gs.puppets[1];
            let hp = p2.hp_ratio();
            let mood = if p2.is_ko() {
                PortraitMood::Ko
            } else if p2.is_head_stunned() {
                PortraitMood::Stunned
            } else {
                PortraitMood::Normal
            };
            self.font.draw_right_outlined(
                tr("PLAYER 2"),
                sw - margin,
                top_y,
                lbl_sc,
                Color::new(1.0, 0.56, 0.24, 1.0),
                Color::new(0.05, 0.03, 0.02, 1.0),
            );
            self.draw_riveted_plate(
                right_box_x,
                box_y,
                port_box,
                port_box,
                Color::new(0.22, 0.11, 0.07, 1.0),
                Color::new(0.76, 0.82, 0.92, 1.0),
            );
            self.draw_portrait(
                PortraitKind::OrangeNinja,
                mood,
                right_box_x + 8.0,
                box_y + 8.0,
                port_box - 16.0,
                true,
            );
            self.draw_beveled_bar(
                bar_x,
                box_y + 6.0 * ui_s,
                bar_w,
                22.0 * ui_s,
                hp,
                Color::new(0.98, 0.46, 0.12, 1.0),
                Color::new(1.0, 0.84, 0.46, 0.85),
                true,
            );
            self.font.draw_right_outlined(
                &format!("{}%", (hp * 100.0).round() as i32),
                bar_x + bar_w,
                box_y + 34.0 * ui_s,
                (1.9 * ui_s).round().max(1.0),
                Color::new(1.0, 0.96, 0.88, 1.0),
                Color::new(0.03, 0.04, 0.07, 1.0),
            );
        } else {
            let enemies: Vec<&crate::puppet::Puppet> = gs
                .puppets
                .iter()
                .enumerate()
                .filter(|(idx, p)| *idx > 0 && p.team != 0)
                .map(|(_, p)| p)
                .collect();
            if !enemies.is_empty() {
                let alive = enemies.iter().filter(|e| !e.is_ko()).count();
                let first_e = enemies[0];
                let ekind = if first_e.is_boss {
                    PortraitKind::CrimsonBoss
                } else if first_e.is_shadow {
                    PortraitKind::ShadowNinja
                } else {
                    PortraitKind::OrangeNinja
                };
                let emood = if alive == 0 {
                    PortraitMood::Ko
                } else if enemies.iter().any(|e| e.is_head_stunned()) {
                    PortraitMood::Stunned
                } else {
                    PortraitMood::Normal
                };

                self.font.draw_right_outlined(
                    &trf("ENEMIES {}/{}", &[&alive, &enemies.len()]),
                    sw - margin,
                    top_y,
                    lbl_sc,
                    Color::new(1.0, 0.56, 0.24, 1.0),
                    Color::new(0.05, 0.03, 0.02, 1.0),
                );
                self.draw_riveted_plate(
                    right_box_x,
                    box_y,
                    port_box,
                    port_box,
                    Color::new(0.22, 0.11, 0.07, 1.0),
                    Color::new(0.76, 0.82, 0.92, 1.0),
                );
                self.draw_portrait(
                    ekind,
                    emood,
                    right_box_x + 8.0,
                    box_y + 8.0,
                    port_box - 16.0,
                    true,
                );

                if enemies.len() == 1 {
                    let ehp = first_e.hp_ratio();
                    self.draw_beveled_bar(
                        bar_x,
                        box_y + 6.0 * ui_s,
                        bar_w,
                        22.0 * ui_s,
                        ehp,
                        Color::new(0.98, 0.46, 0.12, 1.0),
                        Color::new(1.0, 0.84, 0.46, 0.85),
                        true,
                    );
                    self.font.draw_right_outlined(
                        &format!("{}%", (ehp * 100.0).round() as i32),
                        bar_x + bar_w - 2.0 * ui_s,
                        box_y + 34.0 * ui_s,
                        (1.9 * ui_s).round().max(1.0),
                        Color::new(1.0, 0.96, 0.88, 1.0),
                        Color::new(0.03, 0.04, 0.07, 1.0),
                    );
                } else {
                    // Múltiplos inimigos: empilha barrinhas individuais adaptativas por lutador!
                    let n = enemies.len();
                    let stack_top = box_y + 6.0 * ui_s;
                    let stack_h = 56.0 * ui_s;
                    let gap = if n <= 4 { 4.0 * ui_s } else if n <= 7 { 2.0 * ui_s } else { 1.5 * ui_s };
                    let each_h = ((stack_h - gap * (n as f32 - 1.0)) / n as f32)
                        .clamp(3.0 * ui_s, 22.0 * ui_s);
                    for (row_i, enemy) in enemies.iter().enumerate() {
                        let ehp = enemy.hp_ratio();
                        let ry = stack_top + (row_i as f32) * (each_h + gap);
                        let (fill, hi) = if enemy.is_boss {
                            (
                                Color::new(0.94, 0.18, 0.18, 1.0),
                                Color::new(1.0, 0.64, 0.50, 0.85),
                            )
                        } else if enemy.is_shadow {
                            (
                                Color::new(0.46, 0.48, 0.58, 1.0),
                                Color::new(0.84, 0.88, 0.96, 0.85),
                            )
                        } else {
                            (
                                Color::new(0.98, 0.46, 0.12, 1.0),
                                Color::new(1.0, 0.84, 0.46, 0.85),
                            )
                        };
                        self.draw_beveled_bar(bar_x, ry, bar_w, each_h, ehp, fill, hi, true);
                    }
                }
            }
        }
    }

    fn draw_classic_combat_hud(&self, gs: &GameState, sw: f32, _sh: f32, ui_s: f32) {
        // Barras empilhadas (uma barra por lutador: time 0 azul em cima, inimigos laranja abaixo!)
        let bar_w = sw * 0.56;
        let bx = (sw - bar_w) * 0.5;
        let total = gs.puppets.len().max(1);
        let row_h = (64.0 / total as f32).clamp(5.0, 12.0) * ui_s;
        let mut y = 16.0 * ui_s;

        for (idx, p) in gs.puppets.iter().enumerate() {
            let col = if p.is_shadow {
                Color::new(0.14, 0.14, 0.18, 1.0)
            } else if p.is_boss {
                Color::new(0.92, 0.14, 0.14, 1.0)
            } else if idx == 0 || (p.team == 0 && gs.cfg.mode != GameMode::Versus) {
                Color::new(0.14, 0.52, 0.96, 1.0)
            } else {
                Color::new(0.95, 0.46, 0.12, 1.0)
            };
            draw_rectangle(bx, y, bar_w, row_h, Color::new(0.88, 0.89, 0.92, 1.0));
            draw_rectangle(bx, y, bar_w * p.hp_ratio(), row_h, col);
            draw_rectangle_lines(bx, y, bar_w, row_h, 1.5, BLACK);
            y += row_h + 1.0;
        }
        let title_y = (y + 16.0 * ui_s).max(56.0 * ui_s);
        self.font.draw_centered_outlined(
            &gs.active_mission_title,
            sw * 0.5,
            title_y,
            (2.4 * ui_s).round().max(2.0),
            Color::new(0.94, 0.18, 0.16, 1.0),
            Color::new(0.10, 0.04, 0.04, 1.0),
        );
        if gs.time_scale < 0.95 && !gs.replay_mode {
            self.font.draw_centered_outlined(
                &trf("SLOW-MO {:.1}X", &[&gs.time_scale]),
                sw * 0.5,
                title_y + 28.0 * ui_s,
                (1.8 * ui_s).round().max(1.0),
                Color::new(0.16, 0.34, 0.72, 1.0),
                WHITE,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_beveled_bar(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        ratio: f32,
        fill: Color,
        highlight: Color,
        right_to_left: bool,
    ) {
        let x = x.floor();
        let y = y.floor();
        let w = w.floor();
        let h = h.floor();
        let fill_w = (w * ratio.clamp(0.0, 1.0)).floor();

        draw_rectangle(x - 2.0, y - 2.0, w + 4.0, h + 4.0, Color::new(0.04, 0.05, 0.08, 1.0));
        draw_rectangle(x - 1.0, y - 1.0, w + 2.0, h + 2.0, Color::new(0.56, 0.62, 0.72, 1.0));
        draw_rectangle(x, y, w, h, Color::new(0.10, 0.11, 0.15, 1.0));

        if fill_w > 0.0 {
            let fx = if right_to_left { x + (w - fill_w) } else { x };
            draw_rectangle(fx, y, fill_w, h, fill);
            draw_rectangle(fx, y, fill_w, (h * 0.30).max(2.0), highlight);
            draw_rectangle(
                fx,
                y + h - (h * 0.22).max(2.0),
                fill_w,
                (h * 0.22).max(2.0),
                Color::new(0.0, 0.0, 0.0, 0.28),
            );
        }
    }

    fn draw_pause_overlay(&self, gs: &GameState, sw: f32, sh: f32, ui_s: f32, t: f32) {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.03, 0.07, 0.66));

        match gs.pause_page {
            PausePage::Root => {
                let pw = (500.0 * ui_s).max(246.).min(sw - 40.0);
                let ph = 370.0 * ui_s;
                let px = (sw - pw) * 0.5;
                let py = (sh - ph) * 0.5;
                arcade::panel(px,py,pw,ph,ui_s);
                let y0 = self.draw_page_header(
                    tr("JOGO PAUSADO"),
                    Some((
                        if gs.video.display_mode == DisplayMode::Fullscreen {
                            tr("TELA CHEIA")
                        } else {
                            tr("JANELA")
                        },
                        Color::new(0.60, 0.90, 1.0, 1.0),
                    )),
                    px,
                    py,
                    pw,
                    ui_s,
                );

                let rows: [(&str, &str, Color); 5] = [
                    (tr("CONTINUAR LUTA"), "", Color::new(0.42, 0.96, 0.56, 1.0)),
                    (tr("REINICIAR PARTIDA"), "", Color::new(0.46, 0.86, 1.0, 1.0)),
                    (tr("OPÇÕES DE VÍDEO"), tr("TELA · VSYNC >"), Color::new(1.0, 0.86, 0.34, 1.0)),
                    (tr("MENU PRINCIPAL"), "", Color::new(0.86, 0.90, 0.98, 1.0)),
                    (tr("SAIR DO JOGO"), "", Color::new(1.0, 0.44, 0.42, 1.0)),
                ];
                let row_h = 44.0 * ui_s;
                let gap = 7.0 * ui_s;
                for (i, &(lbl, val, acc)) in rows.iter().enumerate() {
                    let ry = y0 + (i as f32) * (row_h + gap);
                    self.draw_menu_row(
                        lbl,
                        val,
                        acc,
                        gs.pause_cursor == i,
                        acc,
                        px + 20.0 * ui_s,
                        ry,
                        pw - 40.0 * ui_s,
                        row_h,
                        ui_s,
                        t,
                    );
                }
            }
            PausePage::Options => {
                let pw = (760.0 * ui_s).max(336.).min(sw - 40.0);
                let ph = 545.0 * ui_s;
                let px = (sw - pw) * 0.5;
                let py = (sh - ph) * 0.5;
                arcade::panel(px,py,pw,ph,ui_s);
                self.draw_options_panel(
                    gs,
                    gs.options_tab,
                    gs.pause_cursor,
                    px,
                    py,
                    pw,
                    ph,
                    ui_s,
                    t,
                    true,
                );
            }
        }
    }

    fn draw_outcome_modal(&self, gs: &GameState, sw: f32, sh: f32, ui_s: f32) {
        let (title, sub, col_top, col_main) = match gs.outcome {
            MatchOutcome::Victory => {
                let finale = gs.cfg.mode == GameMode::Campaign && gs.cfg.mission == 20;
                let s = if finale {
                    tr("CONFIRMAR PARA VOLTAR AO MENU")
                } else if gs.cfg.mode == GameMode::Campaign {
                    tr("CONFIRMAR: PRÓXIMO NÍVEL  |  R: REPETIR  |  VOLTAR: MENU")
                } else {
                    tr("CONFIRMAR: JOGAR NOVAMENTE  |  VOLTAR: MENU")
                };
                let t = if finale && gs.cfg.campaign_clears.count_ones() == 20 {
                    tr("CAMPANHA CONCLUÍDA!")
                } else if finale {
                    tr("CHEFE DERROTADO!")
                } else if gs.cfg.mode == GameMode::Coop {
                    tr("VITÓRIA COOPERATIVA!")
                } else {
                    tr("VITÓRIA!")
                };
                (
                    t,
                    s,
                    Color::new(1.0, 0.98, 0.72, 1.0),
                    Color::new(1.0, 0.80, 0.22, 1.0),
                )
            }
            MatchOutcome::P1Victory => (
                tr("JOGADOR 1 VENCEU!"),
                tr("CONFIRMAR: REVANCHE  |  VOLTAR: MENU"),
                Color::new(0.76, 0.96, 1.0, 1.0),
                Color::new(0.24, 0.74, 1.0, 1.0),
            ),
            MatchOutcome::P2Victory => (
                tr("JOGADOR 2 VENCEU!"),
                tr("CONFIRMAR: REVANCHE  |  VOLTAR: MENU"),
                Color::new(1.0, 0.90, 0.64, 1.0),
                Color::new(1.0, 0.50, 0.14, 1.0),
            ),
            MatchOutcome::Defeat => (
                tr("K.O. - DERROTA"),
                tr("CONFIRMAR: TENTAR NOVAMENTE  |  VOLTAR: MENU"),
                Color::new(1.0, 0.78, 0.72, 1.0),
                Color::new(0.96, 0.26, 0.24, 1.0),
            ),
            MatchOutcome::Ongoing => return,
        };

        let y=(sh*0.35).round();
        let h=(172.*ui_s).round();
        draw_rectangle(0.,0.,sw,sh,Color::new(0.02,0.02,0.08,0.4));
        draw_rectangle(0.,y,sw,h,Color::new(0.03,0.035,0.09,0.95));
        draw_rectangle(0.,y,sw,(3.*ui_s).round().max(1.),col_main);
        draw_rectangle(0.,y+h,sw,(2.*ui_s).round().max(1.),col_main);
        if gs.cfg.visual_style == crate::video::VisualStyle::Stack {
            let tx = (sw - PixelFont::display_width(title)) * 0.5;
            self.font.display_text(title, tx, y + h * 0.32 - 6., col_main, Some(col_top));
        } else {
            let sc = self.fit(title, (6. * ui_s).round(), sw * 0.86);
            self.font.draw_centered_arcade(title, sw * 0.5, y + 36. * ui_s, sc, col_top, col_main, BLACK);
        }
        let sc=self.fit(sub,(2.*ui_s).round(),sw*0.94);
        self.font.draw_centered_outlined(sub,sw*0.5,y+119.*ui_s,sc,WHITE,BLACK);
    }

    fn draw_fps_badge(&self, fps: f32, sw: f32, ui_s: f32) {
        let txt = format!("{:.0} FPS", fps.round());
        let sc = (1.8 * ui_s).round().max(1.0);
        let (tw, _) = self.font.measure(&txt, sc);
        let bx = sw - tw - 22.0;
        let by = 96.0 * ui_s;
        draw_rectangle(bx - 6.0, by - 4.0, tw + 12.0, 7.0 * sc + 8.0, Color::new(0.04, 0.06, 0.10, 0.82));
        self.font.draw_outlined(
            &txt,
            bx,
            by,
            sc,
            Color::new(0.44, 0.98, 0.58, 1.0),
            Color::new(0.02, 0.03, 0.05, 1.0),
        );
    }
}

// ============================================================================
// GERADORES PROCEDURAIS DE SPRITES PIXEL-ART (`FilterMode::Nearest`)
// ============================================================================

fn finalize_nearest(img: &Image) -> Texture2D {
    let tex = Texture2D::from_image(img);
    tex.set_filter(FilterMode::Nearest);
    tex
}

// ----------------------------------------------------------------------------
// BOTÕES DE CONTROLE — desenho original no estilo "input prompts" pixel-art:
// tecla clara com contorno ardósia, brilho no canto superior esquerdo, lábio
// inferior e 2 px de lateral visível (volume 3D), glifos em fonte pixel própria.
// ----------------------------------------------------------------------------

/// Altura nativa de referência dos botões (o botão redondo tem 13 px de face + lateral).
const BTN_GRID_H: f32 = 13.0;
const BTN_OUTLINE: Color = Color::from_hex(0x363c54);
const BTN_HI: Color = Color::from_hex(0xffffff);
const BTN_FACE: Color = Color::from_hex(0xe3e8f1);
const BTN_LIP: Color = Color::from_hex(0xb3bbcd);
const BTN_SIDE: Color = Color::from_hex(0x949db4);
const BTN_SIDE_DK: Color = Color::from_hex(0x6f7891);
const BTN_INK: Color = Color::from_hex(0x2a3049);

const GLYPH_A: [&str; 5] = [".###.", "#...#", "#####", "#...#", "#...#"];
const GLYPH_B: [&str; 5] = ["####.", "#...#", "####.", "#...#", "####."];
const GLYPH_X: [&str; 5] = ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"];
const GLYPH_Y: [&str; 5] = ["#...#", ".#.#.", "..#..", "..#..", "..#.."];
const GLYPH_CROSS: [&str; 5] = ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"];
const GLYPH_CIRCLE: [&str; 5] = [".###.", "#...#", "#...#", "#...#", ".###."];
const GLYPH_SQUARE: [&str; 5] = ["#####", "#...#", "#...#", "#...#", "#####"];
const GLYPH_TRIANGLE: [&str; 5] = ["..#..", ".#.#.", ".#.#.", "#...#", "#####"];

/// Silhueta da face superior do botão redondo (13×12), linha a linha: (primeira, última coluna).
const ROUND_SPANS: [(i32, i32); 12] = [
    (4, 8),
    (2, 10),
    (1, 11),
    (1, 11),
    (0, 12),
    (0, 12),
    (0, 12),
    (0, 12),
    (1, 11),
    (1, 11),
    (2, 10),
    (4, 8),
];
/// Bumper (LB / L1) 19×9: canto externo bem arredondado, base reta.
const BUMPER_SPANS: [(i32, i32); 9] = [
    (4, 16),
    (2, 17),
    (1, 18),
    (0, 18),
    (0, 18),
    (0, 18),
    (0, 18),
    (0, 18),
    (1, 17),
];
/// Gatilho (LT / L2) 17×11: topo reto, ponta inferior arredondada para o lado de fora.
const TRIGGER_SPANS: [(i32, i32); 11] = [
    (1, 15),
    (0, 16),
    (0, 16),
    (0, 16),
    (0, 16),
    (0, 16),
    (0, 16),
    (1, 16),
    (2, 16),
    (4, 15),
    (7, 14),
];
/// Botão de menu (≡) 11×10.
const MENU_SPANS: [(i32, i32); 10] = [
    (3, 7),
    (1, 9),
    (0, 10),
    (0, 10),
    (0, 10),
    (0, 10),
    (0, 10),
    (0, 10),
    (1, 9),
    (3, 7),
];

/// Monta a "tecla" a partir da forma da face: silhueta = face ∪ face deslocada `depth` px para baixo;
/// contorno de 1 px, brilho no topo/esquerda, lábio embaixo da face e lateral em dois tons.
fn bake_keycap<F: Fn(i32, i32) -> bool>(w: i32, face_h: i32, depth: i32, face: F) -> Image {
    let h = face_h + depth;
    let mut img = Image::gen_image_color(w as u16, h as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    let in_face = |x: i32, y: i32| x >= 0 && x < w && y >= 0 && y < face_h && face(x, y);
    let in_sil = |x: i32, y: i32| (0..=depth).any(|k| in_face(x, y - k));
    let is_edge = |x: i32, y: i32| {
        in_sil(x, y) && (!in_sil(x - 1, y) || !in_sil(x + 1, y) || !in_sil(x, y - 1) || !in_sil(x, y + 1))
    };
    let half = face_h / 2;
    for y in 0..h {
        for x in 0..w {
            if !in_sil(x, y) {
                continue;
            }
            let col = if is_edge(x, y) {
                BTN_OUTLINE
            } else if in_face(x, y) {
                if is_edge(x, y - 1) || (is_edge(x - 1, y) && y <= half) {
                    BTN_HI
                } else if !in_face(x, y + 1) || (is_edge(x + 1, y) && y > half) {
                    BTN_LIP
                } else {
                    BTN_FACE
                }
            } else if is_edge(x, y + 1) {
                BTN_SIDE_DK
            } else {
                BTN_SIDE
            };
            img.set_pixel(x as u32, y as u32, col);
        }
    }
    img
}

fn spans_shape<const N: usize>(spans: &'static [(i32, i32); N], mirror_w: Option<i32>) -> impl Fn(i32, i32) -> bool {
    move |x: i32, y: i32| {
        let (l, r) = spans[y as usize];
        let x = match mirror_w {
            Some(w) => w - 1 - x,
            None => x,
        };
        x >= l && x <= r
    }
}

fn stamp_glyph(img: &mut Image, rows: &[&str], ox: i32, oy: i32, col: Color) {
    for (ry, row) in rows.iter().enumerate() {
        for (rx, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                img.set_pixel((ox + rx as i32) as u32, (oy + ry as i32) as u32, col);
            }
        }
    }
}

/// Glifos de 5 px de altura dos rótulos de ombro, gatilho e teclas (largura variável).
fn mini_glyph_4x5(c: char) -> [&'static str; 5] {
    match c {
        'L' => ["#...", "#...", "#...", "#...", "####"],
        'R' => ["###.", "#..#", "###.", "#.#.", "#..#"],
        'B' => ["###.", "#..#", "###.", "#..#", "###."],
        'T' => ["###", ".#.", ".#.", ".#.", ".#."],
        'A' => [".##.", "#..#", "####", "#..#", "#..#"],
        'C' => [".###", "#...", "#...", "#...", ".###"],
        'D' => ["###.", "#..#", "#..#", "#..#", "###."],
        'E' => ["####", "#...", "###.", "#...", "####"],
        'F' => ["####", "#...", "###.", "#...", "#..."],
        'N' => ["#..#", "##.#", "#.##", "#..#", "#..#"],
        'Q' => [".##.", "#..#", "#..#", "#.##", ".###"],
        'S' => [".###", "#...", ".##.", "...#", "###."],
        'W' => ["#...#", "#...#", "#.#.#", "#.#.#", ".#.#."],
        '1' => [".#.", "##.", ".#.", ".#.", "###"],
        '2' => ["###.", "...#", ".##.", "#...", "####"],
        '3' => ["###.", "...#", ".##.", "...#", "###."],
        '7' => ["####", "...#", "..#.", ".#..", ".#.."],
        '-' => ["...", "...", "###", "...", "..."],
        _ => ["...", "...", "...", "...", "..."],
    }
}

fn label_width(label: &str) -> i32 {
    let ws: Vec<i32> = label.chars().map(|c| mini_glyph_4x5(c)[0].len() as i32).collect();
    ws.iter().sum::<i32>() + (ws.len() as i32 - 1).max(0)
}

fn stamp_label(img: &mut Image, label: &str, face_w: i32, oy: i32) {
    let mut x = (face_w - label_width(label)) / 2;
    for ch in label.chars() {
        let g = mini_glyph_4x5(ch);
        stamp_glyph(img, &g, x, oy, BTN_INK);
        x += g[0].len() as i32 + 1;
    }
}

/// Tecla de teclado 11 px de face + 2 px de lateral, larga o bastante para o rótulo (mín. 13 px).
fn keycap_image(label: &str) -> Image {
    let w = (label_width(label) + 6).max(13);
    let face = move |x: i32, y: i32| {
        let corner = (y == 0 || y == 10) && (x == 0 || x == w - 1);
        !corner
    };
    let mut img = bake_keycap(w, 11, 2, face);
    stamp_label(&mut img, label, w, 3);
    img
}

/// Botão de face redondo 13×14 com glifo colorido 5×5 centralizado na face.
fn face_btn_image(glyph: &[&str; 5], col: Color) -> Image {
    let mut img = bake_keycap(13, 12, 2, spans_shape(&ROUND_SPANS, None));
    stamp_glyph(&mut img, glyph, 4, 3, col);
    img
}

fn bake_face_btn(glyph: &[&str; 5], col: Color) -> Texture2D {
    finalize_nearest(&face_btn_image(glyph, col))
}

/// Bumper LB/RB (L1/R1) 19×11 — `left` arredonda o canto superior esquerdo, o direito espelha.
fn bumper_btn_image(label: &str, left: bool) -> Image {
    let w = 19;
    let mut img = bake_keycap(w, 9, 2, spans_shape(&BUMPER_SPANS, if left { None } else { Some(w) }));
    stamp_label(&mut img, label, w, 2);
    img
}

fn bake_bumper_btn(label: &str, left: bool) -> Texture2D {
    finalize_nearest(&bumper_btn_image(label, left))
}

/// Gatilho LT/RT (L2/R2) 17×13 — ponta inferior arredondada para fora.
fn trigger_btn_image(label: &str, left: bool) -> Image {
    let w = 17;
    let mut img = bake_keycap(w, 11, 2, spans_shape(&TRIGGER_SPANS, if left { None } else { Some(w) }));
    stamp_label(&mut img, label, w, 3);
    img
}

fn bake_trigger_btn(label: &str, left: bool) -> Texture2D {
    finalize_nearest(&trigger_btn_image(label, left))
}

/// Direcional em cruz 15×17 com setas gravadas e cavidade central.
fn dpad_icon_image() -> Image {
    let face = |x: i32, y: i32| {
        let vert = (5..=9).contains(&x) && (0..=14).contains(&y);
        let horz = (5..=9).contains(&y) && (0..=14).contains(&x);
        let round_v = (x == 5 || x == 9) && (y == 0 || y == 14);
        let round_h = (y == 5 || y == 9) && (x == 0 || x == 14);
        (vert || horz) && !round_v && !round_h
    };
    let mut img = bake_keycap(15, 15, 2, face);
    for &(x, y) in &[(7, 2), (6, 3), (7, 3), (8, 3)] {
        img.set_pixel(x, y, BTN_SIDE); // cima
    }
    for &(x, y) in &[(7, 12), (6, 11), (7, 11), (8, 11)] {
        img.set_pixel(x, y, BTN_SIDE); // baixo
    }
    for &(x, y) in &[(2, 7), (3, 6), (3, 7), (3, 8)] {
        img.set_pixel(x, y, BTN_SIDE); // esquerda
    }
    for &(x, y) in &[(12, 7), (11, 6), (11, 7), (11, 8)] {
        img.set_pixel(x, y, BTN_SIDE); // direita
    }
    for &(x, y) in &[(6, 7), (7, 6), (8, 7), (7, 8)] {
        img.set_pixel(x, y, BTN_LIP);
    }
    img.set_pixel(7, 7, BTN_SIDE);
    img
}

fn bake_dpad_icon() -> Texture2D {
    finalize_nearest(&dpad_icon_image())
}

/// Botão de menu/pausa (≡) 11×12.
fn menu_icon_image() -> Image {
    let mut img = bake_keycap(11, 10, 2, spans_shape(&MENU_SPANS, None));
    for &ly in &[3u32, 5, 7] {
        for lx in 3u32..=7 {
            img.set_pixel(lx, ly, BTN_INK);
        }
    }
    img
}

fn bake_menu_icon() -> Texture2D {
    finalize_nearest(&menu_icon_image())
}

/// Emblema pixel-art de katanas cruzadas + brilho dourado para o título principal!
fn bake_katana_emblem() -> Texture2D {
    let sz = 24usize;
    let mut img = Image::gen_image_color(sz as u16, sz as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    let dark = Color::new(0.06, 0.07, 0.11, 1.0);
    let steel = Color::new(0.76, 0.88, 0.98, 1.0);
    let white_hi = Color::new(0.98, 0.99, 1.0, 1.0);
    let gold = Color::new(0.98, 0.78, 0.24, 1.0);
    let grip = Color::new(0.22, 0.46, 0.86, 1.0);

    // Lâminas cruzadas (duas diagonais com contorno escuro)
    for i in 3usize..20usize {
        for &(x, y) in &[(i, i), (23 - i, i)] {
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && ny >= 0 && nx < sz as i32 && ny < sz as i32 {
                        let cur = img.get_pixel(nx as u32, ny as u32);
                        if cur.a < 0.1 {
                            img.set_pixel(nx as u32, ny as u32, dark);
                        }
                    }
                }
            }
        }
    }
    for i in 3usize..20usize {
        let is_grip = i >= 16;
        let is_guard = i == 15;
        let col = if is_guard {
            gold
        } else if is_grip {
            grip
        } else if i % 3 == 0 {
            white_hi
        } else {
            steel
        };
        img.set_pixel(i as u32, i as u32, col);
        img.set_pixel((23 - i) as u32, i as u32, col);
        if is_guard {
            if i + 1 < sz && i >= 1 {
                img.set_pixel((i + 1) as u32, (i - 1) as u32, gold);
                img.set_pixel((i - 1) as u32, (i + 1) as u32, gold);
                img.set_pixel((22 - i) as u32, (i - 1) as u32, gold);
                img.set_pixel((24 - i).min(sz - 1) as u32, (i + 1) as u32, gold);
            }
        }
    }

    // Estrela/shuriken dourada no centro do cruzamento
    for &(sx, sy) in &[(11, 11), (12, 11), (11, 12), (12, 12)] {
        img.set_pixel(sx, sy, gold);
    }
    finalize_nearest(&img)
}

/// Retrato pixel-art 24×24 de cada ninja (estilo foto do HUD no mockup!)
fn bake_ninja_portrait(kind: PortraitKind, mood: PortraitMood) -> Texture2D {
    let sz = 24usize;
    let mut img = Image::gen_image_color(sz as u16, sz as u16, Color::new(0.08, 0.11, 0.18, 1.0));
    let (mut body, mut hi, mut lo, mut band, bg_lo) = match kind {
        PortraitKind::BlueNinja => (
            Color::new(0.10, 0.50, 0.96, 1.0),
            Color::new(0.42, 0.80, 1.0, 1.0),
            Color::new(0.05, 0.26, 0.60, 1.0),
            Color::new(0.06, 0.34, 0.78, 1.0),
            Color::new(0.07, 0.15, 0.28, 1.0),
        ),
        PortraitKind::OrangeNinja => (
            Color::new(0.95, 0.44, 0.10, 1.0),
            Color::new(1.0, 0.74, 0.36, 1.0),
            Color::new(0.58, 0.22, 0.04, 1.0),
            Color::new(0.84, 0.28, 0.06, 1.0),
            Color::new(0.24, 0.12, 0.07, 1.0),
        ),
        PortraitKind::GreenNinja => (
            Color::new(0.16, 0.78, 0.40, 1.0),
            Color::new(0.52, 0.98, 0.64, 1.0),
            Color::new(0.08, 0.44, 0.20, 1.0),
            Color::new(0.10, 0.58, 0.28, 1.0),
            Color::new(0.06, 0.20, 0.13, 1.0),
        ),
        PortraitKind::ShadowNinja => (
            Color::new(0.16, 0.18, 0.24, 1.0),
            Color::new(0.34, 0.38, 0.48, 1.0),
            Color::new(0.07, 0.08, 0.12, 1.0),
            Color::new(0.86, 0.16, 0.24, 1.0),
            Color::new(0.14, 0.07, 0.12, 1.0),
        ),
        PortraitKind::CrimsonBoss => (
            Color::new(0.88, 0.14, 0.14, 1.0),
            Color::new(1.0, 0.48, 0.36, 1.0),
            Color::new(0.48, 0.06, 0.06, 1.0),
            Color::new(0.98, 0.80, 0.20, 1.0),
            Color::new(0.26, 0.06, 0.07, 1.0),
        ),
    };

    if mood == PortraitMood::Stunned {
        body = Color::new(0.98, 0.18, 0.16, 1.0);
        hi = Color::new(1.0, 0.58, 0.48, 1.0);
        lo = Color::new(0.56, 0.08, 0.08, 1.0);
    } else if mood == PortraitMood::Ko {
        body = Color::new(0.46, 0.48, 0.54, 1.0);
        hi = Color::new(0.64, 0.66, 0.72, 1.0);
        lo = Color::new(0.26, 0.28, 0.34, 1.0);
        band = Color::new(0.32, 0.34, 0.40, 1.0);
    }

    let ink = Color::new(0.04, 0.05, 0.08, 1.0);

    // Fundo com gradiente sutil
    for y in 0..sz {
        let f = y as f32 / sz as f32;
        let bg = Color::new(
            bg_lo.r * (0.65 + 0.5 * f),
            bg_lo.g * (0.65 + 0.5 * f),
            bg_lo.b * (0.65 + 0.5 * f),
            1.0,
        );
        for x in 0..sz {
            img.set_pixel(x as u32, y as u32, bg);
        }
    }

    // Pontas da faixa ninja flutuando à esquerda
    for &(px, py) in &[
        (2, 8), (3, 8), (4, 9), (5, 9), (3, 10), (4, 10), (2, 11), (3, 11),
    ] {
        img.set_pixel(px, py, band);
    }

    // Ombros + pescoço + cabeça redonda com contorno preto
    for y in 0..sz {
        for x in 0..sz {
            let dx = x as f32 - 12.5;
            let dy = y as f32 - 12.5;
            let d = (dx * dx + dy * dy).sqrt();
            if d <= 8.6 {
                let col = if d > 7.4 {
                    ink
                } else if y >= 9 && y <= 13 {
                    // Faixa ninja na testa/olhos
                    if y == 9 || y == 13 { ink } else { band }
                } else if dy < -2.2 && dx < 2.0 {
                    hi
                } else if dy > 3.0 {
                    lo
                } else {
                    body
                };
                img.set_pixel(x as u32, y as u32, col);
            } else if y >= 20 && x >= 7 && x <= 18 {
                let col = if x == 7 || x == 18 || y == 20 { ink } else { lo };
                img.set_pixel(x as u32, y as u32, col);
            }
        }
    }

    // Olhos expressivos dentro da faixa
    let eye_col = match (kind, mood) {
        (_, PortraitMood::Ko) => Color::new(0.90, 0.92, 0.96, 1.0),
        (_, PortraitMood::Stunned) => Color::new(1.0, 0.94, 0.30, 1.0),
        (PortraitKind::ShadowNinja, _) => Color::new(1.0, 0.28, 0.28, 1.0),
        (PortraitKind::CrimsonBoss, _) => Color::new(1.0, 0.92, 0.34, 1.0),
        _ => Color::new(0.98, 0.99, 1.0, 1.0),
    };

    match mood {
        PortraitMood::Normal => {
            // Olhos ferozes inclinados
            for &(ex, ey) in &[(9, 11), (10, 11), (11, 11), (10, 12), (14, 11), (15, 11), (16, 11), (15, 12)] {
                img.set_pixel(ex, ey, eye_col);
            }
        }
        PortraitMood::Stunned => {
            // Olhos arregalados + estrelinhas no topo
            for &(ex, ey) in &[(9, 11), (10, 11), (9, 12), (15, 11), (16, 11), (16, 12)] {
                img.set_pixel(ex, ey, eye_col);
            }
            for &(sx, sy) in &[(7, 3), (12, 2), (17, 3)] {
                img.set_pixel(sx, sy, Color::new(1.0, 0.92, 0.24, 1.0));
            }
        }
        PortraitMood::Ko => {
            // Olhos X X
            for &(ex, ey) in &[
                (9, 10), (11, 10), (10, 11), (9, 12), (11, 12),
                (14, 10), (16, 10), (15, 11), (14, 12), (16, 12),
            ] {
                img.set_pixel(ex, ey, eye_col);
            }
        }
    }

    finalize_nearest(&img)
}

#[cfg(test)]
mod button_sheet_tests {
    use super::*;

    /// `cargo test --release button_sheet -- --ignored`: exporta a folha de botões ampliada 6× em
    /// `BUTTON_SHEET_PNG` (padrão `target/button_sheet.png`) para revisão visual.
    #[test]
    #[ignore]
    fn button_sheet() {
        let icons = vec![
            face_btn_image(&GLYPH_A, Color::from_hex(0x35a046)),
            face_btn_image(&GLYPH_B, Color::from_hex(0xd23c36)),
            face_btn_image(&GLYPH_X, Color::from_hex(0x3672d2)),
            face_btn_image(&GLYPH_Y, Color::from_hex(0xd08e12)),
            face_btn_image(&GLYPH_CROSS, Color::from_hex(0x3a80d6)),
            face_btn_image(&GLYPH_CIRCLE, Color::from_hex(0xd84242)),
            face_btn_image(&GLYPH_SQUARE, Color::from_hex(0xc84aac)),
            face_btn_image(&GLYPH_TRIANGLE, Color::from_hex(0x2c9e6e)),
            bumper_btn_image("LB", true),
            bumper_btn_image("RB", false),
            trigger_btn_image("LT", true),
            trigger_btn_image("RT", false),
            bumper_btn_image("L1", true),
            bumper_btn_image("R1", false),
            trigger_btn_image("L2", true),
            trigger_btn_image("R2", false),
            dpad_icon_image(),
            menu_icon_image(),
            keycap_image("WASD"),
            keycap_image("Q"),
            keycap_image("F3"),
            keycap_image("ESC"),
            keycap_image("ENTER"),
            keycap_image("TAB"),
        ];
        let (cell_w, cell_h, cols) = (32usize, 20usize, 6usize);
        let rows = icons.len().div_ceil(cols);
        let (sw, sh) = (cell_w * cols, cell_h * rows);
        let bg = Color::from_hex(0x0a0f1a);
        let mut sheet = Image::gen_image_color(sw as u16, sh as u16, bg);
        for (k, img) in icons.iter().enumerate() {
            let ox = (k % cols) * cell_w + (cell_w - img.width as usize) / 2;
            let oy = (k / cols) * cell_h + (cell_h - img.height as usize) / 2;
            for y in 0..img.height as u32 {
                for x in 0..img.width as u32 {
                    let c = img.get_pixel(x, y);
                    if c.a > 0.5 {
                        sheet.set_pixel(ox as u32 + x, oy as u32 + y, c);
                    }
                }
            }
        }
        let s = 6usize;
        let mut big = Image::gen_image_color((sw * s) as u16, (sh * s) as u16, bg);
        for y in 0..sh * s {
            for x in 0..sw * s {
                // export_png grava de baixo para cima: inverte as linhas aqui
                let c = sheet.get_pixel((x / s) as u32, (sh - 1 - y / s) as u32);
                big.set_pixel(x as u32, y as u32, c);
            }
        }
        let out = std::env::var("BUTTON_SHEET_PNG").unwrap_or_else(|_| "target/button_sheet.png".into());
        big.export_png(&out);
    }
}
