// GMSE01 scenario-intro presentation timing. Behavioural constants only;
// no Nintendo assets or code are stored here.

pub const INTRO_NONE: u8 = 0u8;
pub const INTRO_ENTERING: u8 = 1u8;
pub const INTRO_VISIBLE: u8 = 2u8;
pub const INTRO_CLOSING: u8 = 3u8;
pub const INTRO_CLOSED_WAIT: u8 = 4u8;
pub const INTRO_WIPER_OPENING: u8 = 5u8;
pub const INTRO_GO: u8 = 6u8;

const FRAME_NS: u64 = 16666666u64;
const ENTER_TICKS: u32 = 278u32;
const VISIBLE_TICKS: u32 = 60u32;
const CLOSE_TICKS: u32 = 45u32;
const WAIT_TICKS: u32 = 41u32;
const WIPER_TICKS: u32 = 30u32;
const GO_TICKS: u32 = 30u32;

pub struct Intro {
    pub phase: u8,
    pub tick: u32,
    pub last_ns: u64,
    pub stage: u32,
    pub scenario: u32,
    pub skippable: u8,
}

pub fn intro_create() -> Intro {
    Intro {
        phase: INTRO_NONE,
        tick: 0u32,
        last_ns: 0u64,
        stage: 0u32,
        scenario: 0u32,
        skippable: 0u8,
    }
}

fn stage_one_demo(
    scenario: u32,
    flags: u32,
    shine_flags: u128,
) -> bool {
    if scenario == 0u32 || scenario == 1u32 || scenario == 7u32 || scenario == 9u32 {
        return true;
    }
    let shine_total = crate::progression::shine_count(shine_flags);
    if scenario == 5u32 {
        if shine_total >= 3u32 && (flags & crate::progression::PF_HOUSE_PAINTED) == 0u32 {
            return true;
        }
        if shine_total >= 5u32 && (flags & crate::progression::PF_LIGHTHOUSE_PAINTED) == 0u32 {
            return true;
        }
    }
    if scenario == 8u32 {
        if crate::progression::is_shine_set(shine_flags, 33u32) {
            return true;
        }
        if (flags & crate::progression::PF_SHADOW_ALL) != 0u32 {
            return true;
        }
        if shine_total >= 20u32 {
            return true;
        }
    }
    false
}

pub fn intro_active(stage: u32) -> bool {
    if stage == 2u32 || stage == 3u32 || stage == 4u32 || stage == 5u32 {
        return true;
    }
    if stage == 6u32 || stage == 8u32 || stage == 9u32 || stage == 0x34u32 {
        return true;
    }
    false
}

pub fn intro_begin(
    now: u64,
    stage: u32,
    scenario: u32,
    flags: u32,
    shine_flags: u128,
) -> Intro {
    let play_demo = if stage == 1u32 {
        stage_one_demo(scenario, flags, shine_flags)
    } else {
        intro_active(stage)
    };
    if !play_demo {
        return intro_create();
    }
    let mut skip = 1u8;
    if stage == 1u32 && (scenario == 1u32 || scenario == 9u32) {
        skip = 0u8;
    }
    Intro {
        phase: INTRO_ENTERING,
        tick: 0u32,
        last_ns: now,
        stage,
        scenario,
        skippable: skip,
    }
}

fn intro_advance(card: &mut Intro) {
    if card.phase == INTRO_ENTERING {
        card.tick += 1u32;
        if card.tick >= ENTER_TICKS {
            card.phase = INTRO_VISIBLE;
            card.tick = 0u32;
        }
        return;
    }
    if card.phase == INTRO_VISIBLE {
        card.tick += 1u32;
        if card.tick >= VISIBLE_TICKS {
            card.phase = INTRO_CLOSING;
            card.tick = 0u32;
        }
        return;
    }
    if card.phase == INTRO_CLOSING {
        card.tick += 1u32;
        if card.tick >= CLOSE_TICKS {
            card.phase = INTRO_CLOSED_WAIT;
            card.tick = 0u32;
        }
        return;
    }
    if card.phase == INTRO_CLOSED_WAIT {
        card.tick += 1u32;
        if card.tick >= WAIT_TICKS {
            card.phase = INTRO_WIPER_OPENING;
            card.tick = 0u32;
        }
        return;
    }
    if card.phase == INTRO_WIPER_OPENING {
        card.tick += 1u32;
        if card.tick >= WIPER_TICKS {
            card.phase = INTRO_GO;
            card.tick = 0u32;
        }
        return;
    }
    if card.phase == INTRO_GO {
        card.tick += 1u32;
        if card.tick >= GO_TICKS {
            card.phase = INTRO_NONE;
            card.tick = 0u32;
        }
    }
}

pub fn intro_tick(card: &mut Intro, now: u64, skip_pressed: bool) {
    if card.phase == INTRO_NONE {
        return;
    }
    if skip_pressed
        && card.skippable != 0u8
        && (card.phase == INTRO_ENTERING || card.phase == INTRO_VISIBLE)
    {
        card.phase = INTRO_CLOSING;
        card.tick = 0u32;
    }
    if now < card.last_ns {
        card.last_ns = now;
        return;
    }
    let elapsed = now - card.last_ns;
    if elapsed < FRAME_NS {
        return;
    }
    let steps = elapsed / FRAME_NS;
    card.last_ns = card.last_ns + steps * FRAME_NS;
    let mut index = 0u64;
    while index < steps {
        intro_advance(card);
        index += 1u64;
    }
}

pub fn intro_running(card: &Intro) -> bool {
    card.phase != INTRO_NONE
}

pub fn intro_alpha(card: &Intro) -> i32 {
    if card.phase == INTRO_ENTERING {
        let counter = -200i32 + (card.tick as i32) * 2i32;
        let value = if counter > 100i32 { counter - 100i32 } else { 0i32 };
        if value > 255i32 { 255i32 } else { value }
    } else if card.phase == INTRO_VISIBLE {
        255i32
    } else if card.phase == INTRO_CLOSING {
        let value = 255i32 - (card.tick as i32) * 6i32;
        if value < 0i32 { 0i32 } else { value }
    } else {
        0i32
    }
}
