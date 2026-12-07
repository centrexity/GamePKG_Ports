const PAD_UP: u32 = 1 << 0;
const PAD_DOWN: u32 = 1 << 1;
const PAD_LEFT: u32 = 1 << 2;
const PAD_RIGHT: u32 = 1 << 3;
const PAD_START: u32 = 1 << 4;
const PAD_SELECT: u32 = 1 << 5;
const PAD_LBUMPER: u32 = 1 << 8;
const PAD_RBUMPER: u32 = 1 << 9;
const PAD_MODE: u32 = 1 << 10;
const PAD_SOUTH: u32 = 1 << 12;
const PAD_EAST: u32 = 1 << 13;
const PAD_NORTH: u32 = 1 << 15;
const KEY_BACKQUOTE: u32 = 53;
const KEY_F4: u32 = 61;
const KEY_ENTER: u32 = 40;
const KEY_KEYPAD_ENTER: u32 = 88;
const KEY_LEFT_ALT: u32 = 226;
const KEY_RIGHT_ALT: u32 = 230;
const TOUCH_CONTACTS: usize = 16;
const TOUCH_BUTTONS: usize = 12;
const TOUCH_NONE: usize = 255;
pub const TOUCH_LEFT: usize = 0;
pub const TOUCH_RIGHT: usize = 1;
pub const TOUCH_JUMP: usize = 2;
pub const TOUCH_SPRAY: usize = 3;
pub const TOUCH_NOZZLE: usize = 4;
pub const TOUCH_TEXT: usize = 5;
pub const TOUCH_PAUSE: usize = 6;
pub const TOUCH_INFO: usize = 7;
pub const TOUCH_FORWARD: usize = 8;
pub const TOUCH_BACK: usize = 9;
pub const TOUCH_TURN_LEFT: usize = 10;
pub const TOUCH_TURN_RIGHT: usize = 11;

pub struct Actions {
    pub left: bool,
    pub right: bool,
    pub forward: bool,
    pub back: bool,
    pub turn: f32,
    pub analog_r: f32,
    pub jump: bool,
    pub action: bool,
    pub cycle: bool,
    pub page: bool,
    pub details: bool,
    pub pause: bool,
    pub restart: bool,
    pub start: bool,
    pub exit: bool,
    pub fullscreen: bool,
    pub stats: bool,
}

pub struct Controls {
    pub device: u64,
    pub key_page_held: bool,
    pub key_details_held: bool,
    pub key_exit_held: bool,
    pub key_fullscreen_held: bool,
    pub key_kill_held: bool,
    pub key_stats_held: bool,
    pub key_pause_held: bool,
    pub key_restart_held: bool,
    pub pad_page_held: bool,
    pub pad_details_held: bool,
    pub pad_pause_held: bool,
    pub touch_active: [bool; TOUCH_CONTACTS],
    pub touch_contact: [u64; TOUCH_CONTACTS],
    pub touch_button: [usize; TOUCH_CONTACTS],
    pub touch_down: [bool; TOUCH_BUTTONS],
    pub pointer_button: usize,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub touch_page_held: bool,
    pub touch_details_held: bool,
    pub touch_pause_held: bool,
}

pub fn create() -> Controls {
    Controls {
        device: 0,
        key_page_held: false,
        key_details_held: false,
        key_exit_held: false,
        key_fullscreen_held: false,
        key_kill_held: false,
        key_stats_held: false,
        key_pause_held: false,
        key_restart_held: false,
        pad_page_held: false,
        pad_details_held: false,
        pad_pause_held: false,
        touch_active: [false; TOUCH_CONTACTS],
        touch_contact: [0u64; TOUCH_CONTACTS],
        touch_button: [TOUCH_NONE; TOUCH_CONTACTS],
        touch_down: [false; TOUCH_BUTTONS],
        pointer_button: TOUCH_NONE,
        pointer_x: 0.0,
        pointer_y: 0.0,
        touch_page_held: false,
        touch_details_held: false,
        touch_pause_held: false,
    }
}

pub fn touch_pressed(state: &Controls, target: usize) -> bool {
    let mut index = 0usize;
    while index < TOUCH_BUTTONS {
        if state.touch_down[index] && index == target {
            return true;
        }
        index += 1;
    }
    state.pointer_button == target
}

fn touch_region(x: f32, y: f32) -> usize {
    if x >= 0.02 && x <= 0.12 && y >= 0.58 && y <= 0.68 {
        TOUCH_FORWARD
    } else if x >= 0.02 && x <= 0.12 && y >= 0.70 && y <= 0.80 {
        TOUCH_BACK
    } else if x >= 0.14 && x <= 0.24 && y >= 0.58 && y <= 0.68 {
        TOUCH_TURN_LEFT
    } else if x >= 0.14 && x <= 0.24 && y >= 0.70 && y <= 0.80 {
        TOUCH_TURN_RIGHT
    } else if x >= 0.26 && x <= 0.36 && y >= 0.58 && y <= 0.68 {
        TOUCH_LEFT
    } else if x >= 0.26 && x <= 0.36 && y >= 0.70 && y <= 0.80 {
        TOUCH_RIGHT
    } else if x >= 0.68 && x <= 0.79 && y >= 0.62 && y <= 0.72 {
        TOUCH_JUMP
    } else if x >= 0.81 && x <= 0.92 && y >= 0.62 && y <= 0.72 {
        TOUCH_SPRAY
    } else if x >= 0.81 && x <= 0.92 && y >= 0.75 && y <= 0.85 {
        TOUCH_NOZZLE
    } else if x >= 0.68 && x <= 0.79 && y >= 0.75 && y <= 0.85 {
        TOUCH_TEXT
    } else if x >= 0.41 && x <= 0.49 && y >= 0.02 && y <= 0.10 {
        TOUCH_PAUSE
    } else if x >= 0.51 && x <= 0.59 && y >= 0.02 && y <= 0.10 {
        TOUCH_INFO
    } else {
        TOUCH_NONE
    }
}

fn clear_touch(state: &mut Controls) {
    let mut index = 0usize;
    while index < TOUCH_CONTACTS {
        state.touch_active[index] = false;
        state.touch_contact[index] = 0;
        state.touch_button[index] = TOUCH_NONE;
        index += 1;
    }
    index = 0usize;
    while index < TOUCH_BUTTONS {
        state.touch_down[index] = false;
        index += 1;
    }
    state.pointer_button = TOUCH_NONE;
    state.pointer_x = 0.0;
    state.pointer_y = 0.0;
}

fn refresh_touch(state: &mut Controls, button: usize) {
    if button >= TOUCH_BUTTONS {
        return;
    }
    let mut slot = 0usize;
    let mut held = false;
    while slot < TOUCH_CONTACTS {
        if state.touch_active[slot] && state.touch_button[slot] == button {
            held = true;
        }
        slot += 1;
    }
    state.touch_down[button] = held;
}

fn touch_assign(state: &mut Controls, contact: u64, button: usize) {
    let mut slot = 0usize;
    while slot < TOUCH_CONTACTS {
        if state.touch_active[slot] && state.touch_contact[slot] == contact {
            let previous = state.touch_button[slot];
            state.touch_button[slot] = button;
            if previous < TOUCH_BUTTONS {
                refresh_touch(state, previous);
            }
            if button < TOUCH_BUTTONS {
                refresh_touch(state, button);
            }
            return;
        }
        slot += 1;
    }
    slot = 0usize;
    while slot < TOUCH_CONTACTS {
        if !state.touch_active[slot] {
            state.touch_active[slot] = true;
            state.touch_contact[slot] = contact;
            state.touch_button[slot] = button;
            if button < TOUCH_BUTTONS {
                refresh_touch(state, button);
            }
            return;
        }
        slot += 1;
    }
}

fn touch_release(state: &mut Controls, contact: u64) {
    let mut slot = 0usize;
    while slot < TOUCH_CONTACTS {
        if state.touch_active[slot] && state.touch_contact[slot] == contact {
            let button = state.touch_button[slot];
            state.touch_active[slot] = false;
            state.touch_contact[slot] = 0;
            state.touch_button[slot] = TOUCH_NONE;
            if button < TOUCH_BUTTONS {
                refresh_touch(state, button);
            }
            return;
        }
        slot += 1;
    }
}

pub fn sample(state: &mut Controls, width: u32, height: u32) -> std::result::Result<Actions, i32> {
    let mut result = Actions {
        left: false,
        right: false,
        forward: false,
        back: false,
        turn: 0.0f32,
        analog_r: 0.0f32,
        jump: false,
        action: false,
        cycle: false,
        page: false,
        details: false,
        pause: false,
        restart: false,
        start: false,
        exit: false,
        fullscreen: false,
        stats: false,
    };
    let events = crate::gamepkg::input_events()?;
    let mut event_exit = false;
    let mut index = 0usize;
    while index < events.len() {
        let event = events[index];
        if event.kind == 0 {
            clear_touch(state);
        }
        if event.kind == 1 || event.kind == 2 {
            state.device = event.device;
            let usage = event.code & 0xffff;
            if event.kind == 1 && usage == 41 {
                event_exit = true;
            }
        }
        if event.kind == 8 || event.kind == 9 {
            let button = touch_region(event.x, event.y);
            touch_assign(state, event.contact, button);
            if event.kind == 8 {
                result.start = true;
            }
        }
        if event.kind == 10 {
            touch_release(state, event.contact);
        }
        if event.kind == 3 {
            state.pointer_x = event.x;
            state.pointer_y = event.y;
        }
        if event.kind == 5 || event.kind == 6 {
            if width != 0 && height != 0 {
                let x = state.pointer_x / width as f32;
                let y = state.pointer_y / height as f32;
                if event.kind == 5 && event.code == 1 {
                    state.pointer_button = touch_region(x, y);
                    result.start = true;
                }
                if event.kind == 6 && event.code == 1 {
                    state.pointer_button = TOUCH_NONE;
                }
            }
        }
        index += 1;
    }
    let key_exit = if state.device != 0 {
        down(state.device, 41)?
    } else {
        false
    };
    if (key_exit || event_exit) && !state.key_exit_held {
        result.exit = true;
    }
    state.key_exit_held = key_exit || event_exit;
    let key_alt = if state.device != 0 {
        down(state.device, KEY_LEFT_ALT)? || down(state.device, KEY_RIGHT_ALT)?
    } else {
        false
    };
    let key_enter = if state.device != 0 && key_alt {
        down(state.device, KEY_ENTER)? || down(state.device, KEY_KEYPAD_ENTER)?
    } else {
        false
    };
    let key_kill = if state.device != 0 && key_alt {
        down(state.device, KEY_F4)?
    } else {
        false
    };
    let key_stats = if state.device != 0 {
        down(state.device, KEY_BACKQUOTE)?
    } else {
        false
    };
    if key_enter && !state.key_fullscreen_held {
        result.fullscreen = true;
    }
    if key_kill && !state.key_kill_held {
        result.exit = true;
    }
    if key_stats && !state.key_stats_held {
        result.stats = true;
    }
    state.key_fullscreen_held = key_enter;
    state.key_kill_held = key_kill;
    state.key_stats_held = key_stats;

    if state.device != 0 {
        result.left = down(state.device, 4)?;
        if !result.left {
            result.left = down(state.device, 80)?;
        }
        result.right = down(state.device, 7)?;
        if !result.right {
            result.right = down(state.device, 79)?;
        }
        result.forward = down(state.device, 26)?;
        if !result.forward {
            result.forward = down(state.device, 82)?;
        }
        result.back = down(state.device, 22)?;
        if !result.back {
            result.back = down(state.device, 81)?;
        }
        result.jump = down(state.device, 44)?;
        result.action = down(state.device, 9)?;
        if !result.action {
            result.action = down(state.device, 225)?;
        }
        result.cycle = down(state.device, 20)?;
        if down(state.device, 54)? {
            result.turn = result.turn - 1.0f32;
        }
        if down(state.device, 55)? {
            result.turn = result.turn + 1.0f32;
        }
    }

    let mut pad: Option<crate::gamepkg::Gamepad> = None;
    let mut pad_player: u32 = 0u32;
    while pad_player < 4u32 {
        match crate::gamepkg::gamepad(pad_player) {
            Ok(value) => {
                if value.device != 0 {
                    pad = Some(value);
                    break;
                }
            }
            Err(_) => {}
        }
        pad_player = pad_player + 1u32;
    }
    let mut pad_page = false;
    let mut pad_details = false;
    let mut pad_pause = false;
    match pad {
        Some(value) => {
            if value.device != 0 {
                let buttons = value.buttons;
                if buttons & PAD_LEFT != 0 || value.left_x < -10500 {
                    result.left = true;
                }
                if buttons & PAD_RIGHT != 0 || value.left_x > 10500 {
                    result.right = true;
                }
                if value.left_y < -10500 {
                    result.forward = true;
                }
                if value.left_y > 10500 {
                    result.back = true;
                }
                if value.right_x < -6000 || value.right_x > 6000 {
                    result.turn = (value.right_x as f32) / 32768.0f32;
                }
                if value.right_trigger > 0 {
                    result.analog_r = (value.right_trigger as f32) / 65535.0f32;
                }
                if buttons & PAD_UP != 0 || buttons & PAD_SOUTH != 0 {
                    result.jump = true;
                }
                if buttons & PAD_DOWN != 0
                    || buttons & PAD_EAST != 0
                    || buttons & PAD_RBUMPER != 0
                    || value.right_trigger > 32767
                {
                    result.action = true;
                }
                if buttons & PAD_LBUMPER != 0 || value.left_trigger > 32767 {
                    result.cycle = true;
                }
                pad_page = buttons & (PAD_SELECT | PAD_MODE) != 0;
                pad_details = buttons & PAD_NORTH != 0;
                pad_pause = buttons & PAD_START != 0;
            }
        }
        None => {}
    }

    if touch_pressed(state, TOUCH_LEFT) {
        result.left = true;
    }
    if touch_pressed(state, TOUCH_RIGHT) {
        result.right = true;
    }
    if touch_pressed(state, TOUCH_FORWARD) {
        result.forward = true;
    }
    if touch_pressed(state, TOUCH_BACK) {
        result.back = true;
    }
    if touch_pressed(state, TOUCH_TURN_LEFT) {
        result.turn = -1.0f32;
    } else if touch_pressed(state, TOUCH_TURN_RIGHT) {
        result.turn = 1.0f32;
    }
    if touch_pressed(state, TOUCH_JUMP) {
        result.jump = true;
    }
    if touch_pressed(state, TOUCH_SPRAY) {
        result.action = true;
    }
    if touch_pressed(state, TOUCH_NOZZLE) {
        result.cycle = true;
    }
    if result.action && result.analog_r == 0.0f32 {
        result.analog_r = 1.0f32;
    }

    let key_page = if state.device != 0 {
        down(state.device, 8)?
    } else {
        false
    };
    let touch_page_now = touch_pressed(state, TOUCH_TEXT);
    let key_details = if state.device != 0 {
        (!key_alt && down(state.device, KEY_F4)?) || down(state.device, 29)?
    } else {
        false
    };
    let touch_details_now = touch_pressed(state, TOUCH_INFO);
    let key_pause = if state.device != 0 {
        down(state.device, 19)?
    } else {
        false
    };
    let touch_pause_now = touch_pressed(state, TOUCH_PAUSE);
    let key_restart = if state.device != 0 {
        down(state.device, 21)?
    } else {
        false
    };
    if (key_page && !state.key_page_held)
        || (pad_page && !state.pad_page_held)
        || (touch_page_now && !state.touch_page_held)
    {
        result.page = true;
    }
    if (key_details && !state.key_details_held)
        || (pad_details && !state.pad_details_held)
        || (touch_details_now && !state.touch_details_held)
    {
        result.details = true;
    }
    if (key_pause && !state.key_pause_held)
        || (pad_pause && !state.pad_pause_held)
        || (touch_pause_now && !state.touch_pause_held)
    {
        result.pause = true;
    }
    if key_restart && !state.key_restart_held {
        result.restart = true;
    }
    state.key_page_held = key_page;
    state.key_details_held = key_details;
    state.key_pause_held = key_pause;
    state.key_restart_held = key_restart;
    state.pad_page_held = pad_page;
    state.pad_details_held = pad_details;
    state.pad_pause_held = pad_pause;
    state.touch_page_held = touch_page_now;
    state.touch_details_held = touch_details_now;
    state.touch_pause_held = touch_pause_now;
    Ok(result)
}

fn down(device: u64, usage: u32) -> std::result::Result<bool, i32> {
    match crate::gamepkg::key_held(device, usage) {
        Ok(value) => Ok(value),
        Err(-4) => Ok(false),
        Err(code) => Err(code),
    }
}
