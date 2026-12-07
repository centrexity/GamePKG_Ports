// Retail GMSE01 progression tables. Data is behavioural reference only;
// no Nintendo code or assets are stored here.

pub const MSF_SHINE_BASE: u32 = 0x10000;
pub const MSF_SHINE_COUNT: u32 = 0x40000;
pub const MSF_EPISODE: u32 = 0x40003;
pub const SHINE_CAP: u32 = 120u32;

pub const PF_SHADOW_ALL: u32 = 0x0001u32;
pub const PF_CORONA_VISITED: u32 = 0x0002u32;
pub const PF_BOAT_CUTSCENE: u32 = 0x0004u32;
pub const PF_HOUSE_PAINTED: u32 = 0x0008u32;
pub const PF_LIGHTHOUSE_PAINTED: u32 = 0x0010u32;
pub const PF_STATUE_PAINTED: u32 = 0x0020u32;
pub const PF_PIRANHA_DEFEATED: u32 = 0x0040u32;

const SHINE_STAGE: [u8; 61] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x06,
    0x07, 0x08, 0x09, 0x01, 0x01, 0x05, 0x06, 0x01,
    0x08, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
    0x01, 0x01, 0x01, 0x01, 0x02, 0x01, 0x03, 0x08,
    0x04, 0x04, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05,
    0x06, 0x05, 0x07, 0x07, 0x08, 0x08, 0x02, 0x02,
    0x03, 0x03, 0x05, 0x06, 0x09, 0x01, 0x01, 0x02,
    0x06, 0x08, 0x05, 0x03, 0x09,
];

const EX_SHINE: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0x37, 0x14, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0xff, 0x2b, 0x23, 0x40, 0xff, 0xff,
    0xff, 0x05, 0x02, 0x0d, 0xff, 0x1f, 0x29, 0xff,
];

const NORMAL_AIRPORT: [u8; 1] = [0x56];
const NORMAL_BIANCO: [u8; 8] = [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07];
const NORMAL_RICCO: [u8; 8] = [0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10, 0x11];
const NORMAL_MAMMA: [u8; 8] = [0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b];
const NORMAL_PINNA: [u8; 8] = [0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25];
const NORMAL_SIRENA: [u8; 8] = [0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f];
const NORMAL_MONTE: [u8; 8] = [0x3c, 0x41, 0x3e, 0x3d, 0x40, 0x3f, 0x42, 0x43];
const NORMAL_MARE: [u8; 8] = [0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39];

const ETC_DOLPIC: [u8; 1] = [0x6b];
const ETC_BIANCO: [u8; 3] = [0x64, 0x08, 0x09];
const ETC_RICCO: [u8; 3] = [0x65, 0x12, 0x13];
const ETC_MAMMA: [u8; 3] = [0x66, 0x1c, 0x1d];
const ETC_PINNA: [u8; 3] = [0x67, 0x26, 0x27];
const ETC_SIRENA: [u8; 3] = [0x68, 0x30, 0x31];
const ETC_MONTE: [u8; 3] = [0x6a, 0x44, 0x45];
const ETC_MARE: [u8; 3] = [0x69, 0x3a, 0x3b];

const SCENARIO_NAME: [u8; 70] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
    0x0a, 0x0b, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39,
    0x3a, 0x3b, 0x3c, 0x3d, 0x0c, 0x0d, 0x0e, 0x0f,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x2a, 0x2b,
    0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33,
    0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x45,
    0x46, 0x47, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
    0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x23, 0x22, 0x25,
    0x24, 0x21, 0x26, 0x27, 0x28, 0x29,
];

const SHADOW_SHINES: [u8; 7] = [6u8, 16u8, 26u8, 36u8, 46u8, 56u8, 66u8];

pub fn shine_stage(stage: u32) -> Option<u8> {
    if stage >= SHINE_STAGE.len() as u32 { return None; }
    Some(SHINE_STAGE[stage as usize])
}

pub fn ex_shine(stage: u32) -> Option<u8> {
    if stage <= 0x14u32 || stage >= 0x35u32 { return None; }
    let index = (stage - 0x15u32) as usize;
    if index >= EX_SHINE.len() { return None; }
    Some(EX_SHINE[index])
}

fn normal_table(group: u8) -> Option<&'static [u8]> {
    match group {
        0u8 => Some(&NORMAL_AIRPORT),
        2u8 => Some(&NORMAL_BIANCO),
        3u8 => Some(&NORMAL_RICCO),
        4u8 => Some(&NORMAL_MAMMA),
        5u8 => Some(&NORMAL_PINNA),
        6u8 => Some(&NORMAL_SIRENA),
        7u8 => Some(&NORMAL_MONTE),
        8u8 => Some(&NORMAL_MARE),
        _ => None,
    }
}

fn etc_table(group: u8) -> Option<&'static [u8]> {
    match group {
        1u8 => Some(&ETC_DOLPIC),
        2u8 => Some(&ETC_BIANCO),
        3u8 => Some(&ETC_RICCO),
        4u8 => Some(&ETC_MAMMA),
        5u8 => Some(&ETC_PINNA),
        6u8 => Some(&ETC_SIRENA),
        7u8 => Some(&ETC_MONTE),
        8u8 => Some(&ETC_MARE),
        _ => None,
    }
}

pub fn get_shine_id(stage: u32, scenario: u32, etc: bool) -> Option<u8> {
    let group = match shine_stage(stage) { Some(value) => value, None => return None };
    let table = if etc { etc_table(group) } else { normal_table(group) };
    let values = match table { Some(value) => value, None => return None };
    if scenario as usize >= values.len() { return None; }
    Some(values[scenario as usize])
}

pub fn is_get_shine(flags: u128, stage: u32, scenario: u32, etc: bool) -> bool {
    let shine = match get_shine_id(stage, scenario, etc) { Some(value) => value, None => return false };
    is_shine_set(flags, shine as u32)
}

pub fn scenario_name_index(shine_id: u32) -> Option<u8> {
    if shine_id >= SCENARIO_NAME.len() as u32 { return None; }
    Some(SCENARIO_NAME[shine_id as usize])
}

pub fn stage_name_index(stage: u32) -> Option<u8> {
    shine_stage(stage)
}

pub fn current_scenario_name_index(stage: u32, scenario: u32) -> Option<u8> {
    let shine = match get_shine_id(stage, scenario, false) {
        Some(value) => value,
        None => return None,
    };
    scenario_name_index(shine as u32)
}

// Retail MarDirector passes the scene event ID into setShineFlag(u8). The
// implicit narrowing and the >= 120 rewrite are both in FlagManager.cpp; the
// scene's -1 sentinel is converted to 120 in Item.cpp, then wraps to flag 0.
pub fn normalize_shine_event(event_id: u32) -> u32 {
    let narrowed = event_id as u8 as u32;
    if narrowed >= SHINE_CAP { 0u32 } else { narrowed }
}

pub fn is_shine_set(flags: u128, shine_id: u32) -> bool {
    let shine_id = normalize_shine_event(shine_id);
    let bit = 1u128 << shine_id;
    (flags & bit) != 0u128
}

pub fn set_shine_flag(flags: &mut u128, shine_id: u32) -> bool {
    let shine_id = normalize_shine_event(shine_id);
    let bit = 1u128 << shine_id;
    if (*flags & bit) != 0u128 { return false; }
    *flags = *flags | bit;
    true
}

// Retail FlagManager narrows a blue-coin scene event to u8, wraps ids >= 50 to
// slot 0, and stores one 50-slot set per shine-stage group. Groups 0 and >= 10
// are clamped to group 1, matching SMS_getShineStage()'s blue-coin helper.
pub const BLUE_COIN_PER_GROUP: u32 = 50u32;

pub fn normalize_blue_coin_event(event_id: u32) -> u32 {
    let narrowed = event_id as u8 as u32;
    if narrowed >= BLUE_COIN_PER_GROUP { 0u32 } else { narrowed }
}

pub fn blue_coin_flag_index(stage: u32, event_id: u32) -> u32 {
    let raw_group = match shine_stage(stage) { Some(value) => value as u32, None => 1u32 };
    let mut group = raw_group;
    if group == 0u32 || group >= 10u32 { group = 1u32; }
    (group - 1u32) * BLUE_COIN_PER_GROUP + normalize_blue_coin_event(event_id)
}

pub fn shine_count(flags: u128) -> u32 {
    let mut total = 0u32;
    let mut index = 0u32;
    while index < SHINE_CAP {
        if is_shine_set(flags, index) { total += 1u32; }
        index += 1u32;
    }
    total
}

pub fn shadow_mario_all(flags: u128) -> bool {
    let mut index = 0usize;
    while index < SHADOW_SHINES.len() {
        if !is_shine_set(flags, SHADOW_SHINES[index] as u32) { return false; }
        index += 1usize;
    }
    true
}

pub fn update_shadow_flag(progress_flags: u32, shine_flags: u128) -> u32 {
    if shadow_mario_all(shine_flags) {
        progress_flags | PF_SHADOW_ALL
    } else {
        progress_flags & !PF_SHADOW_ALL
    }
}

pub fn decide_next_scenario(progress_flags: u32, shine_flags: u128) -> u32 {
    if (progress_flags & PF_CORONA_VISITED) != 0u32 { return 2u32; }
    if shadow_mario_all(shine_flags) { return 9u32; }
    if (progress_flags & PF_BOAT_CUTSCENE) != 0u32 { return 8u32; }
    let painted_boat = (progress_flags & PF_HOUSE_PAINTED) != 0u32
        && (progress_flags & PF_LIGHTHOUSE_PAINTED) != 0u32;
    if painted_boat {
        if shine_count(shine_flags) >= 10u32 { return 7u32; }
        return 6u32;
    }
    if (progress_flags & PF_STATUE_PAINTED) != 0u32 { return 5u32; }
    if (progress_flags & PF_PIRANHA_DEFEATED) != 0u32 { return 1u32; }
    0u32
}

pub fn decide_next_stage(_stage: u32) -> (u32, u32) {
    (1u32, 0xffu32)
}

pub fn resolve_scenario(
    stage: u32,
    scenario: u32,
    current_scenario: u32,
    progress_flags: u32,
    shine_flags: u128,
) -> u32 {
    if scenario != 0xffu32 { return scenario; }
    if stage == 1u32 { return decide_next_scenario(progress_flags, shine_flags); }
    if stage == 0x0du32 {
        if current_scenario == 2u32 { return 1u32; }
        if current_scenario == 4u32 { return 2u32; }
        if current_scenario == 5u32 { return 3u32; }
        if current_scenario == 6u32 { return 4u32; }
        if current_scenario == 7u32 { return 5u32; }
        return 0u32;
    }
    if stage == 0x3au32 {
        if current_scenario == 0u32 { return 1u32; }
        return 0u32;
    }
    if stage == 7u32 {
        if current_scenario == 1u32 { return 0u32; }
        if current_scenario == 2u32 { return 1u32; }
        if current_scenario == 3u32 || current_scenario == 4u32 { return 2u32; }
        if current_scenario == 6u32 { return 3u32; }
        if current_scenario == 7u32 { return 4u32; }
        return 0u32;
    }
    if stage == 0x0eu32 {
        if current_scenario == 4u32 { return 1u32; }
        return 0u32;
    }
    0u32
}

pub fn max_selectable_scenario(_stage: u32) -> u32 {
    7u32
}

pub const SELECT_SHINE_LOCKED: u8 = 0u8;
pub const SELECT_SHINE_UNKNOWN: u8 = 1u8;
pub const SELECT_SHINE_UNLOCKED: u8 = 2u8;
pub const SELECT_SHINE_COLLECTED: u8 = 3u8;

pub fn select_menu_active(stage: u32) -> bool {
    if stage == 0u32 { return false; }
    if stage == 1u32 { return false; }
    if stage == 10u32 { return false; }
    true
}

fn shine_slot_selectable(slot: u8) -> bool {
    slot == SELECT_SHINE_UNLOCKED || slot == SELECT_SHINE_COLLECTED
}

pub fn select_shine_states(
    stage: u32,
    shine_flags: u128,
    slots: &mut [u8; 8usize],
) -> u8 {
    let mut slot_index = 0usize;
    while slot_index < 8usize {
        slots[slot_index] = SELECT_SHINE_UNLOCKED;
        slot_index += 1usize;
    }
    if !select_menu_active(stage) {
        slot_index = 0usize;
        while slot_index < 8usize {
            slots[slot_index] = SELECT_SHINE_LOCKED;
            slot_index += 1usize;
        }
        return 255u8;
    }
    let mut unlocked = 0u32;
    slot_index = 0usize;
    while slot_index < 8usize {
        if is_get_shine(shine_flags, stage, slot_index as u32, false) {
            slots[slot_index] = SELECT_SHINE_COLLECTED;
            unlocked = slot_index as u32 + 2u32;
        }
        slot_index += 1usize;
    }
    if unlocked > 8u32 { unlocked = 8u32; }
    if unlocked == 0u32 { unlocked = 1u32; }
    slot_index = unlocked as usize;
    while slot_index < 8usize {
        slots[slot_index] = SELECT_SHINE_LOCKED;
        slot_index += 1usize;
    }
    (unlocked - 1u32) as u8
}

pub fn select_shine_move(slots: &[u8; 8usize], selected: u8, forward: bool) -> u8 {
    if selected >= 8u8 { return 255u8; }
    if forward {
        let mut slot_index = selected as usize + 1usize;
        while slot_index < 8usize {
            if shine_slot_selectable(slots[slot_index]) {
                return slot_index as u8;
            }
            slot_index += 1usize;
        }
        return 255u8;
    }
    if selected == 0u8 { return 255u8; }
    let mut remaining = selected as usize;
    while remaining > 0usize {
        remaining -= 1usize;
        if shine_slot_selectable(slots[remaining]) {
            return remaining as u8;
        }
    }
    255u8
}

pub fn legacy_coords(episode: u32) -> (u32, u32) {
    match episode {
        0u32 => (7u32, 0u32),
        1u32 => (2u32, 0u32),
        2u32 => (2u32, 1u32),
        3u32 => (2u32, 2u32),
        4u32 => (3u32, 0u32),
        5u32 => (4u32, 0u32),
        6u32 => (5u32, 0u32),
        7u32 => (6u32, 0u32),
        _ => (7u32, 0u32),
    }
}
