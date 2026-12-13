//! Campanha, modos livres, simulação a 70 Hz e replay.

use crate::i18n::{tr, trf};
use crate::ai::{step_ai, Difficulty, SimpleRng};
use crate::audio::SoundBank;
use crate::constants::*;
use crate::gamepad::ControllerStyle;
use crate::physics::Vec3;
use crate::puppet::{collide_puppets_directional, self_collide_if_ko, Puppet};
use crate::stages::StageTheme;
use crate::video::{PersistedSettings, VideoSettings};
use crate::relic::Relics;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppScreen {
    Menu,
    Playing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuPage {
    Main,
    Battle,
    Versus,
    Coop,
    Options,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionsTab {
    Video,
    Controls,
}

impl OptionsTab {
    pub fn toggle(self) -> Self {
        match self {
            OptionsTab::Video => OptionsTab::Controls,
            OptionsTab::Controls => OptionsTab::Video,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PausePage {
    Root,
    Options,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Campaign,
    Battle,
    Versus,
    Coop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamMode {
    NoTeams = 1,
    TeamUp = 2,
    Random = 3,
}

impl TeamMode {
    pub fn name(self) -> &'static str {
        match self {
            TeamMode::NoTeams => tr("TODOS CONTRA TODOS"),
            TeamMode::TeamUp => tr("TIMES (VS IA)"),
            TeamMode::Random => tr("TIMES ALEATÓRIOS"),
        }
    }

    pub fn next(self) -> Self {
        match self {
            TeamMode::NoTeams => TeamMode::TeamUp,
            TeamMode::TeamUp => TeamMode::Random,
            TeamMode::Random => TeamMode::NoTeams,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            TeamMode::NoTeams => TeamMode::Random,
            TeamMode::TeamUp => TeamMode::NoTeams,
            TeamMode::Random => TeamMode::TeamUp,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionBlurMode {
    #[default]
    Off = 0,
    Simple = 1, // 15 rastros discretos
    Nicer = 2,  // Accumulation motion blur
}

impl MotionBlurMode {
    pub fn name(self) -> &'static str {
        match self {
            MotionBlurMode::Off => tr("DESLIGADO"),
            MotionBlurMode::Simple => tr("RASTROS"),
            MotionBlurMode::Nicer => tr("SUAVE (ORIGINAL)"),
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            MotionBlurMode::Off => "OFF",
            MotionBlurMode::Simple => "TRAILS",
            MotionBlurMode::Nicer => "BLUR",
        }
    }

    pub fn next(self) -> Self {
        match self {
            MotionBlurMode::Off => MotionBlurMode::Simple,
            MotionBlurMode::Simple => MotionBlurMode::Nicer,
            MotionBlurMode::Nicer => MotionBlurMode::Off,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            MotionBlurMode::Off => MotionBlurMode::Nicer,
            MotionBlurMode::Simple => MotionBlurMode::Off,
            MotionBlurMode::Nicer => MotionBlurMode::Simple,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HitParticle {
    pub pos: Vec3,
    pub vel: Vec3,
    pub life: f32,
    pub max_life: f32,
    pub event_type: i32, // 1=head/crit, 2=body, 3=clash
}

/// Flash de impacto que se expande até o fim da sua duração.
#[derive(Clone, Copy, Debug)]
pub struct ImpactFlash {
    pub pos: Vec3,
    pub life: f32,       // inicia em 50.0, decresce -1.0 por frame
    pub event_type: i32, // 1 = headshot (vermelho), 2 = body (dourado)
}

#[derive(Clone, Debug)]
pub struct FloatingBanner {
    pub text: String,
    pub pos: Vec3,
    pub life: f32,
    pub color: [f32; 4],
}

#[derive(Clone, Debug)]
pub struct MatchConfig {
    pub mode: GameMode,
    pub mission: u32, // 1..=20
    pub campaign_clears: u32,
    pub campaign_resume: u32,
    pub num_ai: usize,
    pub difficulty: Difficulty,
    pub team_mode: TeamMode,
    pub handicap_damage: bool,
    pub size_idx: usize, // 0=Small(1.5), 1=Medium(2.5), 2=Large(3.5)
    pub slowmo_enabled: bool,
    pub motion_blur: MotionBlurMode,
    pub stage: StageTheme,
    pub visual_style: crate::video::VisualStyle,
}

impl Default for MatchConfig {
    fn default() -> Self {
        Self {
            mode: GameMode::Campaign,
            mission: 1,
            campaign_clears: 0,
            campaign_resume: 1,
            num_ai: 2,
            difficulty: Difficulty::Medium,
            team_mode: TeamMode::TeamUp,
            handicap_damage: true,
            size_idx: 2, // Large (3.5), padrão original
            slowmo_enabled: true,
            motion_blur: MotionBlurMode::default(),
            stage: StageTheme::AutumnLake,
            visual_style: crate::video::VisualStyle::Stack,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchOutcome {
    Ongoing,
    Victory,
    Defeat,
    P1Victory,
    P2Victory,
}

pub struct GameState {
    pub screen: AppScreen,
    pub menu_page: MenuPage,
    pub options_tab: OptionsTab,
    pub menu_cursor: usize,
    pub pause_page: PausePage,
    pub pause_cursor: usize,
    pub cfg: MatchConfig,
    pub video: VideoSettings,
    pub controller_style: ControllerStyle,
    pub controller_style_locked: bool,
    pub fps_smoothed: f32,
    pub quit_requested: bool,
    pub display_dirty: bool,
    pub vsync_dirty: bool,
    pub settings_dirty: bool,

    pub puppets: Vec<Puppet>,
    pub particles: Vec<HitParticle>,
    pub flashes: Vec<ImpactFlash>,
    pub banners: Vec<FloatingBanner>,

    pub elapsed_secs: f32,
    pub paused: bool,
    pub time_scale: f32,                  // this + 1276 (0.1..1.0)
    pub blur_scale: f32,                  // this + 1280 (suaviza motion blur / trails)
    pub trail_count: usize,               // this + 1284 (0..15 rastros na câmera lenta!)
    pub hitstop_ticks: i32,               // 7 ticks a 70 Hz = 100 ms (`Sleep(100)`)
    pub deferred_physics_dt: Option<f32>, // física adiada durante o hitstop de 100ms
    pub screen_shake: f32,

    // Combo announcement
    pub combo_puppet: Option<usize>,
    pub combo_count: i32,
    pub combo_timer: f32,

    // Rewind / Instant Replay (ring buffer de 600 frames)
    pub replay_mode: bool,
    pub replay_offset: usize,

    pub outcome: MatchOutcome,
    pub prev_ko_count: usize,
    pub relics: Relics,
    pub rng: SimpleRng,
    pub sound: SoundBank,

    pub active_num_players: usize,
    pub active_size_idx: usize,
    pub active_head_radius: f32,
    pub active_control_force: f32,
    pub active_difficulty: Difficulty,
    pub active_mission_title: String,
    pub carried_damage: i32,
}

impl GameState {
    pub fn new() -> Self {
        let mut gs = Self {
            screen: AppScreen::Menu,
            menu_page: MenuPage::Main,
            options_tab: OptionsTab::Video,
            menu_cursor: 0,
            pause_page: PausePage::Root,
            pause_cursor: 0,
            cfg: MatchConfig::default(),
            video: VideoSettings::default(),
            controller_style: ControllerStyle::Xbox,
            controller_style_locked: false,
            fps_smoothed: 60.0,
            quit_requested: false,
            display_dirty: false,
            vsync_dirty: false,
            settings_dirty: false,
            puppets: Vec::new(),
            particles: Vec::new(),
            flashes: Vec::new(),
            banners: Vec::new(),
            elapsed_secs: 0.0,
            paused: false,
            time_scale: 1.0,
            blur_scale: 1.0,
            trail_count: 0,
            hitstop_ticks: 0,
            deferred_physics_dt: None,
            screen_shake: 0.0,
            combo_puppet: None,
            combo_count: 0,
            combo_timer: 0.0,
            replay_mode: false,
            replay_offset: 0,
            outcome: MatchOutcome::Ongoing,
            prev_ko_count: 0,
            relics: Relics::new(),
            rng: SimpleRng(0x1337_BEEF),
            sound: SoundBank::new(),
            active_num_players: 1,
            active_size_idx: 2,
            active_head_radius: SIZE_RADII[2],
            active_control_force: CONTROL_FORCE_BY_SIZE[2],
            active_difficulty: Difficulty::Medium,
            active_mission_title: String::from("Level 1"),
            carried_damage: 0,
        };
        gs.spawn_match(false);
        gs
    }

    pub fn apply_persisted_settings(&mut self, s: &PersistedSettings) {
        if (1..=25).contains(&s.relic_gap) { self.relics.remaining = s.relic_gap; }
        self.cfg.campaign_clears = s.campaign_clears;
        // Old builds let players point the save at an arbitrary mission.
        // Preserve earned clears while preventing a skip past the first gap.
        let unlocked = (s.campaign_clears.trailing_ones() + 1).min(20);
        self.cfg.campaign_resume = s.campaign_resume.clamp(1, unlocked);
        self.cfg.mission = self.cfg.campaign_resume;
        self.video = s.video;
        self.cfg.visual_style = s.visual_style;
        crate::i18n::set_lang(s.language);
        self.cfg.motion_blur = s.motion_blur;
        self.cfg.slowmo_enabled = s.slowmo_enabled;
        self.cfg.stage = s.stage;
        self.controller_style = s.controller_style;
    }

    pub fn to_persisted_settings(&self) -> PersistedSettings {
        PersistedSettings {
            relic_gap: self.relics.remaining,
            campaign_clears: self.cfg.campaign_clears,
            campaign_resume: self.cfg.campaign_resume,
            video: self.video,
            visual_style: self.cfg.visual_style,
            motion_blur: self.cfg.motion_blur,
            slowmo_enabled: self.cfg.slowmo_enabled,
            controller_style: self.controller_style,
            stage: self.cfg.stage,
            language: crate::i18n::lang(),
        }
    }

    pub fn can_change_stage(&self) -> bool {
        match self.screen {
            AppScreen::Playing => self.cfg.mode != GameMode::Campaign,
            AppScreen::Menu => matches!(self.menu_page, MenuPage::Battle | MenuPage::Versus | MenuPage::Coop),
        }
    }

    pub fn visible_stage(&self) -> StageTheme {
        if self.screen == AppScreen::Menu && self.menu_page == MenuPage::Main && self.menu_cursor == 0 {
            StageTheme::for_mission(self.cfg.campaign_resume)
        } else {
            self.cfg.stage
        }
    }

    pub fn resume_campaign(&mut self) {
        self.start_campaign_mission(self.cfg.campaign_resume);
    }

    pub fn start_campaign_mission(&mut self, mission: u32) {
        self.cfg.mode = GameMode::Campaign;
        self.cfg.mission = mission.clamp(1, 20);
        self.cfg.campaign_resume = self.cfg.mission;
        self.settings_dirty = true;
        self.carried_damage = 0;
        self.cfg.stage = StageTheme::for_mission(self.cfg.mission);
        self.screen = AppScreen::Playing;
        self.paused = false;
        self.pause_page = PausePage::Root;
        self.pause_cursor = 0;
        self.spawn_match(true);
    }

    pub fn start_battle(&mut self) {
        self.cfg.mode = GameMode::Battle;
        self.screen = AppScreen::Playing;
        self.paused = false;
        self.pause_page = PausePage::Root;
        self.pause_cursor = 0;
        self.spawn_match(true);
    }

    pub fn start_versus(&mut self) {
        self.cfg.mode = GameMode::Versus;
        self.screen = AppScreen::Playing;
        self.paused = false;
        self.pause_page = PausePage::Root;
        self.pause_cursor = 0;
        self.spawn_match(true);
    }

    pub fn start_coop(&mut self) {
        self.cfg.mode = GameMode::Coop;
        self.screen = AppScreen::Playing;
        self.paused = false;
        self.pause_page = PausePage::Root;
        self.pause_cursor = 0;
        self.spawn_match(true);
    }

    pub fn spawn_match(&mut self, reset_grace: bool) {
        self.puppets.clear();
        self.particles.clear();
        self.flashes.clear();
        self.banners.clear();
        self.elapsed_secs = if reset_grace { 0.0 } else { INTRO_GRACE_SECS + 1.0 };
        self.paused = false;
        self.time_scale = 1.0;
        self.blur_scale = 1.0;
        self.trail_count = 0;
        self.hitstop_ticks = 0;
        self.deferred_physics_dt = None;
        self.screen_shake = 0.0;
        self.combo_puppet = None;
        self.combo_count = 0;
        self.combo_timer = 0.0;
        self.replay_mode = false;
        self.replay_offset = 0;
        self.outcome = MatchOutcome::Ongoing;
        self.prev_ko_count = 0;

        let num_players;
        let num_ai;
        let mut diff = self.cfg.difficulty;
        let mut team_mode = self.cfg.team_mode;
        let mut size_idx = self.cfg.size_idx;
        let mut handicap = self.cfg.handicap_damage;
        let mut player_shadow = false;
        let mut ai_shadow = false;
        let mut ai_giant = false;
        let mut ai_boss = false;
        let mut carry_hp = false;
        if self.screen == AppScreen::Playing {
            self.relics.begin(self.cfg.mode, self.cfg.mission);
        } else {
            self.relics.cancel();
        }

        match self.cfg.mode {
            GameMode::Campaign => {
                num_players = 1;
                team_mode = TeamMode::TeamUp;
                size_idx = 2;
                handicap = true;
                let (ai_cnt, d, title) = match self.cfg.mission {
                    1 => (1, Difficulty::Easy, tr("LEVEL 1: FIRST DUEL")),
                    2 => (1, Difficulty::Medium, tr("LEVEL 2: APPRENTICE")),
                    3 => (2, Difficulty::Easy, tr("LEVEL 3: DOUBLE TROUBLE")),
                    4 => (2, Difficulty::Medium, tr("LEVEL 4: TWIN SHADOWS")),
                    5 => (4, Difficulty::Medium, tr("LEVEL 5: DOJO AMBUSH")),
                    6 => (1, Difficulty::Medium, tr("LEVEL 6: IRON FIST")),
                    7 => { carry_hp = true; (1, Difficulty::Medium, tr("LEVEL 7: SURVIVAL I")) }
                    8 => { carry_hp = true; (1, Difficulty::Medium, tr("LEVEL 8: SURVIVAL II")) }
                    9 => { carry_hp = true; (1, Difficulty::Medium, tr("LEVEL 9: SURVIVAL III")) }
                    10 => { ai_giant = true; (1, Difficulty::Medium, tr("LEVEL 10: THE GIANT")) }
                    11 => { ai_giant = true; carry_hp = true; (1, Difficulty::Hard, tr("LEVEL 11: TITAN I")) }
                    12 => { ai_giant = true; carry_hp = true; (1, Difficulty::Hard, tr("LEVEL 12: TITAN II")) }
                    13 => { ai_shadow = true; (1, Difficulty::VeryHard, tr("LEVEL 13: SHADOW MASTER")) }
                    14 => { player_shadow = true; size_idx = 1; (5, Difficulty::Hard, tr("LEVEL 14: SHADOW AWAKENING")) }
                    15 => { player_shadow = true; size_idx = 0; (10, Difficulty::Hard, tr("LEVEL 15: SWARM OF TEN")) }
                    16 => { player_shadow = true; ai_giant = true; size_idx = 1; (5, Difficulty::Hard, tr("LEVEL 16: GIANTS HALL")) }
                    17 => { player_shadow = true; ai_giant = true; size_idx = 0; (10, Difficulty::Hard, tr("LEVEL 17: TITAN HORDE")) }
                    18 => { player_shadow = true; ai_shadow = true; handicap = false; (2, Difficulty::VeryHard, tr("LEVEL 18: TWIN MASTERS")) }
                    19 => { player_shadow = true; ai_shadow = true; handicap = false; (3, Difficulty::VeryHard, tr("LEVEL 19: SHADOW COUNCIL")) }
                    _ => { player_shadow = true; ai_boss = true; handicap = false; (1, Difficulty::VeryHard, tr("LEVEL 20: CRIMSON BOSS")) }
                };
                num_ai = ai_cnt;
                diff = d;
                self.active_mission_title = title.to_string();
            }
            GameMode::Battle => {
                num_players = 1;
                num_ai = self.cfg.num_ai.clamp(1, 12);
                self.active_mission_title = trf("MODO BATALHA ({} IA | {})", &[&num_ai, &diff.name().to_uppercase()]);
            }
            GameMode::Versus => {
                num_players = 2;
                num_ai = 0;
                team_mode = TeamMode::NoTeams;
                handicap = false;
                self.active_mission_title = tr("MODO CONTRA: P1 VS P2").to_string();
            }
            GameMode::Coop => {
                num_players = 2;
                num_ai = self.cfg.num_ai.clamp(1, 12);
                team_mode = TeamMode::TeamUp;
                self.active_mission_title = trf("MODO COOPERATIVO (P1+P2 VS {} IA)", &[&num_ai]);
            }
        }

        self.active_num_players = num_players;
        self.active_size_idx = size_idx.min(2);
        self.active_head_radius = SIZE_RADII[self.active_size_idx];
        self.active_control_force = CONTROL_FORCE_BY_SIZE[self.active_size_idx];
        self.active_difficulty = diff;

        let total = num_players + num_ai;
        let left_x = ARENA_MIN_X + 20.0;
        let right_x = ARENA_MAX_X - 20.0;
        let span_x = right_x - left_x;
        let denom = ((total.saturating_sub(1)).max(1)) as f32;

        let headband_palette: [[f32; 4]; 6] = [
            [0.20, 0.78, 1.00, 1.0],
            [0.98, 0.48, 0.14, 1.0],
            [0.98, 0.78, 0.22, 1.0],
            [0.72, 0.36, 0.96, 1.0],
            [0.28, 0.88, 0.48, 1.0],
            [0.95, 0.26, 0.26, 1.0],
        ];

        let mut teams = Vec::with_capacity(total);
        for i in 0..total {
            let t = match team_mode {
                TeamMode::NoTeams => i,
                TeamMode::TeamUp => if i < num_players { 0 } else { 1 },
                TeamMode::Random => {
                    if i < num_players {
                        0
                    } else if self.rng.next_f32() < 0.5 {
                        1
                    } else {
                        2
                    }
                }
            };
            teams.push(t);
        }
        let max_team = (*teams.iter().max().unwrap_or(&1)).max(1) as f32;

        for i in 0..total {
            let is_human = i < num_players;
            let team = teams[i];
            let spawn_x = if total == 1 {
                0.0
            } else {
                left_x + (i as f32 / denom) * span_x
            };

            let mut dmg_mult = 1;
            if team_mode == TeamMode::TeamUp && handicap {
                let extra = if (diff as i32) >= 2 { 0 } else { 2 };
                if !is_human {
                    dmg_mult = (extra + (total as i32) - (num_players as i32)).clamp(1, MAX_DAMAGE_MULT);
                }
            }

            let mut radius = self.active_head_radius;
            let mut shadow = false;
            let mut boss = false;
            let color: [f32; 4];

            if is_human && player_shadow {
                shadow = true;
                color = [0.06, 0.06, 0.08, 1.0];
            } else if is_human && i == 1 && self.cfg.mode == GameMode::Coop {
                // Jogador 2 no Modo Cooperativo: Ninja Verde Esmeralda para destacar do P1 azul e da IA laranja!
                color = [0.14, 0.80, 0.38, 1.0];
            } else if !is_human && ai_boss {
                boss = true;
                radius *= 2.0;
                color = [0.95, 0.12, 0.12, 1.0];
            } else if !is_human && ai_shadow {
                shadow = true;
                if ai_giant {
                    radius *= 1.5;
                }
                color = [0.06, 0.06, 0.08, 1.0];
            } else {
                if !is_human && ai_giant {
                    radius *= 1.5;
                }
                let t_ratio = (team as f32) / max_team;
                // Azul para P1 e laranja para os adversários.
                color = [t_ratio, 0.4, 1.0 - t_ratio, 1.0];
            }

            let hb_color = if is_human && i == 0 {
                headband_palette[0]
            } else if is_human && i == 1 {
                if self.cfg.mode == GameMode::Coop {
                    headband_palette[4]
                } else {
                    headband_palette[1]
                }
            } else if boss {
                [1.0, 0.85, 0.22, 1.0]
            } else if shadow {
                [0.95, 0.18, 0.28, 1.0]
            } else {
                headband_palette[1 + ((i.saturating_sub(num_players)) % (headband_palette.len() - 1))]
            };

            let mut puppet = Puppet::spawn(
                Vec3::new(spawn_x, 0.0, 0.0),
                radius,
                color,
                hb_color,
                team,
                dmg_mult,
                shadow,
                boss,
            );

            if carry_hp && is_human && i == 0 && self.carried_damage > 0 {
                puppet.nodes[0].damage = self.carried_damage.min(KO_DAMAGE_THRESHOLD - 10);
            }

            self.puppets.push(puppet);
        }
    }

    /// Retoma a luta viva a partir do frame atual do replay.
    pub fn commit_replay_to_live(&mut self) {
        if !self.replay_mode {
            return;
        }
        let off = self.replay_offset;
        self.elapsed_secs = (self.elapsed_secs - off as f32 * SIM_TICK_DT).max(0.);
        self.relics.rewind(off);
        self.particles.retain(|p| p.event_type != 5);
        for p in &mut self.puppets {
            p.restore_from_replay(off);
        }
        self.replay_mode = false;
        self.replay_offset = 0;
        self.hitstop_ticks = 0;
        self.deferred_physics_dt = None;
    }

    /// Executa 1 tick exato da simulação a 70 Hz para 1 jogador (wrapper compatível).
    pub fn fixed_tick(
        &mut self,
        player_impulse: Vec3,
        rewind_held: bool,
        forward_held: bool,
    ) {
        self.fixed_tick_players(player_impulse, Vec3::ZERO, rewind_held, forward_held);
    }

    /// Executa 1 tick exato da simulação a 70 Hz com suporte a P1 e P2!
    pub fn fixed_tick_players(
        &mut self,
        player1_impulse: Vec3,
        player2_impulse: Vec3,
        rewind_held: bool,
        forward_held: bool,
    ) {
        if self.puppets.is_empty() {
            return;
        }

        // Instant Replay (`Q` / `LT` rebobina, `E` / `RT` avança; Space/A retoma daquele instante!)
        if rewind_held {
            if !self.replay_mode {
                self.replay_mode = true;
                self.replay_offset = 0;
                self.time_scale = SLOWMO_MIN_SCALE;
            }
            let max_off = self.puppets[0].replay_len.saturating_sub(1);
            if self.replay_offset < max_off {
                self.replay_offset += 1;
            }
            self.update_trail_counter();
            return;
        }
        if forward_held && self.replay_mode {
            if self.replay_offset > 0 {
                self.replay_offset -= 1;
            }
            if self.replay_offset == 0 {
                self.replay_mode = false;
            }
            self.update_trail_counter();
            return;
        }
        if self.replay_mode {
            if self.replay_offset > 0 {
                self.replay_offset -= 1;
            } else {
                self.replay_mode = false;
            }
            self.update_trail_counter();
            return;
        }

        if self.paused {
            return;
        }

        // O passo físico pendente roda após os 100 ms de pausa de impacto.
        if self.hitstop_ticks > 0 {
            self.hitstop_ticks -= 1;
            self.update_particles_and_banners(SIM_TICK_DT * 0.12);
            if self.hitstop_ticks == 0 {
                if let Some(sim_dt) = self.deferred_physics_dt.take() {
                    self.finish_physics_and_events(sim_dt);
                }
            }
            return;
        }

        self.elapsed_secs += SIM_TICK_DT;
        let combat_active = self.elapsed_secs > INTRO_GRACE_SECS;

        if combat_active {
            self.advance_relic();
        }

        // 1. Controle de P1 e P2 (Gamepad / Teclado — sem mouse! Bloqueado se cabeça stunned)
        if self.screen == AppScreen::Playing {
            if self.active_num_players > 0 && !self.puppets[0].is_ko() {
                self.puppets[0].apply_control(player1_impulse.scale(self.active_control_force));
            }
            if self.active_num_players >= 2 && self.puppets.len() > 1 && !self.puppets[1].is_ko() {
                self.puppets[1].apply_control(player2_impulse.scale(self.active_control_force));
            }
        }

        // 2. IA autônoma — só após 4.0s de contagem regressiva
        let ai_start = if self.screen == AppScreen::Playing {
            self.active_num_players
        } else {
            0
        };
        if combat_active {
            for i in ai_start..self.puppets.len() {
                step_ai(
                    &mut self.puppets,
                    i,
                    self.active_difficulty,
                    self.active_head_radius,
                    self.active_control_force,
                    &mut self.rng,
                );
            }
        }

        // 3. Atualização EXATA de `time_scale`
        let max_cd = self
            .puppets
            .iter()
            .flat_map(|p| p.nodes.iter())
            .map(|n| n.hit_cooldown)
            .max()
            .unwrap_or(0);

        if max_cd > 0 && self.active_num_players <= 2 && self.cfg.slowmo_enabled {
            self.time_scale = (self.time_scale - 0.2).max(SLOWMO_MIN_SCALE);
        } else {
            self.time_scale = (self.time_scale + 0.1).min(1.0);
        }

        // 4. Broadphase AABB
        for p in &mut self.puppets {
            p.update_aabb();
        }

        // 5. Verifica as colisões entre pares de personagens.
        let n_puppets = self.puppets.len();
        for j in 0..n_puppets {
            let kb_scale = if self.time_scale > 0.0 {
                let mut s = 1.0 / self.time_scale;
                if self.puppets[j].is_shadow {
                    s *= 0.1;
                }
                s.clamp(0.1, 1.0)
            } else {
                1.0
            };

            for i in 0..n_puppets {
                if i == j {
                    self_collide_if_ko(&mut self.puppets[j]);
                } else if i < j {
                    let (left, right) = self.puppets.split_at_mut(j);
                    collide_puppets_directional(
                        &mut left[i],
                        &mut right[0],
                        combat_active,
                        kb_scale,
                        self.cfg.slowmo_enabled,
                    );
                } else {
                    let (left, right) = self.puppets.split_at_mut(i);
                    collide_puppets_directional(
                        &mut right[0],
                        &mut left[j],
                        combat_active,
                        kb_scale,
                        self.cfg.slowmo_enabled,
                    );
                }
            }
        }

        // 6. Colisões de armas físicas
        for i in 0..n_puppets {
            if self.puppets[i].weapons.is_empty() {
                continue;
            }
            let attacker_team = self.puppets[i].team;
            let mut weapons = std::mem::take(&mut self.puppets[i].weapons);

            for (j, target) in self.puppets.iter_mut().enumerate() {
                if j == i {
                    continue;
                }
                let same_or_grace = target.team == attacker_team || !combat_active;
                let target_ko = target.is_ko();
                let target_mult = target.damage_mult;
                for w in &mut weapons {
                    if w.collide_fighter(&mut target.nodes, target_mult, target_ko, same_or_grace) {
                        target.took_hit = true;
                    }
                }
            }
            self.puppets[i].weapons = weapons;
        }

        // 7. Pós-colisão — atualiza cor vermelha localizada + combo + spin_phase
        let mut any_impact = false;
        for (idx, p) in self.puppets.iter_mut().enumerate() {
            p.post_collision_update();
            if p.dealt_hit {
                any_impact = true;
                if p.combo > 1 {
                    self.combo_puppet = Some(idx);
                    self.combo_count = p.combo;
                    self.combo_timer = 2.0;
                }
            }
        }

        // 7b. Se houve impacto real com Slow-Motion ON: `Sleep(100)`
        // A pausa ocorre antes de separar os corpos.
        let sim_dt = self.time_scale * PHYSICS_STEP_DT;
        if self.cfg.slowmo_enabled && any_impact && self.screen == AppScreen::Playing {
            self.flush_hit_events();
            self.hitstop_ticks = HITSTOP_TICKS;
            self.deferred_physics_dt = Some(sim_dt);
            return;
        }

        // 8. Passo físico Verlet + eventos + vitória/derrota
        self.finish_physics_and_events(sim_dt);
    }

    fn flush_hit_events(&mut self) {
        let mut spawned_events: Vec<(Vec3, i32)> = Vec::new();
        for p in &mut self.puppets {
            for n in &mut p.nodes {
                if n.hit_event != 0 {
                    spawned_events.push((n.hit_pos, n.hit_event));
                    n.hit_event = 0;
                }
            }
        }

        let mut played_sound = false;
        for (pos, ev) in spawned_events {
            // Flash expansivo original
            if ev == 1 || ev == 2 {
                self.flashes.push(ImpactFlash {
                    pos,
                    life: 50.0,
                    event_type: ev,
                });
            }
            self.spawn_hit_particles(pos, ev);
            if self.screen == AppScreen::Playing && !played_sound {
                match ev {
                    1 => {
                        self.sound.play_head_hit();
                        self.screen_shake = self.screen_shake.max(4.0);
                        self.banners.push(FloatingBanner {
                            text: tr("HEADSHOT!").to_string(),
                            pos,
                            life: 0.75,
                            color: [1.0, 0.30, 0.22, 1.0],
                        });
                    }
                    2 => {
                        self.sound.play_body_hit();
                        self.screen_shake = self.screen_shake.max(1.8);
                    }
                    3 => {
                        self.sound.play_clash();
                        self.screen_shake = self.screen_shake.max(1.2);
                    }
                    _ => {}
                }
                played_sound = true;
            }
        }
    }

    fn finish_physics_and_events(&mut self, sim_dt: f32) {
        // Atualiza orientação do olhar (`facing`) de cada lutador para o inimigo vivo mais próximo!
        let n_p = self.puppets.len();
        let mut new_facings = Vec::with_capacity(n_p);
        for i in 0..n_p {
            let p = &self.puppets[i];
            let mut f = p.facing;
            if !p.is_ko() && !p.is_head_stunned() {
                let my_x = p.nodes[0].pos.x;
                let my_team = p.team;
                let mut best_dx: Option<f32> = None;
                let mut best_dist = f32::MAX;
                for (j, other) in self.puppets.iter().enumerate() {
                    if j == i || other.team == my_team || other.is_ko() {
                        continue;
                    }
                    let dx = other.nodes[0].pos.x - my_x;
                    let d = dx.abs();
                    if d < best_dist {
                        best_dist = d;
                        best_dx = Some(dx);
                    }
                }
                if let Some(dx) = best_dx {
                    if dx.abs() > 2.5 {
                        f = if dx >= 0.0 { 1.0 } else { -1.0 };
                    }
                }
            }
            new_facings.push(f);
        }
        for (p, f) in self.puppets.iter_mut().zip(new_facings) {
            p.facing = f;
            p.step_physics(sim_dt);
        }

        // Poeira pixel-art nos pés quando empurram/deslizam sobre o piso da arena!
        let mut dust_spawns: Vec<(Vec3, f32)> = Vec::new();
        for p in &self.puppets {
            for &foot_idx in &[7usize, 10usize] {
                if let Some(foot) = p.nodes.get(foot_idx) {
                    if foot.pos.y <= ARENA_MIN_Y + foot.radius + 1.4 {
                        let vx = foot.pos.x - foot.prev.x;
                        if vx.abs() > 0.32 {
                            dust_spawns.push((
                                Vec3::new(foot.pos.x, ARENA_MIN_Y + 0.6, 0.0),
                                -vx.signum(),
                            ));
                        }
                    }
                }
            }
        }
        for (pos, dir_x) in dust_spawns {
            if self.particles.len() < 140 && self.rng.next_f32() < 0.35 {
                let speed = 5.0 + self.rng.next_f32() * 11.0;
                self.particles.push(HitParticle {
                    pos,
                    vel: Vec3::new(dir_x * speed, 6.0 + self.rng.next_f32() * 10.0, 0.0),
                    life: 0.28 + self.rng.next_f32() * 0.22,
                    max_life: 0.50,
                    event_type: 4, // poeira de passo
                });
            }
        }

        // 9. Atualiza `blur_scale` e `trail_count`!
        self.update_trail_counter();

        // 10. Flashes de impacto, partículas, áudio e banners
        self.flush_hit_events();

        let ko_count = self.puppets.iter().filter(|p| p.is_ko()).count();
        if ko_count > self.prev_ko_count && self.screen == AppScreen::Playing {
            self.sound.play_ko();
            self.screen_shake = 6.0;
            if let Some(ko_p) = self.puppets.iter().find(|p| p.is_ko()) {
                self.banners.push(FloatingBanner {
                    text: "K.O.!".to_string(),
                    pos: ko_p.nodes[0].pos,
                    life: 1.2,
                    color: [1.0, 0.85, 0.22, 1.0],
                });
            }
        }
        self.prev_ko_count = ko_count;

        // 11. Condição de vitória/derrota (Campanha, Batalha, Contra 2P e Cooperativo 2P!)
        if self.screen == AppScreen::Playing && self.outcome == MatchOutcome::Ongoing {
            if self.cfg.mode == GameMode::Versus && self.puppets.len() >= 2 {
                let p1_ko = self.puppets[0].is_ko();
                let p2_ko = self.puppets[1].is_ko();
                if p2_ko && !p1_ko {
                    self.outcome = MatchOutcome::P1Victory;
                } else if p1_ko && !p2_ko {
                    self.outcome = MatchOutcome::P2Victory;
                } else if p1_ko && p2_ko {
                    self.outcome = MatchOutcome::Defeat;
                }
            } else {
                let players_alive = self
                    .puppets
                    .iter()
                    .take(self.active_num_players)
                    .any(|p| !p.is_ko());
                let enemies_alive = self
                    .puppets
                    .iter()
                    .skip(self.active_num_players)
                    .any(|p| !p.is_ko());
                if players_alive && !enemies_alive && self.puppets.len() > self.active_num_players {
                    self.outcome = MatchOutcome::Victory;
                    if self.cfg.mode == GameMode::Campaign {
                        self.carried_damage = self.puppets[0].total_damage();
                        self.cfg.campaign_clears |= 1 << (self.cfg.mission - 1);
                        self.cfg.campaign_resume = self.cfg.mission % 20 + 1;
                        self.settings_dirty = true;
                    }
                } else if !players_alive {
                    self.outcome = MatchOutcome::Defeat;
                    self.carried_damage = 0;
                }
            }
            if self.outcome != MatchOutcome::Ongoing {
                self.finish_relic();
            }
        } else if self.screen == AppScreen::Menu {
            let alive = self.puppets.iter().filter(|p| !p.is_ko()).count();
            if alive <= 1 {
                self.spawn_match(false);
            }
        }

        if self.combo_timer > 0.0 {
            self.combo_timer = (self.combo_timer - SIM_TICK_DT).max(0.0);
        }

        self.update_particles_and_banners(SIM_TICK_DT);
        self.screen_shake *= 0.86;
        if self.screen_shake < 0.05 {
            self.screen_shake = 0.0;
        }
    }

    /// Atualiza os rastros e a intensidade do desfoque.
    fn update_trail_counter(&mut self) {
        let target_trails = ((1.0 - self.time_scale) * 15.0) as isize;
        let cur = self.trail_count as isize;
        if self.cfg.motion_blur == MotionBlurMode::Off {
            // Keep the slow motion time scale but clear previous frames immediately.
            self.trail_count = 0;
        } else if target_trails > cur {
            self.trail_count += 1;
        } else if cur > target_trails && self.trail_count > 0 {
            self.trail_count -= 1;
        }

        if self.time_scale > self.blur_scale {
            self.blur_scale = (self.blur_scale + 0.07).min(self.time_scale);
        } else {
            self.blur_scale = self.time_scale;
        }
    }

    fn spawn_hit_particles(&mut self, pos: Vec3, ev: i32) {
        let count = match ev {
            1 => 16,
            2 => 9,
            _ => 7,
        };
        for _ in 0..count {
            let angle = self.rng.next_f32() * std::f32::consts::TAU;
            let speed = 15.0 + self.rng.next_f32() * (if ev == 1 { 55.0 } else { 32.0 });
            let max_life = 0.25 + self.rng.next_f32() * 0.35;
            self.particles.push(HitParticle {
                pos,
                vel: Vec3::new(angle.cos() * speed, angle.sin() * speed, 0.0),
                life: max_life,
                max_life,
                event_type: ev,
            });
        }
    }

    fn update_particles_and_banners(&mut self, dt: f32) {
        for pt in &mut self.particles {
            pt.pos = pt.pos.add(pt.vel.scale(dt));
            if pt.event_type == 4 {
                // Poeira leve no piso sobe suavemente e desacelera
                pt.vel.y += 4.0 * dt;
                pt.vel = pt.vel.scale(0.92);
            } else {
                pt.vel.y -= 65.0 * dt;
                pt.vel = pt.vel.scale(0.95);
            }
            pt.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);

        // Decaimento exato dos flashes de impacto
        let flash_step = dt / SIM_TICK_DT;
        for fl in &mut self.flashes {
            fl.life -= flash_step;
        }
        self.flashes.retain(|f| f.life > 0.0);

        for b in &mut self.banners {
            b.pos.y += 14.0 * dt;
            b.life -= dt;
        }
        self.banners.retain(|b| b.life > 0.0);
    }

    pub fn advance_after_outcome(&mut self) {
        match self.outcome {
            MatchOutcome::Victory if self.cfg.mode == GameMode::Campaign => {
                if self.cfg.mission < 20 {
                    self.cfg.mission += 1;
                    self.cfg.stage = StageTheme::for_mission(self.cfg.mission);
                    self.spawn_match(true);
                } else {
                    self.return_to_menu();
                }
            }
            _ => {
                self.spawn_match(true);
            }
        }
    }
}

#[cfg(test)]
mod blur_tests {
    use super::*;

    #[test]
    fn motion_blur_is_opt_in_even_in_slow_motion_and_replay() {
        let mut gs = GameState::new();
        assert_eq!(gs.cfg.motion_blur, MotionBlurMode::Off);
        gs.time_scale = 0.1;
        gs.update_trail_counter();
        assert_eq!(gs.trail_count, 0);
        gs.cfg.motion_blur = MotionBlurMode::Simple;
        gs.update_trail_counter();
        assert_eq!(gs.trail_count, 1);
        gs.replay_mode = true;
        gs.cfg.motion_blur = MotionBlurMode::default();
        gs.update_trail_counter();
        assert_eq!(gs.trail_count, 0);
        assert_eq!(gs.time_scale, 0.1);
    }
}
