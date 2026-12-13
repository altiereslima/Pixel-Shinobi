//! Parâmetros da simulação, dos personagens e da arena.

// ---------------------------------------------------------------------------
// Temporização e Física Verlet
// ---------------------------------------------------------------------------
pub const SIM_TICK_DT: f32 = 1.0 / 70.0;
pub const PHYSICS_STEP_DT: f32 = 1.0 / 60.0;
pub const HITSTOP_TICKS: i32 = 7;          // Sleep(100ms) ~ 7 ticks a 70 Hz
pub const GRAVITY_Y: f32 = -0.2;
pub const DRAG_FACTOR: f32 = -0.05;
pub const ACCEL_SCALE: f32 = 0.1;
pub const WALL_BOUNCE: f32 = 0.7;

// ---------------------------------------------------------------------------
// Topologia do Stickman
// ---------------------------------------------------------------------------
pub const HEAD_NODES: usize = 1;
pub const LEG_NODES: usize = 3;
pub const ARM_NODES: usize = 3;
pub const TORSO_NODES: usize = 4;
pub const NODE_SPACING_MULT: f32 = 2.0;
pub const BODY_RADIUS_RATIO: f32 = 0.5;
pub const HEAD_SPAWN_Y_MULT: f32 = 7.0;

// ---------------------------------------------------------------------------
// Constraints
// ---------------------------------------------------------------------------
pub const CONSTRAINT_ITERS: usize = 5;
pub const BONE_STIFFNESS: f32 = 0.5;
pub const POSTURE_STIFFNESS: f32 = 0.002;
pub const LIMP_POSTURE_MULT: f32 = 0.05;   // multiplicador quando stunned ou KO

// ---------------------------------------------------------------------------
// Combate, Colisão e Dano
// ---------------------------------------------------------------------------
pub const COLLISION_RADIUS_SCALE: f32 = 0.9;
pub const KNOCKBACK_NORMAL_SLOWMO: f32 = 30.0;
pub const KNOCKBACK_NORMAL_FAST: f32 = 15.0;
pub const KNOCKBACK_CLASH_SLOWMO: f32 = 10.0;
pub const KNOCKBACK_CLASH_FAST: f32 = 5.0;
pub const KNOCKBACK_SHADOW_HIT: f32 = 20.0;
pub const KNOCKBACK_SHADOW_CLASH: f32 = 7.0;

pub const COOLDOWN_HEAD: i32 = 160;
pub const COOLDOWN_BODY: i32 = 140;
pub const KO_DAMAGE_THRESHOLD: i32 = 100;

// ---------------------------------------------------------------------------
// Contatos consecutivos do mesmo choque podem empurrar o personagem,
// mas só o primeiro aplica dano, aumenta o combo e pausa a ação.
pub const ANTI_STUCK_CONTACTS: bool = true;
pub const HIT_GRACE_TICKS: i32 = 15; // ~0,21 s de colisão a 70 Hz
pub const DAMAGE_HEAD: i32 = 10;
pub const DAMAGE_BODY: i32 = 1;
pub const WEAPON_HIT_VEL_SQ: f32 = 9.0;

// ---------------------------------------------------------------------------
// Limites da Arena e Câmera Ortográfica
// ---------------------------------------------------------------------------
pub const ARENA_MIN_X: f32 = -90.0;
pub const ARENA_MAX_Y: f32 = 95.0;
pub const ARENA_MAX_X: f32 = 90.0;
pub const ARENA_MIN_Y: f32 = -0.5;

pub const CAM_LEFT: f32 = -100.0;
pub const CAM_TOP: f32 = 100.0;
pub const CAM_RIGHT: f32 = 100.0;
pub const CAM_BOTTOM: f32 = -10.0;

pub const REPLAY_CAPACITY: usize = 600;

// ---------------------------------------------------------------------------
// Tamanhos, Força de Controle e Slow-Mo
// ---------------------------------------------------------------------------
pub const SLOWMO_MIN_SCALE: f32 = 0.1;
pub const SIZE_RADII: [f32; 3] = [1.5, 2.5, 3.5];             // Small, Medium, Large
pub const CONTROL_FORCE_BY_SIZE: [f32; 3] = [0.6, 0.71, 1.0];
pub const MAX_DAMAGE_MULT: i32 = 5;
pub const INTRO_GRACE_SECS: f32 = 4.0;
