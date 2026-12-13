//! Rare events are scheduled per match, independently of the combat RNG.
//! Only a finished free match or an actual appearance advances the saved interval.
use crate::ai::SimpleRng;
use crate::constants::SIM_TICK_DT;
use crate::game::{AppScreen, GameMode, GameState, HitParticle, MatchOutcome};
use crate::physics::Vec3;
use crate::weapon::WeaponKind;
use macroquad::prelude::{draw_rectangle, Color};
use std::time::{SystemTime, UNIX_EPOCH};

const HZ: u32 = (1.0 / SIM_TICK_DT + 0.5) as u32;
const WARNING: u32 = HZ;
const OPEN: u32 = WARNING + HZ * 3 / 5;
const EXPIRE: u32 = OPEN + HZ * 8;

fn weighted_kind(roll: u32) -> WeaponKind {
    match roll {
        0..=39 => WeaponKind::Staff,
        40..=64 => WeaponKind::Chain,
        65..=84 => WeaponKind::Nunchaku,
        85..=94 => WeaponKind::Whip,
        _ => WeaponKind::Sword,
    }
}

pub struct Relics {
    rng: SimpleRng,
    // 1 means the next free match is due. Never advance this in menu demos.
    pub remaining: u8,
    campaign_seen: u32,
    kind: Option<WeaponKind>,
    tick: u32,
    spent: bool,
}

impl Relics {
    pub fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let mut s = Self {
            rng: SimpleRng((seed ^ (seed >> 32)) as u32),
            remaining: 0,
            campaign_seen: 0,
            kind: None,
            tick: 0,
            spent: false,
        };
        s.remaining = s.gap();
        s
    }
    fn pick(&mut self, n: u32) -> u32 {
        // This RNG has 32768 possible results, including the two endpoints.
        loop {
            let k = (self.rng.next_f32() * 32767.).round() as u32;
            if k < 32768 - 32768 % n {
                return k % n;
            }
        }
    }
    fn gap(&mut self) -> u8 {
        15 + self.pick(11) as u8
    }
    pub fn begin(&mut self, mode: GameMode, mission: u32) {
        self.tick = 0;
        self.spent = false;
        let due = if mode == GameMode::Campaign {
            if mission == 1 {
                self.campaign_seen = 0;
            }
            matches!(mission, 10 | 20) && self.campaign_seen & (1 << mission) == 0
        } else {
            self.remaining == 1
        };
        self.kind = due.then(|| weighted_kind(self.pick(100)));
    }
    pub fn rewind(&mut self, off: usize) {
        // The same timeline can be revisited. The interval is never rolled again.
        self.tick = self.tick.saturating_sub(off as u32);
    }
    pub fn cancel(&mut self) {
        self.kind = None;
    }
}

impl GameState {
    pub fn return_to_menu(&mut self) {
        self.screen = AppScreen::Menu;
        self.menu_cursor = 0;
        self.menu_page = crate::game::MenuPage::Main;
        self.paused = false;
        self.replay_mode = false;
        self.replay_offset = 0;
        self.relics.cancel();
        for p in &mut self.puppets {
            p.weapons.clear();
        }
    }

    pub(crate) fn advance_relic(&mut self) {
        if self.screen != AppScreen::Playing || self.outcome != MatchOutcome::Ongoing {
            return;
        }
        let r = &mut self.relics;
        let Some(kind) = r.kind else { return };
        r.tick += 1;
        match r.tick {
            WARNING => {
                self.sound.play_relic();
                self.screen_shake = self.screen_shake.max(2.4);
            }
            OPEN => {
                if !r.spent {
                    r.spent = true;
                    if self.cfg.mode == GameMode::Campaign {
                        r.campaign_seen |= 1 << self.cfg.mission;
                    } else {
                        r.remaining = r.gap();
                        self.settings_dirty = true;
                    }
                }
                // Exactly the same draw, timing and duration for both players.
                for p in self.puppets.iter_mut().take(self.active_num_players) {
                    if !p.is_ko() {
                        p.equip_weapon(kind, true);
                    }
                }
                self.screen_shake = self.screen_shake.max(3.5);
            }
            EXPIRE => self.dissolve_relic(),
            _ => {}
        }
    }
    fn dissolve_relic(&mut self) {
        for p in &mut self.puppets {
            for w in p.weapons.drain(..) {
                // Fixed, bounded effect independent of segment count and gameplay RNG.
                for j in 0..22 {
                    let pos = w.points[j * (w.points.len() - 1) / 21].pos;
                    let life = 0.28 + 0.04 * (j % 8) as f32;
                    self.particles.push(HitParticle {
                        pos,
                        vel: Vec3::new((j * 17 % 27) as f32 - 13., 11. + (j * 7 % 24) as f32, 0.),
                        life,
                        max_life: life,
                        event_type: 5,
                    });
                }
            }
        }
    }
    pub(crate) fn finish_relic(&mut self) {
        if self.cfg.mode != GameMode::Campaign && !self.relics.spent && self.relics.remaining > 1 {
            self.relics.remaining -= 1;
            self.settings_dirty = true;
        }
        self.relics.cancel();
        self.dissolve_relic();
    }
}

// The effect is drawn inside the same render target as the arena. An integer
// column of light and a small eight-segment seal leave the health bars clear.
pub fn draw_event(gs: &GameState, w: f32, h: f32) {
    if gs.screen != AppScreen::Playing
        || gs.outcome != MatchOutcome::Ongoing
        || gs.relics.kind.is_none()
    {
        return;
    }
    let off = if gs.replay_mode {
        gs.replay_offset as u32
    } else {
        0
    };
    let tick = gs.relics.tick.saturating_sub(off);
    if !(WARNING..EXPIRE).contains(&tick) {
        return;
    }
    let unit = (h / 360.).round().max(1.);
    let x = (w * 0.5).floor();
    let y = (h * 0.47).floor();
    let ink = Color::from_hex(0x1a1328);
    let gold = Color::from_hex(0xffbb48);
    let ivory = Color::from_hex(0xfff3bc);
    let rect = |dx: f32, dy: f32, ww: f32, hh: f32, col: Color| {
        draw_rectangle(x + dx * unit, y + dy * unit, ww * unit, hh * unit, col);
    };
    if tick < OPEN + 20 {
        let strength = ((tick - WARNING) as f32 / 15.)
            .min(1.)
            .min((OPEN + 20 - tick) as f32 / 20.);
        draw_rectangle(0., 0., w, h, Color::new(0.04, 0.025, 0.12, 0.38 * strength));
        for (width, alpha) in [(40., 0.08), (24., 0.15), (10., 0.24), (4., 0.52)] {
            let radius = (width * strength * 0.5).round();
            draw_rectangle(
                x - radius * unit,
                0.,
                radius * 2. * unit,
                (h * 0.76).round(),
                Color::new(1., 0.81, 0.37, alpha * strength),
            );
        }
        let r = (strength * 15.).round() as i32;
        for j in -r..=r {
            let a = (r - j.abs()) as f32;
            rect(-a - 2., j as f32, 2. * a + 4., 1., ink);
            rect(-a - 1., j as f32, 2. * a + 2., 1., gold);
            if a >= 2. {
                rect(-a + 1., j as f32, 2. * a - 2., 1., ink);
            }
        }
        for j in -9i32..=9 {
            let k = 1. + ((9 - j.abs()) as f32 * 0.48).floor();
            rect(-k, j as f32, 2. * k, 1., ivory);
        }
        for j in 0..16 {
            let phase = (j * 19 + tick * 2) % 79;
            rect(
                ((j * 29 + j * j * 11) % 79) as f32 - 37.,
                39. - phase as f32,
                1.,
                2.,
                ivory,
            );
        }
    }
    if tick >= OPEN {
        let top = (h * 0.188).round();
        let left = x - 24. * unit;
        draw_rectangle(left - 2. * unit, top - unit, 51. * unit, 5. * unit, ink);
        for i in 0..8 {
            let c = if EXPIRE - tick > i * HZ {
                if EXPIRE - tick <= 2 * HZ {
                    ivory
                } else {
                    gold
                }
            } else {
                Color::from_hex(0x4c3940)
            };
            draw_rectangle(left + i as f32 * 6. * unit, top, 5. * unit, 3. * unit, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::{INTRO_GRACE_SECS, KO_DAMAGE_THRESHOLD};

    fn game() -> GameState {
        let mut gs = GameState::new();
        gs.sound.enabled = false;
        gs.relics.rng = SimpleRng(319101);
        gs
    }
    fn empty(gs: &GameState) -> bool {
        gs.puppets.iter().all(|p| p.weapons.is_empty())
    }
    fn step(gs: &mut GameState, n: u32) {
        for _ in 0..n {
            gs.fixed_tick(Vec3::ZERO, false, false);
        }
    }

    #[test]
    fn exact_pool_and_delay_range() {
        let mut counts = [0; 7];
        for i in 0..100 {
            counts[weighted_kind(i) as usize] += 1;
        }
        assert_eq!(counts, [0, 25, 10, 20, 5, 40, 0]);
        let mut r = Relics::new();
        r.rng = SimpleRng(42137);
        let mut seen = [false; 11];
        for _ in 0..1000 {
            seen[(r.gap() - 15) as usize] = true;
        }
        assert!(seen.into_iter().all(|gap| gap));
    }

    #[test]
    fn restarts_do_not_count_and_progress_survives_settings_roundtrip() {
        let mut gs = game();
        gs.relics.remaining = 15;
        for i in 0..14 {
            gs.start_versus();
            gs.spawn_match(true);
            assert!(empty(&gs));
            assert_eq!(gs.relics.remaining, 15 - i);
            gs.puppets[1].nodes[0].damage = KO_DAMAGE_THRESHOLD;
            step(&mut gs, 10);
            assert_eq!(gs.outcome, MatchOutcome::P1Victory);
            assert_eq!(gs.relics.remaining, 14 - i);
        }
        let mut restored = game();
        restored.apply_persisted_settings(&gs.to_persisted_settings());
        restored.start_battle();
        assert!(empty(&restored));
        for _ in 0..OPEN {
            restored.advance_relic();
        }
        assert_eq!(restored.puppets[0].weapons.len(), 1);
        assert!(restored.puppets[1..].iter().all(|p| p.weapons.is_empty()));
        let gap = restored.relics.remaining;
        assert!((15..=25).contains(&gap));
        restored.spawn_match(true);
        assert_eq!(restored.relics.remaining, gap);
        assert!(restored.relics.kind.is_none());
        assert!(empty(&restored));
    }

    #[test]
    fn versus_grace_pause_and_exact_eight_seconds() {
        let mut gs = game();
        gs.relics.remaining = 1;
        gs.start_versus();
        step(&mut gs, 200);
        assert_eq!(gs.relics.tick, 0);
        gs.elapsed_secs = INTRO_GRACE_SECS + 1.;
        step(&mut gs, OPEN - 1);
        assert!(empty(&gs));
        step(&mut gs, 1);
        assert_eq!(gs.puppets[0].weapons[0].kind, gs.puppets[1].weapons[0].kind);
        gs.paused = true;
        step(&mut gs, 100);
        assert_eq!(gs.relics.tick, OPEN);
        gs.paused = false;
        step(&mut gs, 559);
        assert!(!empty(&gs));
        step(&mut gs, 1);
        assert!(empty(&gs));
        assert!(gs.particles.iter().any(|pt| pt.event_type == 5));
        let next = gs.relics.remaining;
        step(&mut gs, 30);
        assert!(empty(&gs));
        gs.puppets[1].nodes[0].damage = KO_DAMAGE_THRESHOLD;
        step(&mut gs, 8);
        assert_eq!(gs.relics.remaining, next);
    }

    #[test]
    fn rewind_restores_both_sides_of_expiry_and_does_not_reroll() {
        let mut gs = game();
        gs.relics.remaining = 1;
        gs.start_versus();
        gs.elapsed_secs = INTRO_GRACE_SECS + 1.;
        step(&mut gs, EXPIRE + 6);
        assert!(empty(&gs));
        let gap = gs.relics.remaining;
        let kind = gs.relics.kind.unwrap();
        for _ in 0..12 {
            gs.fixed_tick(Vec3::ZERO, true, false);
        }
        assert_eq!(
            gs.puppets[0]
                .replay_frame_at(gs.replay_offset)
                .unwrap()
                .weapons[0]
                .kind,
            kind
        );
        gs.commit_replay_to_live();
        assert_eq!(gs.relics.tick, EXPIRE - 6);
        assert_eq!(gs.puppets[1].weapons[0].kind, kind);
        step(&mut gs, 6);
        assert!(empty(&gs));
        for _ in 0..565 {
            gs.fixed_tick(Vec3::ZERO, true, false);
        }
        gs.commit_replay_to_live();
        assert!(empty(&gs));
        step(&mut gs, 5);
        assert_eq!(gs.puppets[0].weapons[0].kind, kind);
        assert_eq!(gs.relics.remaining, gap);
    }

    #[test]
    fn campaign_has_two_encounters_and_no_farming() {
        let mut gs = game();
        let gap = gs.relics.remaining;
        for mission in 1..=20 {
            gs.start_campaign_mission(mission);
            assert!(empty(&gs));
            for _ in 0..OPEN {
                gs.advance_relic();
            }
            assert_eq!(!empty(&gs), matches!(mission, 10 | 20));
            gs.spawn_match(true);
            for _ in 0..OPEN {
                gs.advance_relic();
            }
            assert!(empty(&gs));
            assert_eq!(gs.relics.remaining, gap);
        }
    }

    #[test]
    fn coop_only_grants_to_active_players_and_menu_clears_event() {
        let mut gs = game();
        gs.relics.remaining = 1;
        gs.start_coop();
        gs.puppets[0].nodes[0].damage = KO_DAMAGE_THRESHOLD;
        for _ in 0..OPEN {
            gs.advance_relic();
        }
        assert!(gs.puppets[0].weapons.is_empty());
        assert_eq!(gs.puppets[1].weapons.len(), 1);
        assert!(gs.puppets[2..].iter().all(|p| p.weapons.is_empty()));
        gs.return_to_menu();
        assert!(empty(&gs));
        assert!(gs.relics.kind.is_none());
    }
}
