//! Decisões de movimento dos adversários.

use crate::i18n::{tr};
use crate::constants::*;
use crate::physics::Vec3;
use crate::puppet::Puppet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy = 0,
    Medium = 1,
    Hard = 2,
    VeryHard = 3,
}

impl Difficulty {
    pub const ALL: [Difficulty; 4] = [
        Difficulty::Easy,
        Difficulty::Medium,
        Difficulty::Hard,
        Difficulty::VeryHard,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => tr("Easy"),
            Difficulty::Medium => tr("Medium"),
            Difficulty::Hard => tr("Hard"),
            Difficulty::VeryHard => tr("V. Hard"),
        }
    }

    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        Self::ALL[(self as usize + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

/// Gerador determinístico/rápido estilo LCG (equivalente ao `rand() / 32767.0` do MSVC).
pub struct SimpleRng(pub u32);

impl SimpleRng {
    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(214013).wrapping_add(2531011);
        let r = (self.0 >> 16) & 0x7FFF;
        (r as f32) * 0.000030518509
    }
}

/// Executa 1 passo da IA original para `puppets[idx]`.
pub fn step_ai(
    puppets: &mut [Puppet],
    idx: usize,
    difficulty: Difficulty,
    base_head_radius: f32,
    control_force: f32,
    rng: &mut SimpleRng,
) {
    if idx >= puppets.len() || puppets[idx].is_ko() {
        return;
    }

    let self_team = puppets[idx].team;
    let self_head = puppets[idx].nodes[puppets[idx].head_idx];
    let target_y = self_head.radius * HEAD_SPAWN_Y_MULT + ARENA_MIN_Y;

    let alert_mult = match difficulty {
        Difficulty::Easy | Difficulty::Medium => 3.0,
        Difficulty::Hard => 5.0,
        Difficulty::VeryHard => 8.0,
    };
    let alert_r = base_head_radius * alert_mult;
    let alert_r_sq = alert_r * alert_r;

    let mut closest_enemy: Option<Vec3> = None;
    let mut closest_dist_sq = f32::MAX;
    let mut threat_vec: Option<Vec3> = None;

    for (j, other) in puppets.iter().enumerate() {
        if j == idx || other.team == self_team || other.is_ko() {
            continue;
        }
        let other_head = other.nodes[other.head_idx].pos;
        let to_enemy = other_head.sub(self_head.pos);
        let d2 = to_enemy.len_sq();
        if d2 < closest_dist_sq {
            closest_dist_sq = d2;
            closest_enemy = Some(to_enemy);
        }

        // Verifica proximidade de nós inimigos (perigo / ataque próximo)
        for n in &other.nodes {
            let v = n.pos.sub(self_head.pos);
            if v.len_sq() < alert_r_sq {
                threat_vec = Some(v);
            }
        }
        // Verifica proximidade de nós de armas inimigas
        for w in &other.weapons {
            for pt in &w.points {
                let v = pt.pos.sub(self_head.pos);
                if v.len_sq() < alert_r_sq {
                    threat_vec = Some(v);
                }
            }
        }
    }

    let mut ix: f32;
    let mut iy = puppets[idx].pending_impulse.y;
    let mut iz = puppets[idx].pending_impulse.z;

    if let Some(to_enemy) = closest_enemy {
        // Move horizontalmente em direção ao inimigo (`-0.05` em prev.x acelera para +X!)
        ix = if to_enemy.x > 0.0 { -0.05 } else { 0.05 };

        if self_head.pos.y > target_y {
            iy = if to_enemy.y > base_head_radius * 0.5 {
                -0.8 // Salta alto em direção ao oponente acima
            } else if to_enemy.y >= 0.0 {
                0.0
            } else {
                0.1 // Mergulha para atingir oponente abaixo
            };
        }
    } else {
        ix = 0.0;
    }

    // Mantém postura / altura mínima acima do chão
    if self_head.pos.y >= target_y {
        if iy < 0.0 {
            iy += 0.1;
        }
    } else if iy > -1.0 {
        iy -= 0.15;
    }

    // Jitter marcial natural (`rand() / 32767 - 0.5`)
    let jy = rng.next_f32() - 0.5;
    let jx = rng.next_f32() - 0.5;
    ix += jx;
    iy += jy;

    // Esquiva / bote reativo quando dificuldade >= Medium e há ameaça próxima
    if difficulty != Difficulty::Easy {
        if let Some(tv) = threat_vec {
            let n = tv.normalized().scale(0.6);
            ix = n.x;
            iy = n.y;
            iz = n.z;
        }
    }

    puppets[idx].apply_control(Vec3::new(ix * control_force, iy * control_force, iz * control_force));
}
