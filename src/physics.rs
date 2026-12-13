//! Física Verlet, restrições de distância e colisões.

use crate::constants::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn len_sq(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    #[inline]
    pub fn len(self) -> f32 {
        self.len_sq().sqrt()
    }

    #[inline]
    pub fn normalized(self) -> Self {
        let l = self.len();
        if l > 1e-6 {
            self.scale(1.0 / l)
        } else {
            Self::ZERO
        }
    }
}

/// Tipo do nó físico.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Body = 0,   // Tronco e segmentos internos (dano base 1)
    Limb = 1,   // Mãos e pés (extremidades de ataque / clash)
    Head = 2,   // Cabeça (ponto vital, dano base 10)
}

/// Estado de um nó da simulação.
#[derive(Clone, Copy, Debug)]
pub struct PhysNode {
    pub prev: Vec3,
    pub pos: Vec3,
    pub radius: f32,
    pub base_color: [f32; 4],
    pub render_color: [f32; 4],
    pub kind: NodeKind,
    pub hit_cooldown: i32,
    pub damage: i32,
    pub hit_event: i32,
    pub hit_pos: Vec3,
}

impl PhysNode {
    pub fn new(pos: Vec3, radius: f32, color: [f32; 4], kind: NodeKind) -> Self {
        Self {
            prev: pos,
            pos,
            radius,
            base_color: color,
            render_color: color,
            kind,
            hit_cooldown: 0,
            damage: 0,
            hit_event: 0,
            hit_pos: Vec3::ZERO,
        }
    }
}

/// Restrição de distância (`16 bytes` no original).
#[derive(Clone, Copy, Debug)]
pub struct DistanceConstraint {
    pub a: usize,
    pub b: usize,
    pub rest_len: f32,
    pub is_posture: bool, // false = osso estrutural (0.5), true = mola de postura (0.002)
}

/// Segmento visual estrutural (`12 bytes` no original).
#[derive(Clone, Copy, Debug)]
pub struct BoneVisual {
    pub a: usize,
    pub b: usize,
    #[allow(dead_code)]
    pub group: u8, // 0=torso/head, 1=arm_r, 2=leg_l, 3=arm_l, 4=leg_r
}

/// Integração Verlet exata.
#[inline]
pub fn verlet_step(curr: Vec3, prev: Vec3, scale: f32) -> (Vec3, Vec3) {
    let vx = curr.x - prev.x;
    let vy = curr.y - prev.y;
    let vz = curr.z - prev.z;

    let nvx = vx + (vx * DRAG_FACTOR) * ACCEL_SCALE;
    let nvy = vy + (vy * DRAG_FACTOR + GRAVITY_Y) * ACCEL_SCALE;
    let nvz = vz + (vz * DRAG_FACTOR) * ACCEL_SCALE;

    let next_x = curr.x + nvx * scale;
    let next_y = curr.y + nvy * scale;
    let next_z = curr.z + nvz * scale;

    let next = Vec3::new(next_x, next_y, next_z);
    let new_prev = Vec3::new(next_x - nvx, next_y - nvy, next_z - nvz);
    (next, new_prev)
}

/// Solver de restrição de distância exato.
#[inline]
pub fn solve_distance_constraint(
    nodes: &mut [PhysNode],
    c: &DistanceConstraint,
    is_limp: bool,
) {
    let stiffness = if c.is_posture {
        let mult = if is_limp { LIMP_POSTURE_MULT } else { 1.0 };
        mult * POSTURE_STIFFNESS
    } else {
        BONE_STIFFNESS
    };

    let pa = nodes[c.a].pos;
    let pb = nodes[c.b].pos;
    let diff = pb.sub(pa);
    let dist = diff.len();
    let delta = (c.rest_len - dist) * stiffness;

    let dir = if dist > 0.0 {
        diff.scale(1.0 / dist)
    } else {
        diff
    };

    let corr = dir.scale(delta);
    nodes[c.a].pos = nodes[c.a].pos.sub(corr);
    nodes[c.b].pos = nodes[c.b].pos.add(corr);
}

/// Clamping de ponto/esfera contra os 4 limites da arena com rebote.
#[inline]
pub fn clamp_node_to_arena(node: &mut PhysNode) {
    let r = node.radius;
    if node.pos.x - r < ARENA_MIN_X {
        let vx = node.pos.x - node.prev.x;
        node.pos.x = ARENA_MIN_X + r;
        node.prev.x = node.pos.x + vx * WALL_BOUNCE;
    }
    if node.pos.y + r > ARENA_MAX_Y {
        let vy = node.pos.y - node.prev.y;
        node.pos.y = ARENA_MAX_Y - r;
        node.prev.y = node.pos.y + vy * WALL_BOUNCE;
    }
    if node.pos.x + r > ARENA_MAX_X {
        let vx = node.pos.x - node.prev.x;
        node.pos.x = ARENA_MAX_X - r;
        node.prev.x = node.pos.x + vx * WALL_BOUNCE;
    }
    if node.pos.y - r < ARENA_MIN_Y {
        let vy = node.pos.y - node.prev.y;
        node.pos.y = ARENA_MIN_Y + r;
        node.prev.y = node.pos.y + vy * WALL_BOUNCE;
    }
}

/// Clamping simples de ponto (armas/cordas) contra os 4 limites da arena.
#[inline]
pub fn clamp_point_to_arena(p: &mut Vec3) {
    if p.x < ARENA_MIN_X {
        p.x = ARENA_MIN_X;
    }
    if p.y > ARENA_MAX_Y {
        p.y = ARENA_MAX_Y;
    }
    if p.x > ARENA_MAX_X {
        p.x = ARENA_MAX_X;
    }
    if p.y < ARENA_MIN_Y {
        p.y = ARENA_MIN_Y;
    }
}
