//! Simulação do stick com 17 nós, 16 ossos e 136 molas de postura.

use crate::constants::*;
use crate::physics::*;
use crate::weapon::{Weapon, WeaponKind};

#[derive(Clone, Debug)]
pub struct ReplayFrame {
    pub node_pos: Vec<Vec3>,
    pub node_prev: Vec<Vec3>,
    pub node_color: Vec<[f32; 4]>,
    pub node_hit_cooldown: Vec<i32>,
    pub node_damage: Vec<i32>,
    pub spin_phase: f32,
    pub facing: f32,
    pub scarf_a: Vec<Vec3>,
    pub scarf_b: Vec<Vec3>,
    pub weapons: Vec<Weapon>,
}

#[derive(Clone, Debug)]
pub struct Puppet {
    pub nodes: Vec<PhysNode>,
    pub constraints: Vec<DistanceConstraint>,
    pub bones: Vec<BoneVisual>,

    // Índices anatômicos
    pub head_idx: usize,
    pub torso_start: usize,
    #[allow(dead_code)]
    pub leg_l_start: usize,
    #[allow(dead_code)]
    pub leg_r_start: usize,
    pub arm_r_start: usize,
    #[allow(dead_code)]
    pub arm_l_start: usize,

    // Estado de combate & identidade
    pub team: usize,
    pub damage_mult: i32,       // +104
    pub combo: i32,             // +56
    pub is_shadow: bool,        // +52 (Ninja Sombrio: move 10x em slow-mo!)
    pub is_boss: bool,          // +53 / Red Boss (corpo inteiro causa dano)
    pub dealt_hit: bool,        // +60
    pub took_hit: bool,         // +61
    /// Janela anti-travamento após levar golpe (não existe no original; ver `ANTI_STUCK_CONTACTS`).
    pub hit_grace: i32,
    pub pending_impulse: Vec3,  // +84..92 (somado a head.prev no tick)
    pub spin_phase: f32,        // +108
    pub headband_color: [f32; 4],

    // AABB para broadphase
    pub aabb_min_x: f32,
    pub aabb_max_x: f32,
    pub aabb_min_y: f32,
    pub aabb_max_y: f32,

    // Armas físicas
    pub weapons: Vec<Weapon>,

    // Direção do olhar (+1.0 = direita, -1.0 = esquerda) e 2 pontas Verlet da faixa ninja!
    pub facing: f32,
    pub scarf_a_pts: Vec<Vec3>,
    pub scarf_a_prev: Vec<Vec3>,
    pub scarf_b_pts: Vec<Vec3>,
    pub scarf_b_prev: Vec<Vec3>,

    // Ring buffer de replay e motion-blur trails (600 frames)
    pub replay: Vec<ReplayFrame>,
    pub replay_head: usize,
    pub replay_len: usize,
}

impl Puppet {
    /// Cria a estrutura articulada do personagem.
    pub fn spawn(
        spawn_pos: Vec3,
        head_radius: f32,
        color: [f32; 4],
        headband_color: [f32; 4],
        team: usize,
        damage_mult: i32,
        is_shadow: bool,
        is_boss: bool,
    ) -> Self {
        let body_r = BODY_RADIUS_RATIO * head_radius;
        let limb_color = [color[0] * 0.8, color[1] * 0.8, color[2] * 0.8, color[3]];
        let spacing = NODE_SPACING_MULT;

        let mut nodes = Vec::with_capacity(HEAD_NODES + TORSO_NODES + 2 * (LEG_NODES + ARM_NODES));

        // 1. Cabeça (índice 0, kind = Head)
        let head_idx = nodes.len();
        let head_pos = Vec3::new(
            spawn_pos.x,
            spawn_pos.y + HEAD_SPAWN_Y_MULT * head_radius,
            spawn_pos.z,
        );
        nodes.push(PhysNode::new(head_pos, head_radius, color, NodeKind::Head));

        // 2. Torso (índices 1..5, 4 nós descendo)
        let torso_start = nodes.len();
        let mut y = head_pos.y - head_radius * 1.4;
        for _ in 0..TORSO_NODES {
            let p = Vec3::new(head_pos.x, y, 0.0);
            nodes.push(PhysNode::new(p, body_r, color, NodeKind::Body));
            y -= body_r * spacing;
        }
        let hip_x = head_pos.x;
        let hip_y = y;

        // 3. Perna esquerda (índices 5..8, último nó = pé Limb)
        let leg_l_start = nodes.len();
        let mut lx = hip_x;
        let mut ly = hip_y;
        for i in 0..LEG_NODES {
            let prev_r = nodes[nodes.len() - 1].radius;
            lx -= prev_r * spacing;
            let kind = if i == LEG_NODES - 1 { NodeKind::Limb } else { NodeKind::Body };
            nodes.push(PhysNode::new(Vec3::new(lx, ly, 0.0), body_r, limb_color, kind));
            ly -= body_r * spacing;
        }

        // 4. Perna direita (índices 8..11, último nó = pé Limb)
        let leg_r_start = nodes.len();
        let mut rx = hip_x;
        let mut ry = hip_y;
        for i in 0..LEG_NODES {
            let prev_r = nodes[nodes.len() - 1].radius;
            rx += prev_r * spacing;
            let kind = if i == LEG_NODES - 1 { NodeKind::Limb } else { NodeKind::Body };
            nodes.push(PhysNode::new(Vec3::new(rx, ry, 0.0), body_r, limb_color, kind));
            ry -= body_r * spacing;
        }

        // 5. Braço direito (índices 11..14, último nó = mão Limb)
        let arm_r_start = nodes.len();
        let shoulder_x = head_pos.x;
        let shoulder_y = head_pos.y - head_radius * 2.0;
        let mut arx = shoulder_x;
        let mut ary = shoulder_y;
        for i in 0..ARM_NODES {
            let step = nodes[nodes.len() - 1].radius * spacing;
            arx += step;
            ary += step * 0.4;
            let kind = if i == ARM_NODES - 1 { NodeKind::Limb } else { NodeKind::Body };
            nodes.push(PhysNode::new(Vec3::new(arx, ary, 0.0), body_r, limb_color, kind));
        }

        // 6. Braço esquerdo (índices 14..17, último nó = mão Limb)
        let arm_l_start = nodes.len();
        let mut alx = shoulder_x;
        let mut aly = shoulder_y;
        for i in 0..ARM_NODES {
            let step = nodes[nodes.len() - 1].radius * spacing;
            alx -= step;
            aly += step * 0.4;
            let kind = if i == ARM_NODES - 1 { NodeKind::Limb } else { NodeKind::Body };
            nodes.push(PhysNode::new(Vec3::new(alx, aly, 0.0), body_r, limb_color, kind));
        }

        // Red Boss (fase 20): todos os nós não-cabeça causam dano como Limb
        if is_boss {
            for n in &mut nodes {
                if n.kind != NodeKind::Head {
                    n.kind = NodeKind::Limb;
                }
            }
        }

        // Monta 16 ossos estruturais (`flag = false`) e segmentos visuais
        let mut constraints = Vec::new();
        let mut bones = Vec::new();
        let mut add_bone = |a: usize, b: usize, group: u8| {
            let rest_len = nodes[b].pos.sub(nodes[a].pos).len();
            constraints.push(DistanceConstraint {
                a,
                b,
                rest_len,
                is_posture: false,
            });
            bones.push(BoneVisual { a, b, group });
        };

        add_bone(head_idx, torso_start, 0);
        for i in 0..(TORSO_NODES - 1) {
            add_bone(torso_start + i, torso_start + i + 1, 0);
        }
        for i in 0..(ARM_NODES - 1) {
            add_bone(arm_r_start + i, arm_r_start + i + 1, 1);
        }
        for i in 0..(ARM_NODES - 1) {
            add_bone(arm_l_start + i, arm_l_start + i + 1, 3);
        }
        for i in 0..(LEG_NODES - 1) {
            add_bone(leg_l_start + i, leg_l_start + i + 1, 2);
        }
        for i in 0..(LEG_NODES - 1) {
            add_bone(leg_r_start + i, leg_r_start + i + 1, 4);
        }
        add_bone(arm_r_start, torso_start, 1);
        add_bone(arm_l_start, torso_start, 3);
        add_bone(leg_l_start, torso_start + TORSO_NODES - 1, 2);
        add_bone(leg_r_start, torso_start + TORSO_NODES - 1, 4);

        // 136 cross-constraints de postura entre todos os pares `(i, j)` (`flag = true`)
        let num_nodes = nodes.len();
        for i in 0..num_nodes {
            for j in (i + 1)..num_nodes {
                let rest_len = nodes[j].pos.sub(nodes[i].pos).len();
                constraints.push(DistanceConstraint {
                    a: i,
                    b: j,
                    rest_len,
                    is_posture: true,
                });
            }
        }

        let facing = if spawn_pos.x <= 0.0 { 1.0 } else { -1.0 };
        let mut scarf_a_pts = Vec::with_capacity(6);
        let mut scarf_a_prev = Vec::with_capacity(6);
        let mut scarf_b_pts = Vec::with_capacity(5);
        let mut scarf_b_prev = Vec::with_capacity(5);
        for i in 0..6 {
            let p = Vec3::new(
                head_pos.x - facing * (head_radius * 0.85 + (i as f32) * head_radius * 0.56),
                head_pos.y + head_radius * 0.16 + (i as f32) * head_radius * 0.10,
                0.0,
            );
            scarf_a_pts.push(p);
            scarf_a_prev.push(p);
        }
        for i in 0..5 {
            let p = Vec3::new(
                head_pos.x - facing * (head_radius * 0.85 + (i as f32) * head_radius * 0.48),
                head_pos.y - head_radius * 0.05 - (i as f32) * head_radius * 0.12,
                0.0,
            );
            scarf_b_pts.push(p);
            scarf_b_prev.push(p);
        }

        let mut puppet = Self {
            nodes,
            constraints,
            bones,
            head_idx,
            torso_start,
            leg_l_start,
            leg_r_start,
            arm_r_start,
            arm_l_start,
            team,
            damage_mult,
            combo: 0,
            is_shadow,
            is_boss,
            dealt_hit: false,
            took_hit: false,
            hit_grace: 0,
            pending_impulse: Vec3::ZERO,
            spin_phase: 0.0,
            headband_color,
            aabb_min_x: 0.0,
            aabb_max_x: 0.0,
            aabb_min_y: 0.0,
            aabb_max_y: 0.0,
            weapons: Vec::new(),
            facing,
            scarf_a_pts,
            scarf_a_prev,
            scarf_b_pts,
            scarf_b_prev,
            replay: Vec::with_capacity(REPLAY_CAPACITY),
            replay_head: 0,
            replay_len: 0,
        };
        puppet.update_aabb();
        puppet
    }

    pub fn equip_weapon(&mut self, kind: WeaponKind, clear_existing: bool) {
        if clear_existing {
            self.weapons.clear();
        }
        let hand_idx = self.arm_r_start + ARM_NODES - 1;
        let forearm_idx = hand_idx - 1;
        if let Some(w) = Weapon::build(kind, hand_idx, forearm_idx, &self.nodes) {
            self.weapons.push(w);
        }
    }

    /// Soma total de dano recebido.
    #[inline]
    pub fn total_damage(&self) -> i32 {
        self.nodes.iter().map(|n| n.damage).sum()
    }

    #[inline]
    pub fn is_ko(&self) -> bool {
        self.total_damage() >= KO_DAMAGE_THRESHOLD
    }

    #[inline]
    pub fn hp_ratio(&self) -> f32 {
        let dmg = self.total_damage().clamp(0, KO_DAMAGE_THRESHOLD);
        1.0 - (dmg as f32) / (KO_DAMAGE_THRESHOLD as f32)
    }

    /// Retorna `true` quando a cabeça levou hit e o stickman está tonto/atordoado (`nodes[0].hit_cooldown > 0`).
    #[inline]
    pub fn is_head_stunned(&self) -> bool {
        self.nodes
            .get(self.head_idx)
            .map(|n| n.hit_cooldown > 0)
            .unwrap_or(false)
    }

    /// Aplica impulso de controle à cabeça.
    #[inline]
    pub fn apply_control(&mut self, delta_prev: Vec3) {
        if self.nodes[self.head_idx].hit_cooldown == 0 {
            self.pending_impulse = self.pending_impulse.add(delta_prev);
        }
    }

    /// Atualiza AABB de broadphase.
    pub fn update_aabb(&mut self) {
        if self.nodes.is_empty() {
            return;
        }
        let first = &self.nodes[0];
        let mut min_x = first.pos.x - first.radius;
        let mut max_x = first.pos.x + first.radius;
        let mut min_y = first.pos.y - first.radius;
        let mut max_y = first.pos.y + first.radius;
        for n in &self.nodes[1..] {
            min_x = min_x.min(n.pos.x - n.radius);
            max_x = max_x.max(n.pos.x + n.radius);
            min_y = min_y.min(n.pos.y - n.radius);
            max_y = max_y.max(n.pos.y + n.radius);
        }
        self.aabb_min_x = min_x;
        self.aabb_max_x = max_x;
        self.aabb_min_y = min_y;
        self.aabb_max_y = max_y;
    }

    #[inline]
    pub fn overlaps_aabb(&self, other: &Puppet) -> bool {
        self.aabb_max_x >= other.aabb_min_x
            && self.aabb_min_x <= other.aabb_max_x
            && self.aabb_max_y >= other.aabb_min_y
            && self.aabb_min_y <= other.aabb_max_y
    }

    /// Atualiza cor de flash de hit e contador de combo.
    pub fn post_collision_update(&mut self) {
        let inv_cd = 1.0 / (COOLDOWN_BODY as f32);
        for n in &mut self.nodes {
            let f = ((n.hit_cooldown as f32) * inv_cd * 10.0).min(1.0);
            let inv = 1.0 - f;
            n.render_color[0] = n.base_color[0] * inv + f;
            n.render_color[1] = n.base_color[1] * inv + f * 0.1;
            n.render_color[2] = n.base_color[2] * inv + f * 0.1;
            n.render_color[3] = n.base_color[3];
        }

        if self.hit_grace > 0 {
            self.hit_grace -= 1;
        }
        if self.took_hit {
            self.combo = 0;
            if ANTI_STUCK_CONTACTS {
                self.hit_grace = HIT_GRACE_TICKS;
            }
        } else if self.dealt_hit {
            self.combo += 1;
        }

        self.spin_phase += 0.03;
        if self.spin_phase > 1.0 {
            self.spin_phase -= 1.0;
        }
    }

    /// Tick completo de física do stickman.
    pub fn step_physics(&mut self, mut dt: f32) {
        if self.is_shadow {
            dt *= 10.0;
        }
        if dt > PHYSICS_STEP_DT {
            dt = PHYSICS_STEP_DT;
        }

        self.dealt_hit = false;
        self.took_hit = false;

        // Aplica impulso pendente no prev da cabeça
        self.nodes[self.head_idx].prev = self.nodes[self.head_idx].prev.add(self.pending_impulse);
        self.pending_impulse = Vec3::ZERO;

        // Se nocauteado: desbota lentamente para cinza (`c * 0.995 + 0.0035`)
        let is_ko = self.is_ko();
        if is_ko {
            for n in &mut self.nodes {
                n.damage = KO_DAMAGE_THRESHOLD;
                n.base_color[0] = n.base_color[0] * 0.995 + 0.0035;
                n.base_color[1] = n.base_color[1] * 0.995 + 0.0035;
                n.base_color[2] = n.base_color[2] * 0.995 + 0.0035;
            }
        }

        // Decrementa cooldowns de hit
        for n in &mut self.nodes {
            if n.hit_cooldown > 0 {
                n.hit_cooldown -= 1;
            }
        }

        // Integração Verlet de todos os nós
        let scale = dt * 60.0;
        for n in &mut self.nodes {
            let (next, prev) = verlet_step(n.pos, n.prev, scale);
            n.pos = next;
            n.prev = prev;
        }

        // 5 iterações do solver de constraints (ossos + molas de postura)
        let is_limp = is_ko || self.nodes[self.head_idx].hit_cooldown > 0;
        for _ in 0..CONSTRAINT_ITERS {
            for c in &self.constraints {
                solve_distance_constraint(&mut self.nodes, c, is_limp);
            }
        }

        // Clampa nós à arena com restituição 0.7
        for n in &mut self.nodes {
            clamp_node_to_arena(n);
        }

        // Atualiza armas físicas
        for w in &mut self.weapons {
            w.update(dt, &mut self.nodes);
        }

        // Atualiza fita da bandana
        self.update_scarf(scale);

        // Grava snapshot no ring buffer de replay (600 frames)
        self.record_replay_frame();
    }

    fn update_scarf(&mut self, scale: f32) {
        let head = self.nodes[self.head_idx].pos;
        let neck = self.nodes[self.torso_start].pos;
        let r = self.nodes[self.head_idx].radius;

        let mut up = head.sub(neck).normalized();
        if up.len_sq() < 1e-4 {
            up = Vec3::new(0.0, 1.0, 0.0);
        }
        // Vetor perpendicular à direita do pescoço (garante eixo consistente!)
        let mut right = Vec3::new(up.y, -up.x, 0.0);
        if right.x < 0.0 {
            right = right.scale(-1.0);
        }
        let back_dir = right.scale(-self.facing);
        let knot = head.add(back_dir.scale(r * 0.90)).add(up.scale(r * 0.14));

        // Ponta superior (mais longa e esvoaçante!)
        step_scarf_ribbon(
            &mut self.scarf_a_pts,
            &mut self.scarf_a_prev,
            knot,
            back_dir,
            up,
            r * 0.56,
            scale,
            0.055,
            0.014,
            self.spin_phase,
        );
        // Ponta inferior (levemente mais curta, abre em ângulo abaixo da superior!)
        step_scarf_ribbon(
            &mut self.scarf_b_pts,
            &mut self.scarf_b_prev,
            knot.sub(up.scale(r * 0.14)),
            back_dir,
            up,
            r * 0.46,
            scale,
            0.042,
            -0.022,
            self.spin_phase + 0.37,
        );
    }

    fn record_replay_frame(&mut self) {
        let frame = ReplayFrame {
            node_pos: self.nodes.iter().map(|n| n.pos).collect(),
            node_prev: self.nodes.iter().map(|n| n.prev).collect(),
            node_color: self.nodes.iter().map(|n| n.render_color).collect(),
            node_hit_cooldown: self.nodes.iter().map(|n| n.hit_cooldown).collect(),
            node_damage: self.nodes.iter().map(|n| n.damage).collect(),
            spin_phase: self.spin_phase,
            facing: self.facing,
            scarf_a: self.scarf_a_pts.clone(),
            scarf_b: self.scarf_b_pts.clone(),
            weapons: self.weapons.clone(),
        };
        if self.replay.len() < REPLAY_CAPACITY {
            self.replay.push(frame);
            self.replay_head = self.replay.len() - 1;
            self.replay_len = self.replay.len();
        } else {
            self.replay_head = (self.replay_head + 1) % REPLAY_CAPACITY;
            self.replay[self.replay_head] = frame;
            self.replay_len = REPLAY_CAPACITY;
        }
    }

    /// Restaura o estado físico vivo a partir de um frame do replay.
    pub fn restore_from_replay(&mut self, steps_back: usize) {
        let Some(frame) = self.replay_frame_at(steps_back).cloned() else {
            return;
        };
        for (i, n) in self.nodes.iter_mut().enumerate() {
            if i < frame.node_pos.len() {
                n.pos = frame.node_pos[i];
                n.prev = frame.node_prev[i];
                n.render_color = frame.node_color[i];
                n.hit_cooldown = frame.node_hit_cooldown[i];
                n.damage = frame.node_damage[i];
                n.hit_event = 0;
            }
        }
        self.spin_phase = frame.spin_phase;
        self.facing = frame.facing;
        if frame.scarf_a.len() == self.scarf_a_pts.len() {
            self.scarf_a_pts = frame.scarf_a.clone();
            self.scarf_a_prev = frame.scarf_a;
        }
        if frame.scarf_b.len() == self.scarf_b_pts.len() {
            self.scarf_b_pts = frame.scarf_b.clone();
            self.scarf_b_prev = frame.scarf_b;
        }
        self.weapons = frame.weapons;
        // Discard the abandoned future and normalize a ring that wrapped.
        if steps_back > 0 {
            let len=self.replay_len;
            self.replay.rotate_left((self.replay_head+1)%len);
            self.replay.truncate(len-steps_back.min(len-1));
            self.replay_len=self.replay.len();
            self.replay_head=self.replay_len-1;
        }
        self.update_aabb();
    }

    /// Retorna snapshot de `steps_back` frames atrás no ring buffer (para motion blur e replay).
    pub fn replay_frame_at(&self, steps_back: usize) -> Option<&ReplayFrame> {
        if self.replay_len == 0 {
            return None;
        }
        let off = steps_back.min(self.replay_len - 1);
        let idx = (self.replay_head + self.replay_len - off) % self.replay_len;
        self.replay.get(idx)
    }
}

/// Autocolisão dos nós de um personagem.
/// SÓ É EXECUTADA QUANDO O STICKMAN ESTÁ NOCAUTEADO (`is_ko()`), nunca enquanto está vivo!
pub fn self_collide_if_ko(p: &mut Puppet) {
    if !p.is_ko() {
        return;
    }
    let n = p.nodes.len();
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let diff = p.nodes[i].pos.sub(p.nodes[j].pos);
            let dist = diff.len();
            let min_dist = (p.nodes[j].radius + p.nodes[i].radius) * COLLISION_RADIUS_SCALE;
            if dist < min_dist {
                let dir = if dist > 0.0 {
                    diff.scale(1.0 / dist)
                } else {
                    diff
                };
                let push = (dist - min_dist) * 0.5; // negativo
                let corr = dir.scale(push);
                p.nodes[i].pos = p.nodes[i].pos.sub(corr);
                p.nodes[j].pos = p.nodes[j].pos.add(corr);
            }
        }
    }
}

/// Avalia as colisões do primeiro personagem contra o segundo.
/// A ordem dos personagens interfere no resultado.
pub fn collide_puppets_directional(
    a1: &mut Puppet,
    a2: &mut Puppet,
    combat_active: bool,
    kb_scale: f32,
    slowmo_enabled: bool,
) {
    if !a1.overlaps_aabb(a2) {
        return;
    }

    let same_team = a2.team == a1.team;
    let mut mult_for_a2 = a2.damage_mult as f32;
    let mut mult_for_a1 = a1.damage_mult as f32;
    if a2.combo > 1 {
        mult_for_a1 *= 1.0 + ((a2.combo - 1) as f32) * 0.5;
    }
    if a1.combo > 1 {
        mult_for_a2 *= 1.0 + ((a1.combo - 1) as f32) * 0.5;
    }

    let kb_norm = if slowmo_enabled {
        KNOCKBACK_NORMAL_SLOWMO
    } else {
        KNOCKBACK_NORMAL_FAST
    };
    let kb_clash = if slowmo_enabled {
        KNOCKBACK_CLASH_SLOWMO
    } else {
        KNOCKBACK_CLASH_FAST
    };

    let kb_a2 = (if a2.is_shadow { KNOCKBACK_SHADOW_HIT } else { kb_norm }) * kb_scale;
    let kb_a1 = (if a1.is_shadow { KNOCKBACK_SHADOW_HIT } else { kb_norm }) * kb_scale;
    let clash_a2 = (if a2.is_shadow { KNOCKBACK_SHADOW_CLASH } else { kb_clash }) * kb_scale;
    let clash_a1 = (if a1.is_shadow { KNOCKBACK_SHADOW_CLASH } else { kb_clash }) * kb_scale;

    let n2_len = a2.nodes.len();
    let n1_len = a1.nodes.len();
    let a1_grace = ANTI_STUCK_CONTACTS && a1.hit_grace > 0;
    let a2_grace = ANTI_STUCK_CONTACTS && a2.hit_grace > 0;

    for i2 in 0..n2_len {
        for i1 in 0..n1_len {
            let p2 = a2.nodes[i2].pos;
            let p1 = a1.nodes[i1].pos;
            let diff = p2.sub(p1);
            let dist = diff.len();
            let min_dist =
                (a2.nodes[i2].radius + a1.nodes[i1].radius) * COLLISION_RADIUS_SCALE;
            if min_dist <= dist {
                continue;
            }

            let dir = if dist > 0.0 {
                diff.scale(1.0 / dist)
            } else {
                diff
            };
            let mid = p1.add(p2.sub(p1).scale(0.5));

            if same_team
                || a2.nodes[i2].damage >= KO_DAMAGE_THRESHOLD
                || a1.nodes[i1].damage >= KO_DAMAGE_THRESHOLD
            {
                separate_soft(&mut a2.nodes[i2], &mut a1.nodes[i1], dir, dist, min_dist);
                continue;
            }

            if !combat_active {
                a2.nodes[i2].prev = p2.sub(dir.scale(clash_a2));
                a1.nodes[i1].prev = p1.add(dir.scale(clash_a1));
                a1.nodes[i1].hit_pos = mid;
                a1.nodes[i1].hit_event = 3;
                continue;
            }

            let k2 = a2.nodes[i2].kind;
            let k1 = a1.nodes[i1].kind;
            let a2_head_cd = a2.nodes[0].hit_cooldown;
            let a1_head_cd = a1.nodes[0].hit_cooldown;

            if k2 != NodeKind::Body {
                if k1 != NodeKind::Body {
                    if k2 == NodeKind::Head {
                        if k1 == NodeKind::Head {
                            if a2_head_cd == 0 && a1_head_cd == 0 && !a1_grace && !a2_grace {
                                a2.nodes[i2].prev = p2.sub(dir.scale(kb_a2));
                                a1.nodes[i1].prev = p1.add(dir.scale(kb_a1));
                                if a2.nodes[i2].hit_cooldown == 0 {
                                    a2.nodes[i2].damage += (DAMAGE_HEAD as f32 * mult_for_a2) as i32;
                                    a2.took_hit = true;
                                    a1.dealt_hit = true;
                                }
                                if a1.nodes[i1].hit_cooldown == 0 {
                                    a1.nodes[i1].damage += (DAMAGE_HEAD as f32 * mult_for_a1) as i32;
                                    a2.dealt_hit = true;
                                    a1.took_hit = true;
                                }
                                a2.nodes[i2].hit_cooldown = COOLDOWN_HEAD;
                                a1.nodes[i1].hit_cooldown = COOLDOWN_HEAD;
                                a2.nodes[i2].hit_pos = mid;
                                a2.nodes[i2].hit_event = 1;
                            } else {
                                separate_soft(&mut a2.nodes[i2], &mut a1.nodes[i1], dir, dist, min_dist);
                            }
                        } else if a1_head_cd == 0 && !a2_grace {
                            // a2 = Head atingida por a1 = Limb
                            a2.nodes[i2].prev = p2.sub(dir.scale(kb_a2));
                            a1.nodes[i1].prev = p1.add(dir.scale(kb_a1));
                            if a2.nodes[i2].hit_cooldown == 0 {
                                a2.nodes[i2].damage += (DAMAGE_HEAD as f32 * mult_for_a2) as i32;
                                a2.took_hit = true;
                                a1.dealt_hit = true;
                            }
                            a2.nodes[i2].hit_cooldown = COOLDOWN_HEAD;
                            a2.nodes[i2].hit_pos = mid;
                            a2.nodes[i2].hit_event = 1;
                        } else {
                            separate_soft(&mut a2.nodes[i2], &mut a1.nodes[i1], dir, dist, min_dist);
                        }
                    } else if k1 == NodeKind::Limb {
                        // Limb vs Limb -> CLASH!
                        a2.nodes[i2].prev = p2.sub(dir.scale(clash_a2));
                        a1.nodes[i1].prev = p1.add(dir.scale(clash_a1));
                        a1.nodes[i1].hit_pos = mid;
                        a1.nodes[i1].hit_event = 3;
                    }
                } else {
                    // a2 != Body, a1 == Body
                    if a1_head_cd != 0 || a1_grace {
                        separate_soft(&mut a2.nodes[i2], &mut a1.nodes[i1], dir, dist, min_dist);
                    } else {
                        a2.nodes[i2].prev = p2.sub(dir.scale(kb_a2));
                        a1.nodes[i1].prev = p1.add(dir.scale(kb_a1));
                        if a1.nodes[i1].hit_cooldown == 0 {
                            a1.nodes[i1].damage += (DAMAGE_BODY as f32 * mult_for_a1) as i32;
                            a2.dealt_hit = true;
                            a1.took_hit = true;
                        }
                        a1.nodes[i1].hit_cooldown = COOLDOWN_BODY;
                        a1.nodes[i1].hit_pos = mid;
                        a1.nodes[i1].hit_event = 2;
                    }
                }
            } else {
                // a2 == Body
                if k1 == NodeKind::Body || a1_head_cd != 0 || a2_grace {
                    separate_soft(&mut a2.nodes[i2], &mut a1.nodes[i1], dir, dist, min_dist);
                } else {
                    a2.nodes[i2].prev = p2.sub(dir.scale(kb_a2));
                    a1.nodes[i1].prev = p1.add(dir.scale(kb_a1));
                    if a2.nodes[i2].hit_cooldown == 0 {
                        a2.nodes[i2].damage += (DAMAGE_BODY as f32 * mult_for_a2) as i32;
                        a1.dealt_hit = true;
                        a2.took_hit = true;
                    }
                    a2.nodes[i2].hit_cooldown = COOLDOWN_BODY;
                    a2.nodes[i2].hit_pos = mid;
                    a2.nodes[i2].hit_event = 2;
                }
            }
        }
    }
}

#[inline]
fn separate_soft(n2: &mut PhysNode, n1: &mut PhysNode, dir: Vec3, dist: f32, min_dist: f32) {
    let push = (dist - min_dist) * 0.5; // negativo
    let corr = dir.scale(push);
    n2.pos = n2.pos.sub(corr);
    n1.pos = n1.pos.add(corr);
}

#[allow(clippy::too_many_arguments)]
fn step_scarf_ribbon(
    pts: &mut [Vec3],
    prevs: &mut [Vec3],
    anchor: Vec3,
    back_dir: Vec3,
    up_dir: Vec3,
    seg_len: f32,
    scale: f32,
    wind_back: f32,
    lift: f32,
    phase: f32,
) {
    if pts.len() < 2 {
        return;
    }
    pts[0] = anchor;
    prevs[0] = anchor;
    for i in 1..pts.len() {
        let cur = pts[i];
        let prev = prevs[i];
        let flutter = ((phase * std::f32::consts::TAU * 2.0) + i as f32 * 0.9).sin() * 0.018;
        let wind = back_dir
            .scale(wind_back)
            .add(up_dir.scale(lift + flutter));
        let vx = (cur.x - prev.x) * 0.88 + wind.x;
        let vy = (cur.y - prev.y) * 0.88 + wind.y - 0.016;
        let next = Vec3::new(cur.x + vx * scale, cur.y + vy * scale, 0.0);
        prevs[i] = Vec3::new(next.x - vx, next.y - vy, 0.0);
        pts[i] = next;
    }
    for _ in 0..4 {
        pts[0] = anchor;
        for i in 0..(pts.len() - 1) {
            let d = pts[i + 1].sub(pts[i]);
            let len = d.len();
            if len > 1e-5 {
                pts[i + 1] = pts[i].add(d.scale(seg_len / len));
            }
        }
    }
}
