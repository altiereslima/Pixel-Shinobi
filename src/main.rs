//! PIXEL SHINOBI — Jogo nativo em Rust (física Verlet 1:1 a 70 Hz)
//! + Menu profissional estilo Dusk Patrol com 4 modos (Campanha, Batalha, Contra 2P, Cooperativo 2P)
//! + Opções de Vídeo em tempo real (Tela Cheia padrão, Janela, Resolução, VSync WGL)
//! + Interface e tipografia 100% Pixel-Art + Ícones Xbox & PlayStation!

#![cfg_attr(all(target_os = "windows", not(debug_assertions), not(test)), windows_subsystem = "windows")]

mod ai;
mod audio;
mod constants;
mod dusk_kit;
mod game;
mod i18n;
mod gamepad;
mod physics;
mod pixel_art;
mod pixel_font;
mod pixel_ui;
mod puppet;
mod review;
mod relic;
mod render_original;
mod render_pixel;
mod stage_volcano;
mod stages;
mod video;
mod weapon;

use crate::i18n::{tr};
use macroquad::miniquad::conf::Platform;
use macroquad::prelude::*;

use constants::*;
use game::{AppScreen, GameState, MatchOutcome, MenuPage, OptionsTab, PausePage};
use gamepad::{GamepadPoller, GamepadSnapshot};
use physics::Vec3;
use pixel_ui::PixelUi;
use render_original::render_game;
use render_pixel::PixelRenderer;
use video::{DisplayMode, PersistedSettings, VideoSettings};
#[cfg(test)]
use weapon::WeaponKind;

fn is_preview_mode() -> bool {
    std::env::args().any(|a| a == "--capture-preview" || a == "--test-match")
}

fn window_conf() -> Conf {
    let preview = is_preview_mode();
    let settings = PersistedSettings::load();
    let (win_w, win_h) = if preview {
        let factor = std::env::args().find_map(|a| a.strip_prefix("--pixel-scale=")?.parse::<i32>().ok()).unwrap_or(2).clamp(1,4);
        let (w,h) = render_pixel::STACK_SIZE;
        (w * factor, h * factor)
    } else {
        let (w, h) = settings.video.window_res.dimensions();
        (w as i32, h as i32)
    };
    let fullscreen = if preview {
        std::env::args().any(|a| a == "--preview-fullscreen")
    } else {
        settings.video.display_mode == DisplayMode::Fullscreen
    };

    Conf {
        window_title: "PIXEL SHINOBI".to_string(),
        icon: Some(macroquad::miniquad::conf::Icon {
            small: *include_bytes!(concat!(env!("OUT_DIR"),"/icon16.rgba")),
            medium: *include_bytes!(concat!(env!("OUT_DIR"),"/icon32.rgba")),
            big: *include_bytes!(concat!(env!("OUT_DIR"),"/icon64.rgba")),
        }),
        window_width: win_w,
        window_height: win_h,
        fullscreen,
        high_dpi: true,
        window_resizable: true,
        platform: Platform {
            swap_interval: Some(if settings.video.vsync { 1 } else { 0 }),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let preview_dir = args
        .iter()
        .position(|a| a == "--capture-preview")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let is_preview = preview_dir.is_some();

    let saved = PersistedSettings::load();
    let mut gs = GameState::new();
    gs.apply_persisted_settings(&saved);
    if is_preview_mode() {
        gs.sound.enabled = false;
        gs.relics.remaining = 20;
    }
    if is_preview {
        gs.cfg.visual_style = video::VisualStyle::Stack;
    }
    // `--lang en|es|fr|de|it|pt` força o idioma (útil para capturas de tela)
    if let Some(l) = args
        .iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1))
        .and_then(|c| i18n::Lang::from_code(c))
    {
        i18n::set_lang(l);
    }

    let pixel_renderer = PixelRenderer::new();
    let pixel_ui = PixelUi::new();
    if args.iter().any(|s| s=="--test-match") {
        review::test_match(&mut gs, &pixel_renderer, &pixel_ui).await;
        return;
    }
    let extras = args.iter().any(|s|s=="--review-stack");
    let mut gamepad = GamepadPoller::new();
    let mut accumulator = 0.0f32;
    let mut initial_video_synced = is_preview;
    let mut preview_step: usize = 0;

    loop {
        let raw_dt = get_frame_time();
        if raw_dt > 0.0001 {
            let inst_fps = (1.0 / raw_dt).clamp(1.0, 999.0);
            gs.fps_smoothed = gs.fps_smoothed * 0.90 + inst_fps * 0.10;
        }
        let frame_dt = raw_dt.min(0.05);
        accumulator += if is_preview { SIM_TICK_DT } else { frame_dt };

        // Sincroniza modo Tela Cheia / VSync no 1º frame real (contorna miniquad.fullscreen=false inicial!)
        if !initial_video_synced {
            initial_video_synced = true;
            video::apply_display_settings(gs.video.display_mode, gs.video.window_res);
            video::apply_vsync(gs.video.vsync);
        }

        let pads = gamepad.poll_pair();
        let gp1 = pads[0];
        let gp2 = pads[1];

        // Auto-detecta controle PlayStation / Xbox quando conectado (se usuário não travou manualmente)
        if !gs.controller_style_locked {
            if let Some(det) = gp1.detected_style {
                gs.controller_style = det;
            }
        }

        if !is_preview {
            handle_global_input(&mut gs, &gp1, &gp2, is_preview);
        }

        // Aplica alterações pendentes de vídeo/VSync em tempo real e persiste em disco
        if gs.display_dirty {
            gs.display_dirty = false;
            if !is_preview {
                video::apply_display_settings(gs.video.display_mode, gs.video.window_res);
            }
        }
        if gs.vsync_dirty {
            gs.vsync_dirty = false;
            if !is_preview {
                video::apply_vsync(gs.video.vsync);
            }
        }
        if gs.settings_dirty {
            gs.settings_dirty = false;
            if !is_preview {
                gs.to_persisted_settings().save();
            }
        }

        if gs.quit_requested {
            video::request_quit();
            break;
        }

        // Entrada 100% Gamepad + Teclado para P1 e P2 (Mouse 100% desativado no combate!)
        let (p1_impulse, p2_impulse) = collect_players_impulse(&gs, &gp1, &gp2);
        let rewind_held =
            gs.screen == AppScreen::Playing && !gs.paused && (is_key_down(KeyCode::Q) || gp1.rewind_held);
        let forward_held =
            gs.screen == AppScreen::Playing && !gs.paused && (is_key_down(KeyCode::E) || gp1.forward_held);

        // Loop fixo exato a 70 Hz (`SIM_TICK_DT = 1/70s = 0.014285714s`)
        while accumulator >= SIM_TICK_DT {
            gs.fixed_tick_players(p1_impulse, p2_impulse, rewind_held, forward_held);
            accumulator -= SIM_TICK_DT;
        }

        if gs.cfg.visual_style != video::VisualStyle::Classic {
            pixel_renderer.render(&gs, &pixel_ui, gp1.connected, gp2.connected);
        } else {
            render_game(&gs, &pixel_ui, gp1.connected, gp2.connected);
        }

        if is_key_pressed(KeyCode::F12) {
            let fname = format!("pixel_shinobi_shot_{}.png", (get_time() * 1000.0) as u64);
            get_screen_data().export_png(&fname);
        }

        if let Some(ref dir) = preview_dir {
            preview_step += 1;
            match preview_step {
                6 => {
                    // Draw the same background a new player will see on first launch.
                    gs.cfg.stage = PersistedSettings::default().stage;
                    gs.menu_page = MenuPage::Main;
                    gs.menu_cursor = 0;
                    for _ in 0..25 {
                        gs.fixed_tick(Vec3::ZERO, false, false);
                    }
                }
                9 => {
                    get_screen_data().export_png(&format!("{}/01_menu_main.png", dir));
                    // 2. Opções de Vídeo (Tela Cheia / Janela / Resolução / VSync)
                    gs.menu_page = MenuPage::Options;
                    gs.options_tab = OptionsTab::Video;
                    gs.menu_cursor = 0;
                }
                12 => {
                    get_screen_data().export_png(&format!("{}/02_menu_video.png", dir));
                    // 3. Cenário 1: Sanctuary Peak (Amanhecer Alpino nas Nuvens) — Campanha!
                    gs.start_campaign_mission(1);
                    gs.cfg.stage = stages::StageTheme::SanctuaryIsle;
                    gs.elapsed_secs = INTRO_GRACE_SECS + 1.0;
                    for _ in 0..30 {
                        gs.fixed_tick(Vec3::new(-0.22, -0.10, 0.0), false, false);
                    }
                }
                15 => {
                    get_screen_data().export_png(&format!("{}/03_stage_sanctuary.png", dir));
                    // 4. Cenário 2: Autumn Lake (Lago do Crepúsculo) — confronto sem relíquias
                    gs.cfg.stage = stages::StageTheme::AutumnLake;
                    gs.start_versus();
                    gs.elapsed_secs = INTRO_GRACE_SECS + 1.0;
                    for _ in 0..90 {
                        gs.fixed_tick_players(
                            Vec3::new(-0.285, -0.02, 0.0),
                            Vec3::new(0.285, -0.02, 0.0),
                            false, false,
                        );
                    }
                }
                19 => {
                    get_screen_data().export_png(&format!("{}/04_stage_autumn_versus.png", dir));
                    if extras {
                        for (suffix,degrees) in [("esquerda",-14.), ("centro",0.), ("direita",14.)] {
                            next_frame().await;
                            pixel_renderer.lock_preview_angle(Some(degrees));
                            pixel_renderer.render(&gs,&pixel_ui,false,false);
                            get_screen_data().export_png(&format!("{dir}/giro_{suffix}.png"));
                        }
                        pixel_renderer.lock_preview_angle(None);
                    }
                    // 5. Cenário 3: Moonlit Dojo (Kyoto sob o Luar) — Modo Cooperativo P1 + P2 Verde!
                    gs.cfg.stage = stages::StageTheme::MoonlitDojo;
                    gs.cfg.num_ai = 2;
                    gs.start_coop();
                    gs.elapsed_secs = INTRO_GRACE_SECS + 1.0;
                    for _ in 0..28 {
                        gs.fixed_tick_players(
                            Vec3::new(-0.24, -0.10, 0.0),
                            Vec3::new(-0.18, -0.12, 0.0),
                            false,
                            false,
                        );
                    }
                }
                23 => {
                    get_screen_data().export_png(&format!("{}/05_stage_moonlit_coop.png", dir));
                    // 6. Cenário 4: Crimson Caldera (Vulcão ao Eclipse — Boss!)
                    gs.start_campaign_mission(20);
                    gs.cfg.stage = stages::StageTheme::CrimsonAbyss;
                    gs.elapsed_secs = INTRO_GRACE_SECS + 1.0;
                    for _ in 0..32 {
                        gs.fixed_tick(Vec3::new(-0.26, -0.12, 0.0), false, false);
                    }
                }
                27 => {
                    get_screen_data().export_png(&format!("{}/06_stage_crimson_boss.png", dir));
                    // 7. Novo Cenário 5: Emerald Falls (Fiorde Esmeralda & Cachoeiras de Jade!)
                    gs.cfg.stage = stages::StageTheme::EmeraldFalls;
                    gs.start_versus();
                    gs.elapsed_secs = INTRO_GRACE_SECS + 1.0;
                    for _ in 0..28 {
                        gs.fixed_tick_players(
                            Vec3::new(-0.24, -0.10, 0.0),
                            Vec3::new(0.24, -0.10, 0.0),
                            false,
                            false,
                        );
                    }
                }
                31 => {
                    get_screen_data().export_png(&format!("{}/07_stage_emerald_falls.png", dir));
                    // 8. Menu de Pausa com Opções de Vídeo
                    gs.paused = true;
                    gs.pause_page = PausePage::Root;
                    gs.pause_cursor = 2;
                }
                34 => {
                    get_screen_data().export_png(&format!("{}/08_pause_menu.png", dir));
                    if extras {review::screens(&mut gs,&pixel_renderer,&pixel_ui,dir).await;}
                    break;
                }
                _ => {}
            }
        }

        next_frame().await;
    }
}

fn handle_global_input(
    gs: &mut GameState,
    gp1: &GamepadSnapshot,
    gp2: &GamepadSnapshot,
    is_preview: bool,
) {
    // Atalho universal Alt+Enter ou F11: alterna Tela Cheia <-> Janela a qualquer momento!
    let alt_down = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
    if is_key_pressed(KeyCode::F11) || (alt_down && is_key_pressed(KeyCode::Enter)) {
        gs.video.display_mode = gs.video.display_mode.toggle();
        gs.display_dirty = true;
        gs.settings_dirty = true;
        gs.sound.play_ui_confirm();
        return;
    }

    // F6: troca o idioma em qualquer tela (Português → English → Español → Français → Deutsch → Italiano)
    if is_key_pressed(KeyCode::F6) {
        i18n::set_lang(i18n::lang().next());
        gs.settings_dirty = true;
        gs.sound.play_ui_move();
    }
    if is_key_pressed(KeyCode::F5) {
        gs.controller_style = gs.controller_style.toggle();
        gs.controller_style_locked = true;
        gs.settings_dirty = true;
        gs.sound.play_ui_move();
    }
    if is_key_pressed(KeyCode::F1) || gp1.toggle_slowmo_pressed {
        gs.cfg.slowmo_enabled = !gs.cfg.slowmo_enabled;
        gs.settings_dirty = true;
        gs.banners.push(game::FloatingBanner {
            text: if gs.cfg.slowmo_enabled {
                tr("SLOW MOTION: ON").to_string()
            } else {
                tr("SLOW MOTION: OFF").to_string()
            },
            pos: Vec3::new(0.0, 58.0, 0.0),
            life: 0.9,
            color: [0.65, 0.92, 1.0, 1.0],
        });
    }
    if is_key_pressed(KeyCode::F2) {
        gs.cfg.motion_blur = gs.cfg.motion_blur.next();
        gs.settings_dirty = true;
    }
    if gs.can_change_stage() && (is_key_pressed(KeyCode::F3) || gp1.next_stage_pressed) {
        gs.cfg.stage = gs.cfg.stage.next();
        gs.settings_dirty = true;
        gs.sound.play_ui_move();
    }
    if is_key_pressed(KeyCode::F4) {
        gs.cfg.visual_style = gs.cfg.visual_style.cycle(false);
        gs.settings_dirty = true;
        gs.sound.play_ui_move();
    }

    let _ = is_preview;
    match gs.screen {
        AppScreen::Menu => handle_menu_input(gs, read_nav(gp1), gp1.pause_pressed),
        AppScreen::Playing => handle_playing_input(gs, gp1, gp2),
    }
}

#[derive(Default)]
struct NavInput {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    confirm: bool,
    back: bool,
    tab_switch: bool,
}

fn read_nav(gp: &GamepadSnapshot) -> NavInput {
    let alt_down = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
    NavInput {
        up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || gp.nav_up_pressed,
        down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) || gp.nav_down_pressed,
        left: is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) || gp.nav_left_pressed,
        right: is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) || gp.nav_right_pressed,
        confirm: (!alt_down && is_key_pressed(KeyCode::Enter))
            || is_key_pressed(KeyCode::Space)
            || gp.confirm_pressed,
        back: is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::Backspace)
            || gp.back_pressed,
        tab_switch: is_key_pressed(KeyCode::Tab)
            || is_key_pressed(KeyCode::Q)
            || is_key_pressed(KeyCode::E)
            || gp.left_bumper_pressed
            || gp.right_bumper_pressed,
    }
}

fn step_cursor(cursor: &mut usize, count: usize, nav: &NavInput, sound: &audio::SoundBank) {
    if nav.up {
        *cursor = (*cursor + count - 1) % count;
        sound.play_ui_move();
    }
    if nav.down {
        *cursor = (*cursor + 1) % count;
        sound.play_ui_move();
    }
}

fn handle_menu_input(gs: &mut GameState, nav: NavInput, start_pressed: bool) {
    match gs.menu_page {
        MenuPage::Main => {
            step_cursor(&mut gs.menu_cursor, 6, &nav, &gs.sound);
            match gs.menu_cursor {
                0 => {
                    if nav.confirm || start_pressed {
                        gs.sound.play_ui_confirm();
                        gs.resume_campaign();
                    }
                }
                1 => {
                    // MODO BATALHA
                    if nav.confirm || nav.right {
                        gs.sound.play_ui_confirm();
                        gs.menu_page = MenuPage::Battle;
                        gs.menu_cursor = 0;
                    }
                }
                2 => {
                    // MODO CONTRA
                    if nav.confirm || nav.right {
                        gs.sound.play_ui_confirm();
                        gs.menu_page = MenuPage::Versus;
                        gs.menu_cursor = 0;
                    }
                }
                3 => {
                    // MODO COOPERATIVO
                    if nav.confirm || nav.right {
                        gs.sound.play_ui_confirm();
                        gs.menu_page = MenuPage::Coop;
                        gs.menu_cursor = 0;
                    }
                }
                4 => {
                    // OPÇÕES
                    if nav.confirm || nav.right {
                        gs.sound.play_ui_confirm();
                        gs.menu_page = MenuPage::Options;
                        gs.options_tab = OptionsTab::Video;
                        gs.menu_cursor = 0;
                    }
                }
                5 => {
                    // SAIR DO JOGO
                    if nav.confirm {
                        gs.sound.play_ui_back();
                        gs.quit_requested = true;
                    }
                }
                _ => {}
            }
        }
        MenuPage::Battle => {
            if nav.back {
                gs.sound.play_ui_back();
                gs.menu_page = MenuPage::Main;
                gs.menu_cursor = 1;
                return;
            }
            step_cursor(&mut gs.menu_cursor, 8, &nav, &gs.sound);
            match gs.menu_cursor {
                0 => {
                    if nav.confirm {
                        gs.sound.play_ui_confirm();
                        gs.start_battle();
                    }
                }
                1 => {
                    if nav.left {
                        gs.cfg.stage = gs.cfg.stage.prev();
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                    if nav.right || nav.confirm {
                        gs.cfg.stage = gs.cfg.stage.next();
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                2 => {
                    if nav.left && gs.cfg.num_ai > 1 {
                        gs.cfg.num_ai -= 1;
                        gs.sound.play_ui_move();
                    }
                    if nav.right && gs.cfg.num_ai < 12 {
                        gs.cfg.num_ai += 1;
                        gs.sound.play_ui_move();
                    }
                }
                3 => {
                    if nav.left {
                        gs.cfg.difficulty = gs.cfg.difficulty.prev();
                        gs.sound.play_ui_move();
                    }
                    if nav.right || nav.confirm {
                        gs.cfg.difficulty = gs.cfg.difficulty.next();
                        gs.sound.play_ui_move();
                    }
                }
                4 => {
                    if nav.left && gs.cfg.size_idx > 0 {
                        gs.cfg.size_idx -= 1;
                        gs.sound.play_ui_move();
                    }
                    if nav.right && gs.cfg.size_idx < 2 {
                        gs.cfg.size_idx += 1;
                        gs.sound.play_ui_move();
                    }
                }
                5 => {
                    if nav.left {
                        gs.cfg.team_mode = gs.cfg.team_mode.prev();
                        gs.sound.play_ui_move();
                    }
                    if nav.right || nav.confirm {
                        gs.cfg.team_mode = gs.cfg.team_mode.next();
                        gs.sound.play_ui_move();
                    }
                }
                6 => {
                    if nav.left || nav.right || nav.confirm {
                        gs.cfg.slowmo_enabled = !gs.cfg.slowmo_enabled;
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                7 => {
                    if nav.confirm {
                        gs.sound.play_ui_back();
                        gs.menu_page = MenuPage::Main;
                        gs.menu_cursor = 1;
                    }
                }
                _ => {}
            }
        }
        MenuPage::Versus => {
            if nav.back {
                gs.sound.play_ui_back();
                gs.menu_page = MenuPage::Main;
                gs.menu_cursor = 2;
                return;
            }
            step_cursor(&mut gs.menu_cursor, 5, &nav, &gs.sound);
            match gs.menu_cursor {
                0 => {
                    if nav.confirm {
                        gs.sound.play_ui_confirm();
                        gs.start_versus();
                    }
                }
                1 => {
                    if nav.left {
                        gs.cfg.stage = gs.cfg.stage.prev();
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                    if nav.right || nav.confirm {
                        gs.cfg.stage = gs.cfg.stage.next();
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                2 => {
                    if nav.left && gs.cfg.size_idx > 0 {
                        gs.cfg.size_idx -= 1;
                        gs.sound.play_ui_move();
                    }
                    if nav.right && gs.cfg.size_idx < 2 {
                        gs.cfg.size_idx += 1;
                        gs.sound.play_ui_move();
                    }
                }
                3 => {
                    if nav.left || nav.right || nav.confirm {
                        gs.cfg.slowmo_enabled = !gs.cfg.slowmo_enabled;
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                4 => {
                    if nav.confirm {
                        gs.sound.play_ui_back();
                        gs.menu_page = MenuPage::Main;
                        gs.menu_cursor = 2;
                    }
                }
                _ => {}
            }
        }
        MenuPage::Coop => {
            if nav.back {
                gs.sound.play_ui_back();
                gs.menu_page = MenuPage::Main;
                gs.menu_cursor = 3;
                return;
            }
            step_cursor(&mut gs.menu_cursor, 7, &nav, &gs.sound);
            match gs.menu_cursor {
                0 => {
                    if nav.confirm {
                        gs.sound.play_ui_confirm();
                        gs.start_coop();
                    }
                }
                1 => {
                    if nav.left {
                        gs.cfg.stage = gs.cfg.stage.prev();
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                    if nav.right || nav.confirm {
                        gs.cfg.stage = gs.cfg.stage.next();
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                2 => {
                    if nav.left && gs.cfg.num_ai > 1 {
                        gs.cfg.num_ai -= 1;
                        gs.sound.play_ui_move();
                    }
                    if nav.right && gs.cfg.num_ai < 12 {
                        gs.cfg.num_ai += 1;
                        gs.sound.play_ui_move();
                    }
                }
                3 => {
                    if nav.left {
                        gs.cfg.difficulty = gs.cfg.difficulty.prev();
                        gs.sound.play_ui_move();
                    }
                    if nav.right || nav.confirm {
                        gs.cfg.difficulty = gs.cfg.difficulty.next();
                        gs.sound.play_ui_move();
                    }
                }
                4 => {
                    if nav.left && gs.cfg.size_idx > 0 {
                        gs.cfg.size_idx -= 1;
                        gs.sound.play_ui_move();
                    }
                    if nav.right && gs.cfg.size_idx < 2 {
                        gs.cfg.size_idx += 1;
                        gs.sound.play_ui_move();
                    }
                }
                5 => {
                    if nav.left || nav.right || nav.confirm {
                        gs.cfg.slowmo_enabled = !gs.cfg.slowmo_enabled;
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                6 => {
                    if nav.confirm {
                        gs.sound.play_ui_back();
                        gs.menu_page = MenuPage::Main;
                        gs.menu_cursor = 3;
                    }
                }
                _ => {}
            }
        }
        MenuPage::Options => {
            let mut cur = gs.menu_cursor;
            let closed = handle_options_input(gs, &mut cur, &nav);
            gs.menu_cursor = cur;
            if closed {
                gs.menu_page = MenuPage::Main;
                gs.menu_cursor = 4;
            }
        }
    }
}

/// Processa navegação compartilhada do painel de OPÇÕES (Menu Principal ou Pausa).
/// Retorna `true` quando o jogador pedir para voltar.
fn handle_options_input(gs: &mut GameState, cursor: &mut usize, nav: &NavInput) -> bool {
    if nav.back {
        gs.sound.play_ui_back();
        return true;
    }
    if nav.tab_switch {
        gs.options_tab = gs.options_tab.toggle();
        *cursor = 0;
        gs.sound.play_ui_move();
        return false;
    }

    match gs.options_tab {
        OptionsTab::Video => {
            step_cursor(cursor, 8, nav, &gs.sound);
            match *cursor {
                0 => {
                    // MODO DE TELA: TELA CHEIA <-> JANELA
                    if nav.left || nav.right || nav.confirm {
                        gs.video.display_mode = gs.video.display_mode.toggle();
                        gs.display_dirty = true;
                        gs.settings_dirty = true;
                        gs.sound.play_ui_confirm();
                    }
                }
                1 => {
                    // RESOLUÇÃO DA JANELA
                    if nav.left {
                        gs.video.window_res = gs.video.window_res.prev();
                        if gs.video.display_mode == DisplayMode::Windowed {
                            gs.display_dirty = true;
                        }
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                    if nav.right || nav.confirm {
                        gs.video.window_res = gs.video.window_res.next();
                        if gs.video.display_mode == DisplayMode::Windowed {
                            gs.display_dirty = true;
                        }
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                2 => {
                    // VSYNC
                    if nav.left || nav.right || nav.confirm {
                        gs.video.vsync = !gs.video.vsync;
                        gs.vsync_dirty = true;
                        gs.settings_dirty = true;
                        gs.sound.play_ui_confirm();
                    }
                }
                3 => {
                    // ESTILO VISUAL
                    if nav.left || nav.right || nav.confirm {
                        gs.cfg.visual_style = gs.cfg.visual_style.cycle(nav.left);
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                4 => {
                    // MOTION BLUR
                    if nav.left {
                        gs.cfg.motion_blur = gs.cfg.motion_blur.prev();
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                    if nav.right || nav.confirm {
                        gs.cfg.motion_blur = gs.cfg.motion_blur.next();
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                5 => {
                    // MOSTRAR FPS
                    if nav.left || nav.right || nav.confirm {
                        gs.video.show_fps = !gs.video.show_fps;
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                6 => {
                    // RESTAURAR PADRÕES (Tela Cheia + VSync ON!)
                    if nav.confirm {
                        gs.video = VideoSettings::default();
                        gs.cfg.visual_style = video::VisualStyle::Stack;
                        gs.cfg.motion_blur = game::MotionBlurMode::default();
                        gs.display_dirty = true;
                        gs.vsync_dirty = true;
                        gs.settings_dirty = true;
                        gs.sound.play_ui_confirm();
                    }
                }
                7 => {
                    if nav.confirm {
                        gs.sound.play_ui_back();
                        return true;
                    }
                }
                _ => {}
            }
        }
        OptionsTab::Controls => {
            step_cursor(cursor, 5, nav, &gs.sound);
            match *cursor {
                0 => {
                    // BOTÕES XBOX / PLAYSTATION
                    if nav.left || nav.right || nav.confirm {
                        gs.controller_style = gs.controller_style.toggle();
                        gs.controller_style_locked = true;
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                1 => {
                    // SLOW MOTION
                    if nav.left || nav.right || nav.confirm {
                        gs.cfg.slowmo_enabled = !gs.cfg.slowmo_enabled;
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                2 => {
                    // EFEITOS SONOROS
                    if nav.left || nav.right || nav.confirm {
                        gs.sound.enabled = !gs.sound.enabled;
                        gs.sound.play_ui_move();
                    }
                }
                3 => {
                    // IDIOMA
                    if nav.left {
                        i18n::set_lang(i18n::lang().prev());
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                    if nav.right || nav.confirm {
                        i18n::set_lang(i18n::lang().next());
                        gs.settings_dirty = true;
                        gs.sound.play_ui_move();
                    }
                }
                4 => {
                    if nav.confirm {
                        gs.sound.play_ui_back();
                        return true;
                    }
                }
                _ => {}
            }
        }
    }
    false
}

fn handle_playing_input(gs: &mut GameState, gp1: &GamepadSnapshot, gp2: &GamepadSnapshot) {
    // Fim de partida (Vitória / Derrota / P1 ou P2 Venceu)
    if gs.outcome != MatchOutcome::Ongoing {
        if is_key_pressed(KeyCode::Escape) || gp1.back_pressed {
            gs.sound.play_ui_back();
            gs.return_to_menu();
            gs.menu_page = MenuPage::Main;
            gs.paused = false;
            return;
        }
        if is_key_pressed(KeyCode::R) {
            gs.spawn_match(true);
            return;
        }
        if is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Enter)
            || gp1.confirm_pressed
            || gp1.pause_pressed
        {
            gs.sound.play_ui_confirm();
            gs.advance_after_outcome();
        }
        return;
    }

    // Menu de Pausa interativo (com acesso direto às Opções de Vídeo!)
    if gs.paused {
        let nav = read_nav(gp1);
        match gs.pause_page {
            PausePage::Root => {
                if nav.back || gp1.pause_pressed || is_key_pressed(KeyCode::P) {
                    gs.sound.play_ui_back();
                    gs.paused = false;
                    return;
                }
                step_cursor(&mut gs.pause_cursor, 5, &nav, &gs.sound);
                if nav.confirm {
                    match gs.pause_cursor {
                        0 => {
                            gs.sound.play_ui_confirm();
                            gs.paused = false;
                        }
                        1 => {
                            gs.sound.play_ui_confirm();
                            gs.spawn_match(true);
                        }
                        2 => {
                            gs.sound.play_ui_confirm();
                            gs.pause_page = PausePage::Options;
                            gs.options_tab = OptionsTab::Video;
                            gs.pause_cursor = 0;
                        }
                        3 => {
                            gs.sound.play_ui_back();
                            gs.paused = false;
                            gs.return_to_menu();
                            gs.menu_page = MenuPage::Main;
                            gs.menu_cursor = 0;
                        }
                        4 => {
                            gs.sound.play_ui_back();
                            gs.quit_requested = true;
                        }
                        _ => {}
                    }
                }
            }
            PausePage::Options => {
                let mut cur = gs.pause_cursor;
                let closed = handle_options_input(gs, &mut cur, &nav);
                gs.pause_cursor = cur;
                if closed {
                    gs.pause_page = PausePage::Root;
                    gs.pause_cursor = 2;
                }
            }
        }
        return;
    }

    // Abre menu de pausa durante a luta (`ESC`, `P`, `Start`, `B` no controle)
    if is_key_pressed(KeyCode::Escape)
        || is_key_pressed(KeyCode::P)
        || gp1.pause_pressed
        || gp2.pause_pressed
        || gp1.back_pressed
    {
        if gs.replay_mode {
            gs.commit_replay_to_live();
        } else {
            gs.sound.play_ui_move();
            gs.paused = true;
            gs.pause_page = PausePage::Root;
            gs.pause_cursor = 0;
        }
        return;
    }

    if is_key_pressed(KeyCode::R) {
        gs.spawn_match(true);
        return;
    }

    if gs.replay_mode
        && (is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Enter)
            || gp1.confirm_pressed)
    {
        gs.commit_replay_to_live();
        return;
    }


}

/// Entradas de movimento por modo de jogo.
/// - Em 1 Jogador (Campanha / Batalha): P1 usa Controle 1 + WASD + Setas.
/// - Em 2 Jogadores (Contra / Cooperativo): P1 usa Controle 1 + WASD; P2 usa Controle 2 + Setas.
/// - Mouse 100% desativado no combate!
fn collect_players_impulse(
    gs: &GameState,
    gp1: &GamepadSnapshot,
    gp2: &GamepadSnapshot,
) -> (Vec3, Vec3) {
    if gs.screen != AppScreen::Playing || gs.paused || gs.puppets.is_empty() {
        return (Vec3::ZERO, Vec3::ZERO);
    }

    let two_players = gs.active_num_players >= 2;

    let mut p1x = -gp1.move_x;
    let mut p1y = -gp1.move_y;
    if is_key_down(KeyCode::A) || (!two_players && is_key_down(KeyCode::Left)) {
        p1x += 1.0;
    }
    if is_key_down(KeyCode::D) || (!two_players && is_key_down(KeyCode::Right)) {
        p1x -= 1.0;
    }
    if is_key_down(KeyCode::W) || (!two_players && is_key_down(KeyCode::Up)) {
        p1y -= 1.0;
    }
    if is_key_down(KeyCode::S) || (!two_players && is_key_down(KeyCode::Down)) {
        p1y += 1.0;
    }
    let p1 = Vec3::new(p1x.clamp(-1.0, 1.0), p1y.clamp(-1.0, 1.0), 0.0);

    let p2 = if two_players {
        let mut p2x = -gp2.move_x;
        let mut p2y = -gp2.move_y;
        if is_key_down(KeyCode::Left) {
            p2x += 1.0;
        }
        if is_key_down(KeyCode::Right) {
            p2x -= 1.0;
        }
        if is_key_down(KeyCode::Up) {
            p2y -= 1.0;
        }
        if is_key_down(KeyCode::Down) {
            p2y += 1.0;
        }
        Vec3::new(p2x.clamp(-1.0, 1.0), p2y.clamp(-1.0, 1.0), 0.0)
    } else {
        Vec3::ZERO
    };

    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use physics::{clamp_node_to_arena, verlet_step, NodeKind, PhysNode};
    use puppet::{collide_puppets_directional, Puppet};

    #[test]
    fn test_verlet_step() {
        let curr = Vec3::new(10.0, 20.0, 0.0);
        let prev = Vec3::new(9.0, 18.0, 0.0);
        let (next, new_prev) = verlet_step(curr, prev, 1.0);
        assert!((next.x - 10.995).abs() < 1e-5);
        assert!((next.y - 21.97).abs() < 1e-5);
        assert!((next.x - new_prev.x - 0.995).abs() < 1e-5);
        assert!((next.y - new_prev.y - 1.97).abs() < 1e-5);
    }

    #[test]
    fn test_arena_clamp_bounce() {
        let mut node = PhysNode::new(Vec3::new(-95.0, 10.0, 0.0), 3.5, [1.0; 4], NodeKind::Head);
        node.prev = Vec3::new(-93.0, 10.0, 0.0);
        clamp_node_to_arena(&mut node);
        assert!((node.pos.x - (ARENA_MIN_X + 3.5)).abs() < 1e-5);
        let new_vx = node.pos.x - node.prev.x;
        assert!((new_vx - 1.4).abs() < 1e-5);
    }

    #[test]
    fn test_puppet_topology() {
        let p = Puppet::spawn(Vec3::ZERO, 3.5, [0.0, 0.4, 1.0, 1.0], [1.0; 4], 0, 1, false, false);
        assert_eq!(p.nodes.len(), 17);
        assert_eq!(p.bones.len(), 16);
        assert_eq!(p.constraints.len(), 16 + (17 * 16) / 2);
        assert_eq!(p.nodes[0].kind, NodeKind::Head);
        assert_eq!(p.nodes[7].kind, NodeKind::Limb);
        assert_eq!(p.nodes[10].kind, NodeKind::Limb);
        assert_eq!(p.nodes[13].kind, NodeKind::Limb);
        assert_eq!(p.nodes[16].kind, NodeKind::Limb);
    }

    #[test]
    fn test_headshot_damage_and_ko_threshold() {
        let mut a = Puppet::spawn(Vec3::ZERO, 3.5, [0.0, 0.4, 1.0, 1.0], [1.0; 4], 0, 1, false, false);
        let mut b = Puppet::spawn(Vec3::ZERO, 3.5, [1.0, 0.4, 0.0, 1.0], [1.0; 4], 1, 1, false, false);
        a.nodes[13].pos = b.nodes[0].pos.add(Vec3::new(1.0, 0.0, 0.0));
        a.update_aabb();
        b.update_aabb();
        collide_puppets_directional(&mut a, &mut b, true, 1.0, true);
        assert!(b.nodes[0].damage >= DAMAGE_HEAD);
        assert_eq!(b.nodes[0].hit_cooldown, COOLDOWN_HEAD);
        assert!(a.dealt_hit && b.took_hit);
    }

    #[test]
    fn test_weapon_vel_sq_threshold() {
        let mut a = Puppet::spawn(Vec3::ZERO, 3.5, [0.0, 0.4, 1.0, 1.0], [1.0; 4], 0, 1, false, false);
        let mut b = Puppet::spawn(Vec3::ZERO, 3.5, [1.0, 0.4, 0.0, 1.0], [1.0; 4], 1, 1, false, false);
        a.equip_weapon(WeaponKind::Sword, true);
        let w = &mut a.weapons[0];
        let tip = w.points.len() - 1;
        w.points[tip].pos = b.nodes[0].pos.add(Vec3::new(0.5, 0.0, 0.0));
        w.points[tip].prev = w.points[tip].pos.sub(Vec3::new(4.0, 0.0, 0.0));
        let hit = w.collide_fighter(&mut b.nodes, b.damage_mult, false, false);
        assert!(hit);
        assert_eq!(b.nodes[0].damage, DAMAGE_HEAD);
    }

    #[test]
    fn campaign_progress_survives_all_twenty_stages() {
        let mut gs = GameState::new();
        gs.sound.enabled = false;
        gs.start_campaign_mission(1);
        for m in 1..=20 {
            assert_eq!(gs.cfg.mission,m);
            assert_eq!(gs.cfg.stage,stages::StageTheme::for_mission(m));
            gs.elapsed_secs = INTRO_GRACE_SECS + 1.;
            for enemy in gs.puppets.iter_mut().skip(gs.active_num_players) {
                enemy.nodes[0].damage = KO_DAMAGE_THRESHOLD;
            }
            gs.fixed_tick(Vec3::ZERO, false, false);
            assert_eq!(gs.outcome,MatchOutcome::Victory);
            assert_eq!(gs.cfg.campaign_clears,(1<<m)-1);
            gs.advance_after_outcome();
        }
        assert_eq!(gs.screen,AppScreen::Menu);
        let mut restored=GameState::new();
        restored.apply_persisted_settings(&gs.to_persisted_settings());
        assert_eq!(restored.cfg.campaign_clears.count_ones(),20);
        assert_eq!(restored.cfg.mission, 1);
        restored.resume_campaign();
        assert_eq!(restored.cfg.mission, 1);
    }

    #[test]
    fn campaign_menu_ignores_horizontal_input_and_resumes_only_the_checkpoint() {
        for start_pressed in [false, true] {
            let mut gs = GameState::new();
            gs.sound.enabled = false;
            gs.apply_persisted_settings(&PersistedSettings {
                campaign_resume: 5,
                campaign_clears: 0b1111,
                ..Default::default()
            });
            for right in [true, true, false, false] {
                let nav = NavInput { left: !right, right, ..Default::default() };
                handle_menu_input(&mut gs, nav, false);
                assert_eq!(gs.screen, AppScreen::Menu);
                assert_eq!(gs.menu_cursor, 0);
                assert_eq!((gs.cfg.mission, gs.cfg.campaign_resume), (5, 5));
                assert!(!gs.can_change_stage());
            }
            let confirm = NavInput { confirm: !start_pressed, ..Default::default() };
            handle_menu_input(&mut gs, confirm, start_pressed);
            assert_eq!(gs.screen, AppScreen::Playing);
            assert_eq!(gs.cfg.mode, game::GameMode::Campaign);
            assert_eq!(gs.cfg.mission, 5);
            assert_eq!(gs.cfg.stage, stages::StageTheme::for_mission(5));
            assert!(!gs.can_change_stage());
        }
    }

    #[test]
    fn campaign_checkpoint_respects_clears_and_locks_stage() {
        let mut gs = GameState::new();
        gs.sound.enabled = false;
        let mut save = PersistedSettings::default();
        save.campaign_resume = 20;
        save.campaign_clears = 0b1111;
        gs.apply_persisted_settings(&save);
        assert_eq!(gs.cfg.campaign_resume, 5);
        assert_eq!(gs.visible_stage(), stages::StageTheme::AutumnLake);
        assert!(!gs.can_change_stage());
        gs.resume_campaign();
        assert_eq!(gs.cfg.mission, 5);
        assert!(!gs.can_change_stage());
        gs.elapsed_secs = INTRO_GRACE_SECS + 1.;
        for enemy in gs.puppets.iter_mut().skip(gs.active_num_players) {
            enemy.nodes[0].damage = KO_DAMAGE_THRESHOLD;
        }
        gs.fixed_tick(Vec3::ZERO, false, false);
        assert_eq!(gs.outcome, MatchOutcome::Victory);
        gs.return_to_menu();
        gs.resume_campaign();
        assert_eq!(gs.cfg.mission, 6);
        gs.return_to_menu();
        gs.menu_page = MenuPage::Battle;
        assert!(gs.can_change_stage());
        gs.start_versus();
        assert!(gs.can_change_stage());
    }

    #[test]
    fn test_campaign_stage_progression() {
        assert_eq!(stages::StageTheme::for_mission(1), stages::StageTheme::SanctuaryIsle);
        assert_eq!(stages::StageTheme::for_mission(7), stages::StageTheme::AutumnLake);
        assert_eq!(stages::StageTheme::for_mission(10), stages::StageTheme::EmeraldFalls);
        assert_eq!(stages::StageTheme::for_mission(13), stages::StageTheme::MoonlitDojo);
        assert_eq!(stages::StageTheme::for_mission(20), stages::StageTheme::CrimsonAbyss);
    }

    #[test]
    fn test_slowmo_triggers_immediately_with_hitstop_and_slows_physics() {
        let mut gs = GameState::new();
        gs.start_campaign_mission(1);
        gs.elapsed_secs = INTRO_GRACE_SECS + 1.0;

        let torso_pos = gs.puppets[1].nodes[2].pos;
        gs.puppets[0].nodes[13].pos = torso_pos.add(Vec3::new(-0.5, 0.0, 0.0));
        gs.puppets[0].nodes[13].prev = gs.puppets[0].nodes[13].pos;
        let pre_hit_pos = gs.puppets[1].nodes[2].pos;

        gs.fixed_tick(Vec3::ZERO, false, false);
        assert_eq!(gs.hitstop_ticks, HITSTOP_TICKS);
        assert_eq!(gs.puppets[1].nodes[2].hit_cooldown, COOLDOWN_BODY);
        assert_eq!(gs.puppets[1].nodes[2].pos, pre_hit_pos);
        assert!(gs.puppets[1].nodes[2].render_color[0] > 0.98);
        assert!(gs.puppets[1].nodes[2].render_color[1] < 0.15);

        for _ in 0..(HITSTOP_TICKS + 6) {
            gs.fixed_tick(Vec3::ZERO, false, false);
        }
        assert!(
            (gs.time_scale - SLOWMO_MIN_SCALE).abs() < 1e-4,
            "Esperado time_scale=0.1 em slow-mo, obteve {}",
            gs.time_scale
        );
        assert!(gs.blur_scale <= 0.15);
    }

    #[test]
    fn test_headshot_consequences_stun_limp_block_control_and_spin_stars() {
        let mut gs = GameState::new();
        gs.start_campaign_mission(1);
        gs.elapsed_secs = INTRO_GRACE_SECS + 1.0;

        let enemy_head = gs.puppets[1].nodes[0].pos;
        gs.puppets[0].nodes[13].pos = enemy_head.add(Vec3::new(-0.5, 0.0, 0.0));
        let spin_before = gs.puppets[1].spin_phase;

        gs.fixed_tick(Vec3::ZERO, false, false);

        assert!(gs.puppets[1].nodes[0].damage >= DAMAGE_HEAD);
        assert_eq!(gs.puppets[1].nodes[0].hit_cooldown, COOLDOWN_HEAD);
        assert!(gs.puppets[1].is_head_stunned());
        assert!(gs.puppets[1].spin_phase > spin_before);

        gs.puppets[1].pending_impulse = Vec3::ZERO;
        gs.puppets[1].apply_control(Vec3::new(-1.0, -1.0, 0.0));
        assert_eq!(gs.puppets[1].pending_impulse, Vec3::ZERO);

        assert!(gs.puppets[1].nodes[0].render_color[0] > 0.98);
        assert!(gs.puppets[1].nodes[0].render_color[1] < 0.15);
        assert!(gs.puppets[1].nodes[4].hit_cooldown == 0);
        assert!((gs.puppets[1].nodes[4].render_color[1] - 0.4).abs() < 0.02);
    }

    #[test]
    fn test_localized_red_hit_color_only_on_struck_node() {
        let mut p = Puppet::spawn(Vec3::ZERO, 3.5, [0.0, 0.4, 1.0, 1.0], [1.0; 4], 0, 1, false, false);
        p.nodes[12].hit_cooldown = COOLDOWN_BODY;
        p.post_collision_update();

        assert!((p.nodes[12].render_color[0] - 1.0).abs() < 1e-4);
        assert!((p.nodes[12].render_color[1] - 0.1).abs() < 1e-4);
        assert!((p.nodes[12].render_color[2] - 0.1).abs() < 1e-4);

        assert!((p.nodes[0].render_color[0] - 0.0).abs() < 1e-4);
        assert!((p.nodes[0].render_color[2] - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_shadow_ninja_moves_10x_faster_in_slowmo() {
        let mut normal = Puppet::spawn(Vec3::ZERO, 3.5, [0.0, 0.4, 1.0, 1.0], [1.0; 4], 0, 1, false, false);
        let mut shadow = Puppet::spawn(Vec3::ZERO, 3.5, [0.06, 0.06, 0.08, 1.0], [1.0; 4], 0, 1, true, false);
        normal.apply_control(Vec3::new(-1.0, 0.0, 0.0));
        shadow.apply_control(Vec3::new(-1.0, 0.0, 0.0));

        let slow_dt = SLOWMO_MIN_SCALE * PHYSICS_STEP_DT;
        normal.step_physics(slow_dt);
        shadow.step_physics(slow_dt);

        let dx_normal = normal.nodes[0].pos.x;
        let dx_shadow = shadow.nodes[0].pos.x;
        assert!(
            dx_shadow > dx_normal * 5.0,
            "Shadow deve mover ~10x mais rápido em slowmo (normal={dx_normal}, shadow={dx_shadow})"
        );
    }

    #[test]
    fn test_default_video_starts_fullscreen_with_vsync() {
        let v = VideoSettings::default();
        assert_eq!(v.display_mode, DisplayMode::Fullscreen);
        assert!(v.vsync);
        let ps = PersistedSettings::default();
        assert_eq!(ps.video.display_mode, DisplayMode::Fullscreen);
        assert!(ps.video.vsync);
    }

    #[test]
    fn test_versus_and_coop_modes_spawn_two_players() {
        let mut gs = GameState::new();
        gs.start_versus();
        assert_eq!(gs.active_num_players, 2);
        assert_eq!(gs.puppets.len(), 2);
        assert_ne!(gs.puppets[0].team, gs.puppets[1].team);

        gs.cfg.num_ai = 3;
        gs.start_coop();
        assert_eq!(gs.active_num_players, 2);
        assert_eq!(gs.puppets.len(), 5);
        assert_eq!(gs.puppets[0].team, gs.puppets[1].team);
        assert_ne!(gs.puppets[0].team, gs.puppets[2].team);
    }

    #[test]
    fn test_bo_staff_physics_and_combat_hit() {
        let mut a = Puppet::spawn(Vec3::new(-20.0, 0.0, 0.0), 3.5, [0.0, 0.4, 1.0, 1.0], [1.0; 4], 0, 1, false, false);
        let mut b = Puppet::spawn(Vec3::new(20.0, 0.0, 0.0), 3.5, [1.0, 0.4, 0.0, 1.0], [1.0; 4], 1, 1, false, false);
        a.equip_weapon(WeaponKind::Staff, true);
        assert_eq!(a.weapons.len(), 1);
        assert_eq!(a.weapons[0].kind, WeaponKind::Staff);
        assert_eq!(a.weapons[0].points.len(), 7);
        assert!(a.weapons[0].angular_stiff);

        for _ in 0..20 {
            a.apply_control(Vec3::new(-0.3, -0.1, 0.0));
            a.step_physics(PHYSICS_STEP_DT);
        }
        for pt in &a.weapons[0].points {
            assert!(pt.pos.x.is_finite() && pt.pos.y.is_finite());
        }

        let tip = a.weapons[0].points.len() - 1;
        a.weapons[0].points[tip].pos = b.nodes[0].pos.add(Vec3::new(0.4, 0.0, 0.0));
        a.weapons[0].points[tip].prev = a.weapons[0].points[tip].pos.sub(Vec3::new(4.2, 0.0, 0.0));
        let hit = a.weapons[0].collide_fighter(&mut b.nodes, b.damage_mult, false, false);
        assert!(hit);
        assert_eq!(b.nodes[0].damage, DAMAGE_HEAD);
    }

    #[test]
    fn test_dual_bandana_scarves_follow_head_without_nan() {
        let mut p = Puppet::spawn(Vec3::new(-15.0, 0.0, 0.0), 3.5, [0.0, 0.4, 1.0, 1.0], [0.2, 0.8, 1.0, 1.0], 0, 1, false, false);
        assert_eq!(p.scarf_a_pts.len(), 6);
        assert_eq!(p.scarf_b_pts.len(), 5);
        for _ in 0..35 {
            p.apply_control(Vec3::new(-0.5, -0.2, 0.0));
            p.step_physics(PHYSICS_STEP_DT);
        }
        let head = p.nodes[0].pos;
        for pt in p.scarf_a_pts.iter().chain(p.scarf_b_pts.iter()) {
            assert!(pt.x.is_finite() && pt.y.is_finite());
            assert!(pt.sub(head).len() < 40.0);
        }
    }

    /// Correção anti-travamento: logo depois de levar um golpe, novos contatos do mesmo choque não
    /// causam dano, combo nem congelamento; passada a janela, o golpe volta a contar normalmente.
    #[test]
    fn test_anti_stuck_grace_window_turns_sweep_into_one_hit() {
        if !ANTI_STUCK_CONTACTS {
            return;
        }
        let mut a = Puppet::spawn(Vec3::ZERO, 3.5, [0.0, 0.4, 1.0, 1.0], [1.0; 4], 0, 1, false, false);
        // vítima longe: só o punho de `a` encosta nela
        let mut b = Puppet::spawn(Vec3::new(40.0, 0.0, 0.0), 3.5, [1.0, 0.4, 0.0, 1.0], [1.0; 4], 1, 1, false, false);
        let hand = a.arm_r_start + ARM_NODES - 1;
        let touch = |a: &mut Puppet, b: &mut Puppet, node: usize| {
            a.dealt_hit = false;
            b.took_hit = false;
            a.nodes[hand].pos = b.nodes[node].pos.add(Vec3::new(0.5, 0.0, 0.0));
            a.update_aabb();
            b.update_aabb();
            collide_puppets_directional(a, b, true, 1.0, true);
        };

        // 1º contato: golpe normal, abre a janela de graça na vítima
        touch(&mut a, &mut b, 2);
        assert_eq!(b.nodes[2].damage, DAMAGE_BODY);
        assert!(a.dealt_hit && b.took_hit);
        b.post_collision_update();
        assert_eq!(b.hit_grace, HIT_GRACE_TICKS);

        // o braço desliza para outro ponto do tronco ainda dentro da janela: só empurra
        touch(&mut a, &mut b, 3);
        assert_eq!(b.nodes[3].damage, 0);
        assert_eq!(b.nodes[3].hit_cooldown, 0);
        assert!(!a.dealt_hit && !b.took_hit);

        // passada a janela, um novo golpe volta a contar
        b.hit_grace = 0;
        touch(&mut a, &mut b, 3);
        assert_eq!(b.nodes[3].damage, DAMAGE_BODY);
        assert!(a.dealt_hit && b.took_hit);
    }

    /// Mede o "braço do gigante preso no corpo" (fase 10, THE GIANT): quantos ticks o punho do
    /// gigante fica colado no jogador, o combo máximo que ele acumula e o dano causado.
    /// `cargo test --release stuck_arm -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn stuck_arm_experiment() {
        let mut gs = GameState::new();
        gs.start_campaign_mission(10);
        gs.elapsed_secs = INTRO_GRACE_SECS + 1.0;
        let giant = 1;
        let hand = gs.puppets[giant].arm_r_start + ARM_NODES - 1;
        // Gigante encostado no jogador com o antebraço atravessando o tronco (como na imagem do bug),
        // e o jogador tonto (cabeça atingida → corpo mole, não consegue revidar)
        let shift = gs.puppets[0].nodes[0].pos.x + 9.0 - gs.puppets[giant].nodes[0].pos.x;
        for n in gs.puppets[giant].nodes.iter_mut() {
            n.pos.x += shift;
            n.prev.x += shift;
        }
        for k in 0..ARM_NODES {
            let idx = gs.puppets[giant].arm_r_start + k;
            let target = gs.puppets[0].nodes[1 + k].pos.add(Vec3::new(-1.0 + k as f32, 0.0, 0.0));
            gs.puppets[giant].nodes[idx].pos = target;
            gs.puppets[giant].nodes[idx].prev = target;
        }
        gs.puppets[0].nodes[0].hit_cooldown = COOLDOWN_HEAD;
        let dmg0: i32 = gs.puppets[0].nodes.iter().map(|n| n.damage).sum();
        let (mut glued, mut longest, mut run, mut max_combo) = (0, 0, 0, 0);
        let (mut hits, mut frozen) = (0, 0);
        for _ in 0..840 {
            // jogador tonto, sem controle (a cabeça atingida bloqueia o comando)
            let before: Vec<i32> = gs.puppets[0].nodes.iter().map(|n| n.damage).collect();
            gs.fixed_tick(Vec3::ZERO, false, false);
            hits += gs.puppets[0].nodes.iter().zip(&before).filter(|(n, b)| n.damage > **b).count();
            if gs.hitstop_ticks > 0 {
                frozen += 1;
            }
            let hp = gs.puppets[giant].nodes[hand].pos;
            let hr = gs.puppets[giant].nodes[hand].radius;
            let touching = gs.puppets[0]
                .nodes
                .iter()
                .any(|n| n.pos.sub(hp).len() < (n.radius + hr) * COLLISION_RADIUS_SCALE);
            if touching {
                glued += 1;
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
            max_combo = max_combo.max(gs.puppets[giant].combo);
        }
        let dmg1: i32 = gs.puppets[0].nodes.iter().map(|n| n.damage).sum();
        println!(
            "ticks colados: {glued}/840 (maior sequência {longest}), golpes no jogador: {hits}, ticks congelados (hitstop): {frozen}, combo máx do gigante: {max_combo}, dano no jogador: {}",
            dmg1 - dmg0
        );
    }

    /// Lutas simuladas de 30 s contra o gigante (fase 10): mede a maior sequência de ticks com algum
    /// membro do gigante encostado no jogador, o maior combo do gigante e quantos golpes seguidos o
    /// jogador levou sem conseguir revidar. `cargo test --release stuck_fights -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn stuck_fights_experiment() {
        let (mut worst_run, mut worst_combo, mut worst_streak) = (0, 0, 0);
        let (mut tot_frozen, mut worst_burst, mut tot_bursts3) = (0, 0, 0);
        for trial in 0..24 {
            let mut gs = GameState::new();
            gs.start_campaign_mission(10);
            gs.elapsed_secs = INTRO_GRACE_SECS + 1.0;
            let (mut run, mut longest, mut max_combo, mut streak, mut max_streak) = (0, 0, 0, 0, 0);
            let mut hit_ticks: std::collections::VecDeque<i32> = std::collections::VecDeque::new();
            let (mut frozen, mut burst, mut in_burst) = (0, 0, false);
            for tick in 0..2100 {
                if gs.puppets.len() < 2 || gs.outcome != MatchOutcome::Ongoing {
                    break;
                }
                let giant = &gs.puppets[1];
                let dx = giant.nodes[0].pos.x - gs.puppets[0].nodes[0].pos.x;
                // jogador avança e balança o corpo para cima/baixo (padrão varia por luta)
                let wobble = ((tick as f32) * (0.05 + trial as f32 * 0.01)).sin();
                let input = Vec3::new(dx.signum() * 0.3, wobble * 0.3, 0.0);
                let before: Vec<i32> = gs.puppets[0].nodes.iter().map(|n| n.damage).collect();
                let giant_before: i32 = gs.puppets[1].nodes.iter().map(|n| n.damage).sum();
                gs.fixed_tick(input, false, false);
                if gs.puppets.len() < 2 {
                    break;
                }
                let got_hit = gs.puppets[0].nodes.iter().zip(&before).any(|(n, b)| n.damage > *b);
                let hit_back = gs.puppets[1].nodes.iter().map(|n| n.damage).sum::<i32>() > giant_before;
                if gs.hitstop_ticks > 0 {
                    frozen += 1;
                }
                // rajada: golpes no jogador dentro de 1 s (70 ticks)
                if got_hit {
                    hit_ticks.push_back(tick);
                }
                while hit_ticks.front().is_some_and(|&t0| tick - t0 > 70) {
                    hit_ticks.pop_front();
                }
                burst = burst.max(hit_ticks.len());
                if hit_ticks.len() >= 3 && !in_burst {
                    tot_bursts3 += 1;
                    in_burst = true;
                } else if hit_ticks.len() < 3 {
                    in_burst = false;
                }
                if hit_back {
                    streak = 0;
                } else if got_hit {
                    streak += 1;
                    max_streak = max_streak.max(streak);
                }
                let touching = gs.puppets[1].nodes.iter().filter(|n| n.kind != NodeKind::Body).any(|g| {
                    gs.puppets[0]
                        .nodes
                        .iter()
                        .any(|n| n.pos.sub(g.pos).len() < (n.radius + g.radius) * COLLISION_RADIUS_SCALE)
                });
                if touching {
                    run += 1;
                    longest = longest.max(run);
                } else {
                    run = 0;
                }
                max_combo = max_combo.max(gs.puppets[1].combo);
            }
            println!("luta {trial:2}: contato colado {longest:4} | combo máx {max_combo:2} | seguidos {max_streak:2} | rajada 1s {burst:2} | congelado {frozen:4}");
            worst_run = worst_run.max(longest);
            worst_combo = worst_combo.max(max_combo);
            worst_streak = worst_streak.max(max_streak);
            tot_frozen += frozen;
            worst_burst = worst_burst.max(burst);
        }
        println!("PIOR CASO: contato colado {worst_run} ticks, combo {worst_combo}, golpes seguidos {worst_streak}");
        println!(
            "TOTAL: rajadas de 3+ golpes em 1 s: {tot_bursts3} | maior rajada: {worst_burst} | ticks congelados: {tot_frozen}"
        );
    }
}
