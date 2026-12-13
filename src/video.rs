//! Configurações e controle nativo de Vídeo no Windows:
//! - Inicia por padrão em **Tela Cheia (`Fullscreen`)** e **VSync ON**
//! - Alternância em tempo real entre `Fullscreen` e `Windowed` (com centralização + resoluções)
//! - Alternância de VSync em tempo real via `wglSwapIntervalEXT` (`opengl32.dll`)
//! - Preferências de vídeo e progresso do jogador.

use crate::i18n::{tr};
use std::path::PathBuf;

use macroquad::miniquad;

use crate::game::MotionBlurMode;
use crate::gamepad::ControllerStyle;
use crate::stages::StageTheme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisualStyle {
    Stack,
    Pixel,
    Classic,
}

impl VisualStyle {
    pub fn cycle(self, backwards: bool) -> Self {
        let styles = [Self::Stack, Self::Pixel, Self::Classic];
        styles[(self as usize + if backwards { 2 } else { 1 }) % styles.len()]
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Stack => tr("SPRITE STACK"),
            Self::Pixel => "PIXEL ART",
            Self::Classic => tr("CLÁSSICO 2007"),
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Stack => "stack",
            Self::Pixel => "pixel",
            Self::Classic => "classic",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayMode {
    Fullscreen,
    Windowed,
}

impl DisplayMode {
    pub fn name(self) -> &'static str {
        match self {
            DisplayMode::Fullscreen => tr("FULLSCREEN"),
            DisplayMode::Windowed => tr("WINDOWED"),
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            DisplayMode::Fullscreen => DisplayMode::Windowed,
            DisplayMode::Windowed => DisplayMode::Fullscreen,
        }
    }

    fn as_cfg_str(self) -> &'static str {
        match self {
            DisplayMode::Fullscreen => "fullscreen",
            DisplayMode::Windowed => "windowed",
        }
    }

    fn from_cfg_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fullscreen" => Some(DisplayMode::Fullscreen),
            "windowed" => Some(DisplayMode::Windowed),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowResolution {
    R1024x576,
    R1280x720,
    R1600x900,
    R1920x1080,
}

impl WindowResolution {
    pub const ALL: [WindowResolution; 4] = [
        WindowResolution::R1024x576,
        WindowResolution::R1280x720,
        WindowResolution::R1600x900,
        WindowResolution::R1920x1080,
    ];

    pub fn dimensions(self) -> (u32, u32) {
        match self {
            WindowResolution::R1024x576 => (1024, 576),
            WindowResolution::R1280x720 => (1280, 720),
            WindowResolution::R1600x900 => (1600, 900),
            WindowResolution::R1920x1080 => (1920, 1080),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            WindowResolution::R1024x576 => "1024x576",
            WindowResolution::R1280x720 => "1280x720",
            WindowResolution::R1600x900 => "1600x900",
            WindowResolution::R1920x1080 => "1920x1080",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&r| r == self).unwrap_or(1);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&r| r == self).unwrap_or(1);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    fn from_cfg_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "1024x576" => Some(WindowResolution::R1024x576),
            "1280x720" => Some(WindowResolution::R1280x720),
            "1600x900" => Some(WindowResolution::R1600x900),
            "1920x1080" => Some(WindowResolution::R1920x1080),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoSettings {
    pub display_mode: DisplayMode,
    pub window_res: WindowResolution,
    pub vsync: bool,
    pub show_fps: bool,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            // Padrão solicitado: o jogo sempre começa em TELA CHEIA + VSync ON!
            display_mode: DisplayMode::Fullscreen,
            window_res: WindowResolution::R1280x720,
            vsync: true,
            show_fps: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersistedSettings {
    pub relic_gap: u8,
    pub campaign_clears: u32,
    pub campaign_resume: u32,
    pub video: VideoSettings,
    pub visual_style: crate::video::VisualStyle,
    pub motion_blur: MotionBlurMode,
    pub slowmo_enabled: bool,
    pub controller_style: ControllerStyle,
    pub stage: StageTheme,
    pub language: crate::i18n::Lang,
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            relic_gap: 0,
            campaign_clears: 0,
            campaign_resume: 1,
            video: VideoSettings::default(),
            visual_style: crate::video::VisualStyle::Stack,
            motion_blur: MotionBlurMode::default(),
            slowmo_enabled: true,
            controller_style: ControllerStyle::Xbox,
            stage: if cfg!(feature="art480") {StageTheme::SanctuaryIsle} else {StageTheme::AutumnLake},
            language: crate::i18n::Lang::Pt,
        }
    }
}

impl PersistedSettings {
    pub fn load() -> Self {
        let settings = Self::default();
        let Some(path) = settings_file_path_read() else {
            return settings;
        };
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return settings;
        };
        Self::parse(&raw)
    }

    fn parse(raw:&str)->Self {
        let mut settings=Self::default();
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            match key {
                "display_mode" => {
                    if let Some(m) = DisplayMode::from_cfg_str(val) {
                        settings.video.display_mode = m;
                    }
                }
                "window_res" => {
                    if let Some(r) = WindowResolution::from_cfg_str(val) {
                        settings.video.window_res = r;
                    }
                }
                "vsync" => {
                    if let Some(b) = parse_bool(val) {
                        settings.video.vsync = b;
                    }
                }
                "show_fps" => {
                    if let Some(b) = parse_bool(val) {
                        settings.video.show_fps = b;
                    }
                }
                "visual_style" => match val {
                    "stack" => settings.visual_style = VisualStyle::Stack,
                    "pixel" => settings.visual_style = VisualStyle::Pixel,
                    "classic" => settings.visual_style = VisualStyle::Classic,
                    _ => {}
                },
                "pixel_style" => {
                    if let Some(b) = parse_bool(val) {
                        // The former "modern" flag now opens the stack. Explicit
                        // visual_style=pixel still selects the previous renderer.
                        settings.visual_style = if b { VisualStyle::Stack } else { VisualStyle::Classic };
                    }
                }
                "language" => {
                    if let Some(l) = crate::i18n::Lang::from_code(val) {
                        settings.language = l;
                    }
                }
                "motion_blur" => match val.to_ascii_lowercase().as_str() {
                    "off" => settings.motion_blur = MotionBlurMode::Off,
                    "simple" | "trails" => settings.motion_blur = MotionBlurMode::Simple,
                    "nicer" | "blur" => settings.motion_blur = MotionBlurMode::Nicer,
                    _ => {}
                },
                "slowmo_enabled" => {
                    if let Some(b) = parse_bool(val) {
                        settings.slowmo_enabled = b;
                    }
                }
                "controller_style" => match val.to_ascii_lowercase().as_str() {
                    "xbox" => settings.controller_style = ControllerStyle::Xbox,
                    "playstation" | "ps" => {
                        settings.controller_style = ControllerStyle::PlayStation
                    }
                    _ => {}
                },
                "campaign_clears" => settings.campaign_clears = val.parse::<u32>().unwrap_or(0) & ((1<<20)-1),
                "campaign_resume" => settings.campaign_resume = val.parse::<u32>().unwrap_or(1).clamp(1,20),
                "relic_gap" => settings.relic_gap = val.parse().unwrap_or(0),
                "stage" => match val.to_ascii_lowercase().as_str() {
                    "sanctuary" => settings.stage = StageTheme::SanctuaryIsle,
                    "autumn" => settings.stage = StageTheme::AutumnLake,
                    "emerald" => settings.stage = StageTheme::EmeraldFalls,
                    "dojo" => settings.stage = StageTheme::MoonlitDojo,
                    "crimson" => settings.stage = StageTheme::CrimsonAbyss,
                    _ => {}
                },
                _ => {}
            }
        }
        settings
    }

    pub fn save(&self) {
        let Some(path) = settings_file_path_write() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(err) = std::fs::write(path,self.encode()) {
            eprintln!("Falha ao salvar o progresso: {err}");
        }
    }

    fn encode(&self)->String {
        let blur_str = match self.motion_blur {
            MotionBlurMode::Off => "off",
            MotionBlurMode::Simple => "simple",
            MotionBlurMode::Nicer => "nicer",
        };
        let pad_str = match self.controller_style {
            ControllerStyle::Xbox => "xbox",
            ControllerStyle::PlayStation => "playstation",
        };
        let stage_str = match self.stage {
            StageTheme::SanctuaryIsle => "sanctuary",
            StageTheme::AutumnLake => "autumn",
            StageTheme::EmeraldFalls => "emerald",
            StageTheme::MoonlitDojo => "dojo",
            StageTheme::CrimsonAbyss => "crimson",
        };
        let content = format!(
            "# PIXEL SHINOBI - User Video & Display Settings\n\
             display_mode={}\n\
             window_res={}\n\
             vsync={}\n\
             show_fps={}\n\
             visual_style={}\n\
             motion_blur={}\n\
             slowmo_enabled={}\n\
             controller_style={}\n\
             stage={}\n\
             campaign_clears={}\n\
             campaign_resume={}\n\
             relic_gap={}\n\
             language={}\n",
            self.video.display_mode.as_cfg_str(),
            self.video.window_res.name(),
            self.video.vsync,
            self.video.show_fps,
            self.visual_style.key(),
            blur_str,
            self.slowmo_enabled,
            pad_str,
            stage_str,
            self.campaign_clears,
            self.campaign_resume,
            self.relic_gap,
            self.language.code(),
        );
        content
    }
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "on" | "yes" => Some(true),
        "false" | "0" | "off" | "no" => Some(false),
        _ => None,
    }
}

fn appdata_settings_path() -> Option<PathBuf> {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.is_empty() {
            let filename = if cfg!(feature="art480") { "review480.cfg" } else { "settings.cfg" };
            return Some(PathBuf::from(appdata).join("PixelShinobi").join(filename));
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(if cfg!(feature="art480") { "review480.cfg" } else { "pixel_shinobi.cfg" })))
}

fn settings_file_path_read() -> Option<PathBuf> {
    if let Some(p) = appdata_settings_path() {
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let local = dir.join("tmnp_settings.cfg");
            if local.exists() {
                return Some(local);
            }
        }
    }
    None
}

fn settings_file_path_write() -> Option<PathBuf> {
    appdata_settings_path()
}

/// Retorna a resolução nativa do monitor primário em pixels físicos.
pub fn monitor_resolution() -> (u32, u32) {
    #[cfg(target_os = "windows")]
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w > 0 && h > 0 {
            return (w as u32, h as u32);
        }
    }
    (1920, 1080)
}

/// Aplica modo de exibição (Fullscreen ou Windowed + tamanho + centralização) em tempo real.
pub fn apply_display_settings(mode: DisplayMode, res: WindowResolution) {
    match mode {
        DisplayMode::Fullscreen => {
            miniquad::window::set_fullscreen(true);
        }
        DisplayMode::Windowed => {
            miniquad::window::set_fullscreen(false);
            let (mon_w, mon_h) = monitor_resolution();
            let (req_w, req_h) = res.dimensions();
            // Garante que a janela caiba confortavelmente dentro da área visível do monitor
            let max_w = mon_w.saturating_sub(40).max(640);
            let max_h = mon_h.saturating_sub(80).max(360);
            let final_w = req_w.min(max_w);
            let final_h = req_h.min(max_h);
            miniquad::window::set_window_size(final_w, final_h);
            let pos_x = mon_w.saturating_sub(final_w) / 2;
            let pos_y = mon_h.saturating_sub(final_h) / 2;
            miniquad::window::set_window_position(pos_x, pos_y);
        }
    }
}

/// Aplica VSync (`wglSwapIntervalEXT(1)` ou `wglSwapIntervalEXT(0)`) em tempo real no contexto OpenGL do Windows!
pub fn apply_vsync(enabled: bool) -> bool {
    #[cfg(target_os = "windows")]
    unsafe {
        let opengl = LoadLibraryA(b"opengl32.dll\0".as_ptr());
        if opengl.is_null() {
            return false;
        }
        let get_proc = GetProcAddress(opengl, b"wglGetProcAddress\0".as_ptr());
        if get_proc.is_null() {
            return false;
        }
        let wgl_get_proc: WglGetProcAddressFn = std::mem::transmute(get_proc);
        let swap_ptr = wgl_get_proc(b"wglSwapIntervalEXT\0".as_ptr());
        if swap_ptr.is_null() {
            return false;
        }
        let wgl_swap_interval: WglSwapIntervalExtFn = std::mem::transmute(swap_ptr);
        let interval = if enabled { 1 } else { 0 };
        return wgl_swap_interval(interval) != 0;
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        false
    }
}

/// Solicita fechamento limpo da janela nativa.
pub fn request_quit() {
    miniquad::window::order_quit();
}

#[cfg(target_os = "windows")]
use std::ffi::c_void;

#[cfg(target_os = "windows")]
const SM_CXSCREEN: i32 = 0;
#[cfg(target_os = "windows")]
const SM_CYSCREEN: i32 = 1;

#[cfg(target_os = "windows")]
type WglGetProcAddressFn = unsafe extern "system" fn(*const u8) -> *mut c_void;
#[cfg(target_os = "windows")]
type WglSwapIntervalExtFn = unsafe extern "system" fn(i32) -> i32;

#[cfg(target_os = "windows")]
#[link(name = "user32")]
extern "system" {
    fn GetSystemMetrics(n_index: i32) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
}

#[cfg(test)]
mod save_tests {
    use super::*;
    #[test]
    fn blur_defaults_to_off_and_respects_explicit_choices() {
        assert_eq!(PersistedSettings::parse("").motion_blur, MotionBlurMode::Off);
        assert_eq!(PersistedSettings::parse("motion_blur=nicer").motion_blur, MotionBlurMode::Nicer);
        assert!(PersistedSettings::default().encode().contains("motion_blur=off"));
    }
    #[test]
    fn progress_is_compatible_with_older_settings(){
        let old=PersistedSettings::parse("language=pt\nvisual_style=stack\n");
        assert_eq!(old.campaign_resume,1);
        assert_eq!(old.campaign_clears,0);
        let mut s=old;
        s.campaign_clears=(1<<19)|3;
        s.campaign_resume=16;
        s.relic_gap=9;
        assert_eq!(PersistedSettings::parse(&s.encode()),s);
    }
}
