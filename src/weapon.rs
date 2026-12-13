//! Simulação das relíquias com integração Verlet.

use crate::constants::*;
use crate::physics::{clamp_point_to_arena, verlet_step, NodeKind, PhysNode, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponKind {
    None = 0,
    Chain = 1,
    Whip = 2,
    Nunchaku = 3,
    Sword = 4,
    Staff = 5,
    #[allow(dead_code)] // Legacy visual, excluded from the relic pool.
    Flag = 6,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponPoint {
    pub pos: Vec3,
    pub prev: Vec3,
}

#[derive(Clone, Debug)]
pub struct Weapon {
    pub kind: WeaponKind,
    pub anchor_hand: usize,
    pub anchor_forearm: usize,
    pub points: Vec<WeaponPoint>,
    pub seg_lengths: Vec<f32>,
    #[allow(dead_code)]
    pub is_chain: bool,
    pub is_nunchaku: bool,
    pub angular_stiff: bool,
    pub nunchaku_chain_links: usize,
}

impl Weapon {
    pub fn build(kind: WeaponKind, hand_idx: usize, forearm_idx: usize, nodes: &[PhysNode]) -> Option<Self> {
        let head_r = nodes[0].radius;
        match kind {
            WeaponKind::None => None,
            WeaponKind::Chain => Some(Self::new_rope(
                kind,
                hand_idx,
                forearm_idx,
                10,
                head_r * 0.5,
                true,
                nodes,
            )),
            WeaponKind::Whip => Some(Self::new_rope(
                kind,
                hand_idx,
                forearm_idx,
                40,
                head_r * 0.25,
                false,
                nodes,
            )),
            WeaponKind::Sword => Some(Self::new_rope(
                kind,
                hand_idx,
                forearm_idx,
                4,
                head_r * 0.95,
                false,
                nodes,
            )),
            WeaponKind::Staff => Some(Self::new_rope(
                kind,
                hand_idx,
                forearm_idx,
                5,
                head_r * 1.05,
                false,
                nodes,
            )),
            WeaponKind::Flag => Some(Self::new_rope(
                kind,
                hand_idx,
                forearm_idx,
                14,
                head_r * 0.6,
                false,
                nodes,
            )),
            WeaponKind::Nunchaku => Some(Self::new_nunchaku(
                hand_idx,
                forearm_idx,
                10,
                head_r * 3.0,
                nodes,
            )),
        }
    }

    /// Construtor (Chain / Whip / Sword / Flag).
    fn new_rope(
        kind: WeaponKind,
        hand_idx: usize,
        forearm_idx: usize,
        segments: usize,
        seg_len: f32,
        is_chain: bool,
        nodes: &[PhysNode],
    ) -> Self {
        let count = segments + 2;
        let hand = nodes[hand_idx].pos;
        let dir = hand.sub(nodes[forearm_idx].pos).normalized();
        let dir = if dir.len_sq() < 1e-6 { Vec3::new(1.0, 0.0, 0.0) } else { dir };

        let mut points = Vec::with_capacity(count);
        let mut cur = hand;
        points.push(WeaponPoint { pos: cur, prev: cur });
        for _ in 1..count {
            cur = cur.add(dir.scale(seg_len));
            points.push(WeaponPoint { pos: cur, prev: cur });
        }
        let seg_lengths = vec![seg_len; count];

        Self {
            kind,
            anchor_hand: hand_idx,
            anchor_forearm: forearm_idx,
            points,
            seg_lengths,
            is_chain,
            is_nunchaku: false,
            angular_stiff: !is_chain,
            nunchaku_chain_links: 0,
        }
    }

    /// Construtor (Nunchaku: 2 bastões + `chain_links` elos).
    fn new_nunchaku(
        hand_idx: usize,
        forearm_idx: usize,
        chain_links: usize,
        rod_len: f32,
        nodes: &[PhysNode],
    ) -> Self {
        let count = chain_links + 3; // handle(0->1) + chain_links + tip rod
        let hand = nodes[hand_idx].pos;
        let dir = hand.sub(nodes[forearm_idx].pos).normalized();
        let dir = if dir.len_sq() < 1e-6 { Vec3::new(1.0, 0.0, 0.0) } else { dir };

        let mut points = Vec::with_capacity(count);
        let mut seg_lengths = vec![0.0; count];
        let mut cur = hand;
        points.push(WeaponPoint { pos: cur, prev: cur });
        seg_lengths[0] = rod_len;

        cur = cur.add(dir.scale(rod_len));
        points.push(WeaponPoint { pos: cur, prev: cur });

        let link_len = (rod_len * 0.5) / (chain_links.max(1) as f32);
        for i in 1..=chain_links {
            seg_lengths[i] = link_len;
            cur = cur.add(dir.scale(link_len));
            points.push(WeaponPoint { pos: cur, prev: cur });
        }

        seg_lengths[chain_links + 1] = rod_len;
        cur = cur.add(dir.scale(rod_len));
        points.push(WeaponPoint { pos: cur, prev: cur });

        Self {
            kind: WeaponKind::Nunchaku,
            anchor_hand: hand_idx,
            anchor_forearm: forearm_idx,
            points,
            seg_lengths,
            is_chain: true,
            is_nunchaku: true,
            angular_stiff: false,
            nunchaku_chain_links: chain_links,
        }
    }

    /// Constraint simétrica 50/50.
    #[inline]
    fn solve_sym(p1: &mut Vec3, p2: &mut Vec3, rest: f32) {
        let diff = p1.sub(*p2);
        let d = diff.len();
        if d > 1e-6 {
            let k = ((rest - d) * 0.5) / d;
            let corr = diff.scale(k);
            *p1 = p1.add(corr);
            *p2 = p2.sub(corr);
        }
    }

    /// Constraint assimétrica, usada para ancorar a arma na mão (`w = 0.1`).
    #[inline]
    fn solve_asym(p1: &mut Vec3, p2: &mut Vec3, rest: f32, w2: f32) {
        let diff = p1.sub(*p2);
        let d = diff.len();
        if d > 1e-6 {
            let dir = diff.scale(1.0 / d);
            let err = rest - d;
            let c2 = dir.scale(err * w2);
            let c1 = dir.scale(err * (1.0 - w2));
            *p2 = p2.sub(c2);
            *p1 = p1.add(c1);
        }
    }

    /// Constraint de rigidez angular, usada em Whip / Sword / Flag.
    #[inline]
    fn solve_angular(p1: Vec3, p2: Vec3, p3: &mut Vec3, stiff: f32, rest: f32) {
        let dir = p2.sub(p1).normalized();
        let target = p2.add(dir.scale(rest));
        let delta = target.sub(*p3);
        *p3 = p3.add(delta.scale(stiff));
    }

    /// Atualização física completa.
    pub fn update(&mut self, dt: f32, nodes: &mut [PhysNode]) {
        let scale = (dt * 60.0).min(1.0);
        let n = self.points.len();
        if n <= 2 {
            return;
        }

        // Integra nós livres 2..n
        for pt in &mut self.points[2..n] {
            let (next, prev) = verlet_step(pt.pos, pt.prev, scale);
            pt.pos = next;
            pt.prev = prev;
        }

        let hand_pos = nodes[self.anchor_hand].pos;
        let forearm_pos = nodes[self.anchor_forearm].pos;
        let grip_vec = hand_pos.sub(forearm_pos);
        let grip_dir = grip_vec.normalized();

        // 50 iterações de constraint como no original!
        for _ in 0..50 {
            for i in 1..(n - 1) {
                let rest = self.seg_lengths[i];
                let (left, right) = self.points.split_at_mut(i + 1);
                Self::solve_sym(&mut left[i].pos, &mut right[0].pos, rest);
            }
            let mut hpos = nodes[self.anchor_hand].pos;
            Self::solve_asym(&mut self.points[0].pos, &mut hpos, 0.0, 0.1);
            nodes[self.anchor_hand].pos = hpos;

            if self.is_nunchaku {
                let rod = self.seg_lengths[0];
                self.points[1].pos = self.points[0].pos.add(grip_dir.scale(rod));
            } else {
                self.points[1].pos = self.points[0].pos.add(grip_vec);
            }
        }

        // Rigidez angular exata
        // Para o novo Bo Staff (`WeaponKind::Staff`), mantém rigidez alta de bastão sólido de madeira.
        if self.angular_stiff {
            let mut stiff = if self.kind == WeaponKind::Staff { 0.99_f32 } else { 0.9_f32 };
            let decay = if self.kind == WeaponKind::Staff { 0.995_f32 } else { 0.9_f32 };
            for i in 2..n {
                let p1 = self.points[i - 2].pos;
                let p2 = self.points[i - 1].pos;
                let rest = self.seg_lengths[i - 1];
                Self::solve_angular(p1, p2, &mut self.points[i].pos, stiff, rest);
                stiff *= decay;
            }
        }

        // Clampa todos os nós da arma à arena
        for pt in &mut self.points {
            clamp_point_to_arena(&mut pt.pos);
        }
    }

    /// Colisão da arma contra um lutador alvo.
    pub fn collide_fighter(
        &mut self,
        target_nodes: &mut [PhysNode],
        target_damage_mult: i32,
        target_is_ko: bool,
        same_team_or_grace: bool,
    ) -> bool {
        if same_team_or_grace {
            return false;
        }
        let mut hit_any = false;
        for pt in &mut self.points {
            let vel = pt.pos.sub(pt.prev);
            let vel_sq = vel.len_sq();

            for node in target_nodes.iter_mut() {
                let diff = pt.pos.sub(node.pos);
                let dist = diff.len();
                if dist < node.radius && dist > 1e-6 {
                    let dir = diff.scale(1.0 / dist);
                    pt.pos = node.pos.add(dir.scale(node.radius));
                    pt.prev = pt.pos;

                    if vel_sq > WEAPON_HIT_VEL_SQ && !target_is_ko {
                        node.prev = node.pos.sub(vel);
                        if node.kind == NodeKind::Head {
                            if node.hit_cooldown == 0 {
                                node.damage += DAMAGE_HEAD * target_damage_mult;
                                node.hit_event = 1;
                                hit_any = true;
                            }
                            node.hit_cooldown = COOLDOWN_HEAD;
                        } else {
                            if node.hit_cooldown == 0 {
                                node.damage += DAMAGE_BODY * target_damage_mult;
                                node.hit_event = 2;
                                hit_any = true;
                            }
                            node.hit_cooldown = COOLDOWN_BODY;
                        }
                        node.hit_pos = pt.pos;
                    }
                }
            }
        }
        hit_any
    }
}
