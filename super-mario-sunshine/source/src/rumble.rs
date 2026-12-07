pub const CUE_SOFT: u16 = 0x0014u16;
pub const CUE_IMPACT: u16 = 0x0015u16;
pub const POWER_SOFT: u16 = 0x8000u16;
pub const POWER_IMPACT: u16 = 0xc000u16;
pub const QUEUE_CAP: usize = 8usize;
pub const MAX_REPEAT: u16 = 900u16;

pub struct RumbleCounters {
    pub frame: u64,
    pub pending: u32,
    pub active: u16,
    pub pulses: u32,
    pub errors: u32,
    pub stops: u32,
    pub overflow: u32,
}

impl Clone for RumbleCounters {
    fn clone(&self) -> RumbleCounters {
        RumbleCounters {
            frame: self.frame,
            pending: self.pending,
            active: self.active,
            pulses: self.pulses,
            errors: self.errors,
            stops: self.stops,
            overflow: self.overflow,
        }
    }
}

impl Copy for RumbleCounters {}

struct RumbleSlot {
    active: u8,
    cue: u16,
    power: u16,
    repeat: u16,
}

impl Clone for RumbleSlot {
    fn clone(&self) -> RumbleSlot {
        RumbleSlot {
            active: self.active,
            cue: self.cue,
            power: self.power,
            repeat: self.repeat,
        }
    }
}

impl Copy for RumbleSlot {}

struct RumbleRuntime {
    frame: u64,
    pending: u32,
    active: u16,
    pulses: u32,
    errors: u32,
    stops: u32,
    overflow: u32,
    slots: [RumbleSlot; QUEUE_CAP],
}

const fn slot_empty() -> RumbleSlot {
    RumbleSlot {
        active: 0u8,
        cue: 0u16,
        power: 0u16,
        repeat: 0u16,
    }
}

const fn runtime_empty() -> RumbleRuntime {
    RumbleRuntime {
        frame: 2u64,
        pending: 0u32,
        active: 0u16,
        pulses: 0u32,
        errors: 0u32,
        stops: 0u32,
        overflow: 0u32,
        slots: [slot_empty(); QUEUE_CAP],
    }
}

static RUMBLE: crate::gamepkg::GameState<RumbleRuntime> =
    crate::gamepkg::GameState::new(runtime_empty());

pub fn counters() -> RumbleCounters {
    match RUMBLE.try_lock() {
        Some(runtime) => RumbleCounters {
            frame: runtime.frame,
            pending: runtime.pending,
            active: runtime.active,
            pulses: runtime.pulses,
            errors: runtime.errors,
            stops: runtime.stops,
            overflow: runtime.overflow,
        },
        None => RumbleCounters {
            frame: 2u64,
            pending: 0u32,
            active: 0u16,
            pulses: 0u32,
            errors: 1u32,
            stops: 0u32,
            overflow: 0u32,
        },
    }
}

fn enqueue(cue: u16, power: u16, repeat: u32) -> bool {
    if repeat == 0u32 || repeat > MAX_REPEAT as u32 {
        if let Some(mut runtime) = RUMBLE.try_lock() {
            runtime.overflow = runtime.overflow.saturating_add(1u32);
        }
        return false;
    }
    match RUMBLE.try_lock() {
        Some(mut runtime) => {
            let mut slot_index = 0usize;
            while slot_index < QUEUE_CAP {
                if runtime.slots[slot_index].active == 0u8 {
                    runtime.slots[slot_index].active = 1u8;
                    runtime.slots[slot_index].cue = cue;
                    runtime.slots[slot_index].power = power;
                    runtime.slots[slot_index].repeat = repeat as u16;
                    runtime.pending = runtime.pending.saturating_add(repeat);
                    runtime.active = runtime.active.saturating_add(1u16);
                    return true;
                }
                slot_index += 1usize;
            }
            runtime.overflow = runtime.overflow.saturating_add(1u32);
            false
        }
        None => false,
    }
}

pub fn enqueue_stomp(repeat: u32) -> bool {
    enqueue(CUE_IMPACT, POWER_IMPACT, repeat)
}

pub fn enqueue_damage(repeat: u32) -> bool {
    enqueue(CUE_IMPACT, POWER_IMPACT, repeat)
}

pub fn enqueue_landing(repeat: u32) -> bool {
    enqueue(CUE_SOFT, POWER_SOFT, repeat)
}

pub fn tick() -> u32 {
    match RUMBLE.try_lock() {
        Some(mut runtime) => {
            let mut slot_index = 0usize;
            while slot_index < QUEUE_CAP {
                if runtime.slots[slot_index].active != 0u8 {
                    let frame = runtime.frame;
                    let cue = runtime.slots[slot_index].cue;
                    let power = runtime.slots[slot_index].power;
                    let pulse_result = crate::gamepkg::rumble_frame(0u32, cue, power, frame);
                    runtime.frame = frame.saturating_add(1u64);
                    runtime.pending = runtime.pending.saturating_sub(1u32);
                    runtime.slots[slot_index].repeat = runtime.slots[slot_index].repeat.saturating_sub(1u16);
                    let mut dispatched = 0u32;
                    match pulse_result {
                        Ok(_) => {
                            runtime.pulses = runtime.pulses.saturating_add(1u32);
                            dispatched = 1u32;
                        }
                        Err(_) => {
                            runtime.errors = runtime.errors.saturating_add(1u32);
                        }
                    }
                    if runtime.slots[slot_index].repeat == 0u16 {
                        runtime.slots[slot_index].active = 0u8;
                        runtime.slots[slot_index].cue = 0u16;
                        runtime.slots[slot_index].power = 0u16;
                        runtime.active = runtime.active.saturating_sub(1u16);
                    }
                    return dispatched;
                }
                slot_index += 1usize;
            }
            0u32
        }
        None => 0u32,
    }
}

pub fn cancel() {
    match RUMBLE.try_lock() {
        Some(mut runtime) => {
            let frame = runtime.frame;
            let stop_result = crate::gamepkg::rumble_stop(0u32, frame);
            runtime.frame = frame.saturating_add(1u64);
            match stop_result {
                Ok(_) => {
                    runtime.stops = runtime.stops.saturating_add(1u32);
                }
                Err(_) => {
                    runtime.errors = runtime.errors.saturating_add(1u32);
                }
            }
            let mut slot_index = 0usize;
            while slot_index < QUEUE_CAP {
                runtime.slots[slot_index] = slot_empty();
                slot_index += 1usize;
            }
            runtime.pending = 0u32;
            runtime.active = 0u16;
        }
        None => {}
    }
}
