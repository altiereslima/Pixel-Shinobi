//! Leitura de controles Xbox e PlayStation no Windows.

#[cfg(target_os = "windows")]
use std::ffi::c_void;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerStyle {
    Xbox,
    PlayStation,
}

impl ControllerStyle {
    pub fn name(self) -> &'static str {
        match self {
            ControllerStyle::Xbox => "XBOX",
            ControllerStyle::PlayStation => "PLAYSTATION",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            ControllerStyle::Xbox => ControllerStyle::PlayStation,
            ControllerStyle::PlayStation => ControllerStyle::Xbox,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XInputGamepad {
    buttons: u16,
    left_trigger: u8,
    right_trigger: u8,
    thumb_lx: i16,
    thumb_ly: i16,
    thumb_rx: i16,
    thumb_ry: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XInputState {
    packet_number: u32,
    gamepad: XInputGamepad,
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
struct JoyInfoEx {
    dw_size: u32,
    dw_flags: u32,
    dw_xpos: u32,
    dw_ypos: u32,
    dw_zpos: u32,
    dw_rpos: u32,
    dw_upos: u32,
    dw_vpos: u32,
    dw_buttons: u32,
    dw_button_number: u32,
    dw_pov: u32,
    dw_reserved1: u32,
    dw_reserved2: u32,
}

#[cfg(target_os = "windows")]
impl Default for JoyInfoEx {
    fn default() -> Self {
        Self {
            dw_size: std::mem::size_of::<JoyInfoEx>() as u32,
            dw_flags: JOY_RETURNALL,
            dw_xpos: 32768,
            dw_ypos: 32768,
            dw_zpos: 32768,
            dw_rpos: 32768,
            dw_upos: 32768,
            dw_vpos: 32768,
            dw_buttons: 0,
            dw_button_number: 0,
            dw_pov: 0xFFFF,
            dw_reserved1: 0,
            dw_reserved2: 0,
        }
    }
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct JoyCapsA {
    w_mid: u16,
    w_pid: u16,
    sz_pname: [u8; 32],
    w_xmin: u32,
    w_xmax: u32,
    w_ymin: u32,
    w_ymax: u32,
    w_zmin: u32,
    w_zmax: u32,
    w_num_buttons: u32,
    w_period_min: u32,
    w_period_max: u32,
    w_rmin: u32,
    w_rmax: u32,
    w_umin: u32,
    w_umax: u32,
    w_vmin: u32,
    w_vmax: u32,
    w_caps: u32,
    w_max_axes: u32,
    w_num_axes: u32,
    w_max_buttons: u32,
    sz_reg_key: [u8; 32],
    sz_oem_vxd: [u8; 260],
}

#[cfg(target_os = "windows")]
const JOY_RETURNALL: u32 = 0x0000_00FF;
#[cfg(target_os = "windows")]
const SONY_VID: u16 = 0x054C;

#[cfg(target_os = "windows")]
type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;
#[cfg(target_os = "windows")]
type JoyGetPosExFn = unsafe extern "system" fn(u32, *mut JoyInfoEx) -> u32;
#[cfg(target_os = "windows")]
type JoyGetDevCapsAFn = unsafe extern "system" fn(usize, *mut JoyCapsA, u32) -> u32;

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
}

const BTN_DPAD_UP: u16 = 0x0001;
const BTN_DPAD_DOWN: u16 = 0x0002;
const BTN_DPAD_LEFT: u16 = 0x0004;
const BTN_DPAD_RIGHT: u16 = 0x0008;
const BTN_START: u16 = 0x0010;
const BTN_BACK: u16 = 0x0020;
const BTN_LB: u16 = 0x0100;
const BTN_RB: u16 = 0x0200;
const BTN_A: u16 = 0x1000;
const BTN_B: u16 = 0x2000;
#[allow(dead_code)]
const BTN_X: u16 = 0x4000;
const BTN_Y: u16 = 0x8000;

#[derive(Clone, Copy, Debug, Default)]
pub struct GamepadSnapshot {
    pub connected: bool,
    pub detected_style: Option<ControllerStyle>,
    pub move_x: f32, // -1..1 (esquerda..direita)
    pub move_y: f32, // -1..1 (baixo..cima)
    pub rewind_held: bool,
    pub forward_held: bool,
    pub confirm_pressed: bool,
    pub back_pressed: bool,
    pub pause_pressed: bool,
    pub left_bumper_pressed: bool,
    pub right_bumper_pressed: bool,
    pub toggle_slowmo_pressed: bool,
    pub next_stage_pressed: bool,
    pub nav_up_pressed: bool,
    pub nav_down_pressed: bool,
    pub nav_left_pressed: bool,
    pub nav_right_pressed: bool,
}

pub struct GamepadPoller {
    #[cfg(target_os = "windows")]
    get_state: Option<XInputGetStateFn>,
    #[cfg(target_os = "windows")]
    joy_get_pos_ex: Option<JoyGetPosExFn>,
    #[cfg(target_os = "windows")]
    joy_get_dev_caps: Option<JoyGetDevCapsAFn>,
    prev_buttons: [u16; 2],
    prev_stick_dir: [(i8, i8); 2],
}

impl GamepadPoller {
    pub fn new() -> Self {
        #[cfg(target_os = "windows")]
        let get_state = unsafe { load_xinput_fn() };
        #[cfg(target_os = "windows")]
        let (joy_get_pos_ex, joy_get_dev_caps) = unsafe { load_winmm_joy_fns() };
        Self {
            #[cfg(target_os = "windows")]
            get_state,
            #[cfg(target_os = "windows")]
            joy_get_pos_ex,
            #[cfg(target_os = "windows")]
            joy_get_dev_caps,
            prev_buttons: [0; 2],
            prev_stick_dir: [(0, 0); 2],
        }
    }

    /// Lê até 2 controles simultâneos (P1 e P2) para Modo Contra e Modo Cooperativo!
    pub fn poll_pair(&mut self) -> [GamepadSnapshot; 2] {
        let mut snaps = [GamepadSnapshot::default(), GamepadSnapshot::default()];

        #[cfg(target_os = "windows")]
        {
            let mut found = 0usize;
            let mut xinput_used = 0usize;

            // 1. Coleta controles XInput (Xbox 360 / One / Series)
            if let Some(func) = self.get_state {
                for slot in 0..4u32 {
                    if found >= 2 {
                        break;
                    }
                    let mut state = XInputState::default();
                    let res = unsafe { func(slot, &mut state) };
                    if res == 0 {
                        let gp = state.gamepad;
                        snaps[found].detected_style = Some(ControllerStyle::Xbox);
                        let (lx, ly) = norm_stick_linear(gp.thumb_lx, gp.thumb_ly, 0.10);
                        self.fill_snapshot(
                            found,
                            &mut snaps[found],
                            gp.buttons,
                            lx,
                            ly,
                            gp.left_trigger > 80,
                            gp.right_trigger > 80,
                        );
                        found += 1;
                        xinput_used += 1;
                    }
                }
            }

            // 2. Fallback WinMM `joyGetPosEx` (DualShock 4 / DualSense / DirectInput!)
            // Evita duplicar controles que já foram lidos via XInput.
            if found < 2 {
                if let Some(joy_fn) = self.joy_get_pos_ex {
                    let mut skipped = 0usize;
                    for slot in 0..4u32 {
                        if found >= 2 {
                            break;
                        }
                        let mut info = JoyInfoEx::default();
                        let res = unsafe { joy_fn(slot, &mut info) };
                        if res == 0 {
                            let is_sony = self.detect_sony_pad(slot);
                            if !is_sony && skipped < xinput_used {
                                skipped += 1;
                                continue;
                            }
                            snaps[found].detected_style = Some(if is_sony {
                                ControllerStyle::PlayStation
                            } else {
                                ControllerStyle::Xbox
                            });
                            let (btns, lx, ly, lt, rt) = decode_winmm_pad(&info, is_sony);
                            self.fill_snapshot(found, &mut snaps[found], btns, lx, ly, lt, rt);
                            found += 1;
                        }
                    }
                }
            }

            for idx in found..2 {
                self.prev_buttons[idx] = 0;
                self.prev_stick_dir[idx] = (0, 0);
            }
        }

        snaps
    }

    #[cfg(target_os = "windows")]
    fn detect_sony_pad(&self, slot: u32) -> bool {
        let Some(caps_fn) = self.joy_get_dev_caps else {
            return false;
        };
        let mut caps: JoyCapsA = unsafe { std::mem::zeroed() };
        let res = unsafe {
            caps_fn(
                slot as usize,
                &mut caps,
                std::mem::size_of::<JoyCapsA>() as u32,
            )
        };
        if res != 0 {
            return false;
        }
        if caps.w_mid == SONY_VID {
            return true;
        }
        let nul = caps
            .sz_pname
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(caps.sz_pname.len());
        let name = String::from_utf8_lossy(&caps.sz_pname[..nul]).to_ascii_lowercase();
        name.contains("wireless controller")
            || name.contains("dualsense")
            || name.contains("dualshock")
            || name.contains("playstation")
    }

    #[cfg(target_os = "windows")]
    fn fill_snapshot(
        &mut self,
        idx: usize,
        snap: &mut GamepadSnapshot,
        btns: u16,
        lx: f32,
        ly: f32,
        rewind_held: bool,
        forward_held: bool,
    ) {
        snap.connected = true;
        let rising = btns & !self.prev_buttons[idx];
        self.prev_buttons[idx] = btns;

        let mut dx = lx;
        let mut dy = ly;
        if (btns & BTN_DPAD_LEFT) != 0 {
            dx = -1.0;
        }
        if (btns & BTN_DPAD_RIGHT) != 0 {
            dx = 1.0;
        }
        if (btns & BTN_DPAD_UP) != 0 {
            dy = 1.0;
        }
        if (btns & BTN_DPAD_DOWN) != 0 {
            dy = -1.0;
        }

        snap.move_x = dx.clamp(-1.0, 1.0);
        snap.move_y = dy.clamp(-1.0, 1.0);
        snap.rewind_held = rewind_held;
        snap.forward_held = forward_held;

        snap.confirm_pressed = (rising & BTN_A) != 0;
        snap.back_pressed = (rising & (BTN_B | BTN_BACK)) != 0;
        snap.pause_pressed = (rising & BTN_START) != 0;
        snap.left_bumper_pressed = (rising & BTN_LB) != 0;
        snap.right_bumper_pressed = (rising & BTN_RB) != 0;
        // Nunca desliga slow-motion acidentalmente ao apertar X/Quadrado no controle!
        snap.toggle_slowmo_pressed = false;
        snap.next_stage_pressed = (rising & BTN_Y) != 0;

        let sx = if lx > 0.55 {
            1
        } else if lx < -0.55 {
            -1
        } else {
            0
        };
        let sy = if ly > 0.55 {
            1
        } else if ly < -0.55 {
            -1
        } else {
            0
        };

        snap.nav_up_pressed =
            (rising & BTN_DPAD_UP) != 0 || (sy == 1 && self.prev_stick_dir[idx].1 != 1);
        snap.nav_down_pressed =
            (rising & BTN_DPAD_DOWN) != 0 || (sy == -1 && self.prev_stick_dir[idx].1 != -1);
        snap.nav_left_pressed =
            (rising & BTN_DPAD_LEFT) != 0 || (sx == -1 && self.prev_stick_dir[idx].0 != -1);
        snap.nav_right_pressed =
            (rising & BTN_DPAD_RIGHT) != 0 || (sx == 1 && self.prev_stick_dir[idx].0 != 1);
        self.prev_stick_dir[idx] = (sx, sy);
    }
}

#[cfg(target_os = "windows")]
fn decode_winmm_pad(info: &JoyInfoEx, is_sony: bool) -> (u16, f32, f32, bool, bool) {
    let raw_x = ((info.dw_xpos as f32 / 65535.0) * 2.0 - 1.0).clamp(-1.0, 1.0);
    // WinMM Y cresce para baixo; invertemos para +1 = cima igual ao XInput!
    let raw_y = (1.0 - (info.dw_ypos as f32 / 65535.0) * 2.0).clamp(-1.0, 1.0);
    let deadzone = 0.10;
    let lx = if raw_x.abs() < deadzone {
        0.0
    } else {
        raw_x.signum() * ((raw_x.abs() - deadzone) / (1.0 - deadzone))
    };
    let ly = if raw_y.abs() < deadzone {
        0.0
    } else {
        raw_y.signum() * ((raw_y.abs() - deadzone) / (1.0 - deadzone))
    };

    let b = info.dw_buttons;
    let mut out: u16 = 0;

    if is_sony {
        // Mapeamento HID padrão DualShock 4 / DualSense no Windows:
        // bit 0 = Square, bit 1 = Cross (Confirm), bit 2 = Circle (Back), bit 3 = Triangle (Stage)
        // bit 4 = L1, bit 5 = R1, bit 6 = L2, bit 7 = R2, bit 8 = Share, bit 9 = Options
        if (b & (1 << 1)) != 0 {
            out |= BTN_A;
        }
        if (b & (1 << 2)) != 0 {
            out |= BTN_B;
        }
        if (b & (1 << 0)) != 0 {
            out |= BTN_X;
        }
        if (b & (1 << 3)) != 0 {
            out |= BTN_Y;
        }
        if (b & (1 << 4)) != 0 {
            out |= BTN_LB;
        }
        if (b & (1 << 5)) != 0 {
            out |= BTN_RB;
        }
        if (b & (1 << 8)) != 0 {
            out |= BTN_BACK;
        }
        if (b & (1 << 9)) != 0 {
            out |= BTN_START;
        }
    } else {
        // Mapeamento DirectInput genérico
        if (b & (1 << 0)) != 0 {
            out |= BTN_A;
        }
        if (b & (1 << 1)) != 0 {
            out |= BTN_B;
        }
        if (b & (1 << 2)) != 0 {
            out |= BTN_X;
        }
        if (b & (1 << 3)) != 0 {
            out |= BTN_Y;
        }
        if (b & (1 << 4)) != 0 {
            out |= BTN_LB;
        }
        if (b & (1 << 5)) != 0 {
            out |= BTN_RB;
        }
        if (b & (1 << 6)) != 0 {
            out |= BTN_BACK;
        }
        if (b & (1 << 7)) != 0 {
            out |= BTN_START;
        }
    }

    // POV Hat (centésimos de grau: 0=Up, 9000=Right, 18000=Down, 27000=Left, 65535=Centered)
    if info.dw_pov < 36000 {
        let deg = info.dw_pov;
        if deg <= 4500 || deg >= 31500 {
            out |= BTN_DPAD_UP;
        }
        if (4500..=13500).contains(&deg) {
            out |= BTN_DPAD_RIGHT;
        }
        if (13500..=22500).contains(&deg) {
            out |= BTN_DPAD_DOWN;
        }
        if (22500..=31500).contains(&deg) {
            out |= BTN_DPAD_LEFT;
        }
    }

    let lt = if is_sony {
        (b & (1 << 6)) != 0
    } else {
        info.dw_zpos > 44000
    };
    let rt = if is_sony {
        (b & (1 << 7)) != 0
    } else {
        info.dw_zpos < 21000
    };

    (out, lx.clamp(-1.0, 1.0), ly.clamp(-1.0, 1.0), lt, rt)
}

#[cfg(target_os = "windows")]
fn norm_stick_linear(raw_x: i16, raw_y: i16, deadzone: f32) -> (f32, f32) {
    let x = (raw_x as f32 / 32767.0).clamp(-1.0, 1.0);
    let y = (raw_y as f32 / 32767.0).clamp(-1.0, 1.0);
    let ax = if x.abs() < deadzone {
        0.0
    } else {
        x.signum() * ((x.abs() - deadzone) / (1.0 - deadzone))
    };
    let ay = if y.abs() < deadzone {
        0.0
    } else {
        y.signum() * ((y.abs() - deadzone) / (1.0 - deadzone))
    };
    (ax.clamp(-1.0, 1.0), ay.clamp(-1.0, 1.0))
}

#[cfg(target_os = "windows")]
unsafe fn load_xinput_fn() -> Option<XInputGetStateFn> {
    let candidates: [&[u8]; 3] = [
        b"xinput1_4.dll\0",
        b"xinput9_1_0.dll\0",
        b"xinput1_3.dll\0",
    ];
    for dll in candidates {
        let h = LoadLibraryA(dll.as_ptr());
        if !h.is_null() {
            let sym = GetProcAddress(h, b"XInputGetState\0".as_ptr());
            if !sym.is_null() {
                return Some(std::mem::transmute::<*mut c_void, XInputGetStateFn>(sym));
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
unsafe fn load_winmm_joy_fns() -> (Option<JoyGetPosExFn>, Option<JoyGetDevCapsAFn>) {
    let h = LoadLibraryA(b"winmm.dll\0".as_ptr());
    if h.is_null() {
        return (None, None);
    }
    let pos = GetProcAddress(h, b"joyGetPosEx\0".as_ptr());
    let caps = GetProcAddress(h, b"joyGetDevCapsA\0".as_ptr());
    let pos_fn = if pos.is_null() {
        None
    } else {
        Some(std::mem::transmute::<*mut c_void, JoyGetPosExFn>(pos))
    };
    let caps_fn = if caps.is_null() {
        None
    } else {
        Some(std::mem::transmute::<*mut c_void, JoyGetDevCapsAFn>(caps))
    };
    (pos_fn, caps_fn)
}
