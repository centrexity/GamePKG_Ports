pub const SAVE_LEN: usize = 160usize;
const LEGACY_SAVE_LEN: usize = 40usize;
const SHINE_FLAG_BYTES: usize = 15usize;
const COIN_RECORD_COUNT: usize = 9usize;
const BLUE_FLAG_WORDS: usize = 8usize;
const COIN_EXT_MARKER: [u8; 4usize] = [b'C', b'I', b'N', b'1'];

// Legacy 0.2.394/0.2.395 bits are kept at the same values. Bit 0 used to be
// called "opening seen"; it is the retail 0x10392 plane-crash watched card
// bool. Bit 1 remains the entrance-movie watched bit.
pub const MOVIE_SEEN_OPENING: u32 = 0x00000001u32;
pub const MOVIE_SEEN_ENTRANCE: u32 = 0x00000002u32;

// Retail FlagManager ids used by the native save shim. Only the two card
// bools are persistent; the game bool is session/runtime-only.
pub const MSF_FMV_PLANE_CRASH_WATCHED: u32 = 0x10392u32;
pub const MSF_FMV_OPENING_WATCHED: u32 = 0x1039Au32;
pub const MSF_PLANE_CRASH_SCENARIO_WATCHED: u32 = 0x30009u32;

const WATCHED_PLANE_CRASH_BIT: u32 = MOVIE_SEEN_OPENING;
const WATCHED_ENTRANCE_BIT: u32 = MOVIE_SEEN_ENTRANCE;
const WATCHED_OPENING_BIT: u32 = 0x00000004u32;
const RUNTIME_PLANE_CRASH_BIT: u32 = 0x00000008u32;

const SAVE_FLAG_BIT: u8 = 0x80u8;
const SAVE_VALUE_MASK: u8 = 0x7fu8;

pub struct Progress {
    pub mask: u32,
    pub collected: u32,
    pub episode: u32,
    pub shines: u32,
    pub enemy_mask: u64,
    pub shine_flags: u128,
    pub stage: u32,
    pub scenario: u32,
    pub flags: u32,
    pub movie_flags: u32,
    pub gold_coin_count: u32,
    pub red_coin_count: u32,
    pub coin_record: [u32; COIN_RECORD_COUNT],
    pub blue_coin_flags: [u64; BLUE_FLAG_WORDS],
    pub coin_taken_mask: u64,
}

pub fn movie_seen(progress: &Progress, flag: u32) -> bool {
    progress.movie_flags & flag != 0u32
}

pub fn set_movie_seen(progress: &mut Progress, flag: u32) {
    progress.movie_flags = progress.movie_flags | flag;
}

// begin watched-flag accessors
pub fn fresh_progress() -> Progress {
    // Retail correctFlag() sets MSF_FMV_OPENING_WATCHED on a fresh file and
    // leaves MSF_FMV_PLANE_CRASH_WATCHED clear until movie 1 has played.
    empty_progress()
}

fn bit_for_card_flag(flag: u32) -> u32 {
    if flag == MSF_FMV_PLANE_CRASH_WATCHED {
        WATCHED_PLANE_CRASH_BIT
    } else if flag == MSF_FMV_OPENING_WATCHED {
        WATCHED_OPENING_BIT
    } else {
        0u32
    }
}

fn bit_for_runtime_flag(flag: u32) -> u32 {
    if flag == MSF_PLANE_CRASH_SCENARIO_WATCHED {
        RUNTIME_PLANE_CRASH_BIT
    } else {
        0u32
    }
}

pub fn watched_flag(progress: &Progress, flag: u32) -> bool {
    let bit = bit_for_card_flag(flag);
    if bit == 0u32 {
        false
    } else {
        progress.movie_flags & bit != 0u32
    }
}

pub fn set_watched_flag(progress: &mut Progress, flag: u32, value: bool) {
    let bit = bit_for_card_flag(flag);
    if bit == 0u32 {
        return;
    }
    if value {
        progress.movie_flags = progress.movie_flags | bit;
    } else {
        progress.movie_flags = progress.movie_flags & !bit;
    }
}

pub fn clear_watched_flag(progress: &mut Progress, flag: u32) {
    set_watched_flag(progress, flag, false);
}

pub fn runtime_flag(progress: &Progress, flag: u32) -> bool {
    let bit = bit_for_runtime_flag(flag);
    if bit == 0u32 {
        false
    } else {
        progress.movie_flags & bit != 0u32
    }
}

pub fn set_runtime_flag(progress: &mut Progress, flag: u32, value: bool) {
    let bit = bit_for_runtime_flag(flag);
    if bit == 0u32 {
        return;
    }
    if value {
        progress.movie_flags = progress.movie_flags | bit;
    } else {
        progress.movie_flags = progress.movie_flags & !bit;
    }
}

pub fn clear_runtime_flag(progress: &mut Progress, flag: u32) {
    set_runtime_flag(progress, flag, false);
}

pub fn plane_crash_watched(progress: &Progress) -> bool {
    watched_flag(progress, MSF_FMV_PLANE_CRASH_WATCHED)
}

pub fn opening_watched(progress: &Progress) -> bool {
    watched_flag(progress, MSF_FMV_OPENING_WATCHED)
}

pub fn set_plane_crash_watched(progress: &mut Progress, value: bool) {
    set_watched_flag(progress, MSF_FMV_PLANE_CRASH_WATCHED, value);
}

pub fn set_opening_watched(progress: &mut Progress, value: bool) {
    set_watched_flag(progress, MSF_FMV_OPENING_WATCHED, value);
}

pub fn clear_plane_crash_watched(progress: &mut Progress) {
    clear_watched_flag(progress, MSF_FMV_PLANE_CRASH_WATCHED);
}

pub fn clear_opening_watched(progress: &mut Progress) {
    clear_watched_flag(progress, MSF_FMV_OPENING_WATCHED);
}

pub fn plane_crash_scenario_watched(progress: &Progress) -> bool {
    runtime_flag(progress, MSF_PLANE_CRASH_SCENARIO_WATCHED)
}

pub fn set_plane_crash_scenario_watched(progress: &mut Progress, value: bool) {
    set_runtime_flag(progress, MSF_PLANE_CRASH_SCENARIO_WATCHED, value);
}

pub fn clear_plane_crash_scenario_watched(progress: &mut Progress) {
    clear_runtime_flag(progress, MSF_PLANE_CRASH_SCENARIO_WATCHED);
}

// Byte 13 bit 7 marks that the two watched-card bits below are explicit.
// Old 160-byte saves (0.2.394/0.2.395) leave it clear and take the retail
// default for 0x1039A. Byte 12 bit 7 holds the 0x1039A value when marked;
// bytes 37/38 bit 7 keep the legacy entrance / 0x10392 bits unchanged.
// The runtime-only 0x30009 bit is deliberately absent from every byte here.
pub fn watched_extension_present(raw: &[u8; SAVE_LEN]) -> bool {
    raw[13usize] & SAVE_FLAG_BIT != 0u8
}

pub fn serialize_watched_flags(raw: &mut [u8; SAVE_LEN], progress: &Progress) {
    raw[12usize] = raw[12usize] & SAVE_VALUE_MASK;
    raw[13usize] = raw[13usize] & SAVE_VALUE_MASK;
    raw[37usize] = raw[37usize] & SAVE_VALUE_MASK;
    raw[38usize] = raw[38usize] & SAVE_VALUE_MASK;
    if progress.movie_flags & WATCHED_OPENING_BIT != 0u32 {
        raw[12usize] = raw[12usize] | SAVE_FLAG_BIT;
    }
    raw[13usize] = raw[13usize] | SAVE_FLAG_BIT;
    if progress.movie_flags & WATCHED_ENTRANCE_BIT != 0u32 {
        raw[37usize] = raw[37usize] | SAVE_FLAG_BIT;
    }
    if progress.movie_flags & WATCHED_PLANE_CRASH_BIT != 0u32 {
        raw[38usize] = raw[38usize] | SAVE_FLAG_BIT;
    }
}

pub fn deserialize_watched_flags(
    raw: &[u8; SAVE_LEN],
    progress: &mut Progress,
    extension_present: bool,
) {
    let keep = !(WATCHED_PLANE_CRASH_BIT
        | WATCHED_ENTRANCE_BIT
        | WATCHED_OPENING_BIT
        | RUNTIME_PLANE_CRASH_BIT);
    let mut bits = progress.movie_flags & keep;
    if raw[37usize] & SAVE_FLAG_BIT != 0u8 {
        bits = bits | WATCHED_ENTRANCE_BIT;
    }
    if raw[38usize] & SAVE_FLAG_BIT != 0u8 {
        bits = bits | WATCHED_PLANE_CRASH_BIT;
    }
    if extension_present {
        if raw[12usize] & SAVE_FLAG_BIT != 0u8 {
            bits = bits | WATCHED_OPENING_BIT;
        }
    } else {
        bits = bits | WATCHED_OPENING_BIT;
    }
    progress.movie_flags = bits;
}
// end watched-flag accessors

pub fn reset_counters_for_stage(progress: &mut Progress, next_stage: u32) {
    let old_group = crate::progression::shine_stage(progress.stage);
    let new_group = crate::progression::shine_stage(next_stage);
    if old_group != new_group {
        progress.gold_coin_count = 0u32;
    }
    progress.red_coin_count = 0u32;
    progress.coin_taken_mask = 0u64;
    progress.collected = 0u32;
    progress.mask = 0u32;
    progress.enemy_mask = 0u64;
}

fn empty_progress() -> Progress {
    let coords = crate::progression::legacy_coords(0u32);
    Progress {
        mask: 0u32,
        collected: 0u32,
        episode: 0u32,
        shines: 0u32,
        enemy_mask: 0u64,
        shine_flags: 0u128,
        stage: coords.0,
        scenario: coords.1,
        flags: 0u32,
        movie_flags: WATCHED_OPENING_BIT,
        gold_coin_count: 0u32,
        red_coin_count: 0u32,
        coin_record: [0u32; COIN_RECORD_COUNT],
        blue_coin_flags: [0u64; BLUE_FLAG_WORDS],
        coin_taken_mask: 0u64,
    }
}

pub fn load_progress() -> Progress {
    let grant = match save_grant() {
        Some(value) => value,
        None => return empty_progress(),
    };
    let handle = match crate::gamepkg::file_open_existing(grant, "sms-progress.bin") {
        Ok(value) => value,
        Err(_) => return empty_progress(),
    };
    let size = match crate::gamepkg::file_size(handle) {
        Ok(value) => value,
        Err(_) => {
            let _ = crate::gamepkg::file_close(handle);
            return empty_progress();
        }
    };
    if size < 8u64 {
        let _ = crate::gamepkg::file_close(handle);
        return empty_progress();
    }
    let mut raw = [0u8; SAVE_LEN];
    let got = match crate::gamepkg::file_read(handle, 0u64, &mut raw) {
        Ok(value) => value,
        Err(_) => {
            let _ = crate::gamepkg::file_close(handle);
            return empty_progress();
        }
    };
    let _ = crate::gamepkg::file_close(handle);
    if got >= 16usize && raw[0] == b'S' && raw[1] == b'M' && raw[2] == b'S' && raw[3] == b'3' {
        return load_sms3(&raw, got);
    }
    if got >= 16usize && raw[0] == b'S' && raw[1] == b'M' && raw[2] == b'S' && raw[3] == b'2' {
        let mut result = empty_progress();
        let mut shines = raw[13] as u32;
        if shines > 120u32 { shines = 120u32; }
        let old_mask = crate::bytes::be32(&raw, 4) as u32;
        let mask = map_legacy_mask(old_mask);
        result.mask = mask;
        result.collected = crate::bytes::be32(&raw, 8) as u32;
        result.episode = raw[12] as u32;
        result.shines = shines;
        result.enemy_mask = legacy_enemy_mask(mask);
        result.movie_flags = MOVIE_SEEN_ENTRANCE | WATCHED_OPENING_BIT;
        let coords = crate::progression::legacy_coords(result.episode);
        result.stage = coords.0;
        result.scenario = coords.1;
        return result;
    }
    if got >= 8usize && raw[0] == b'S' && raw[1] == b'M' && raw[2] == b'S' && raw[3] == b'1' {
        let mut result = empty_progress();
        let bits = crate::bytes::be32(&raw, 4) as u32 & 0xffu32;
        let mask = map_legacy_mask(bits);
        result.mask = mask;
        result.collected = bit_count(bits & 0x3fu32);
        result.enemy_mask = legacy_enemy_mask(mask);
        result.movie_flags = MOVIE_SEEN_ENTRANCE | WATCHED_OPENING_BIT;
        return result;
    }
    empty_progress()
}

fn load_sms3(raw: &[u8; SAVE_LEN], got: usize) -> Progress {
    let mut result = empty_progress();
    let mut shines = (raw[13] & SAVE_VALUE_MASK) as u32;
    if shines > 120u32 { shines = 120u32; }
    result.mask = crate::bytes::be32(raw, 4) as u32;
    result.collected = crate::bytes::be32(raw, 8) as u32;
    result.episode = (raw[12] & SAVE_VALUE_MASK) as u32;
    result.shines = shines;
    let mut enemy_mask = 0u64;
    if got >= 22usize {
        let high = crate::bytes::be32(raw, 14) as u64;
        let low = crate::bytes::be32(raw, 18) as u64;
        enemy_mask = (high << 32) | low;
    } else if got >= 16usize {
        enemy_mask = (crate::bytes::be16(raw, 14) as u64) & 0x7ffu64;
    }
    if enemy_mask == 0u64 {
        enemy_mask = legacy_enemy_mask(result.mask);
    }
    result.enemy_mask = enemy_mask;
    if got >= LEGACY_SAVE_LEN {
        let mut value = 0u128;
        let mut index = 0usize;
        while index < SHINE_FLAG_BYTES {
            value = value | ((raw[22usize + index] as u128) << (index * 8usize));
            index += 1usize;
        }
        result.shine_flags = value;
        result.stage = (raw[37] & SAVE_VALUE_MASK) as u32;
        result.flags = (raw[38] & SAVE_VALUE_MASK) as u32;
        result.scenario = raw[39] as u32;
        let extension_present =
            got >= SAVE_LEN && marker_valid(raw) && watched_extension_present(raw);
        deserialize_watched_flags(raw, &mut result, extension_present);
    } else {
        let coords = crate::progression::legacy_coords(result.episode);
        result.stage = coords.0;
        result.scenario = coords.1;
        result.movie_flags = MOVIE_SEEN_ENTRANCE | WATCHED_PLANE_CRASH_BIT | WATCHED_OPENING_BIT;
    }
    if got >= SAVE_LEN && marker_valid(raw) {
        result.gold_coin_count = crate::bytes::be32(raw, 40usize) as u32;
        result.red_coin_count = crate::bytes::be32(raw, 44usize) as u32;
        let mut record_index = 0usize;
        while record_index < COIN_RECORD_COUNT {
            result.coin_record[record_index] = crate::bytes::be32(raw, 48usize + record_index * 4usize) as u32;
            record_index += 1usize;
        }
        let mut flag_index = 0usize;
        while flag_index < BLUE_FLAG_WORDS {
            result.blue_coin_flags[flag_index] = crate::bytes::be64(raw, 84usize + flag_index * 8usize);
            flag_index += 1usize;
        }
        result.coin_taken_mask = crate::bytes::be64(raw, 148usize);
    }
    result
}

fn marker_valid(raw: &[u8; SAVE_LEN]) -> bool {
    let mut index = 0usize;
    while index < COIN_EXT_MARKER.len() {
        if raw[156usize + index] != COIN_EXT_MARKER[index] { return false; }
        index += 1usize;
    }
    true
}

pub fn store_progress(progress: &Progress) {
    let grant = match save_grant() {
        Some(value) => value,
        None => return,
    };
    let handle = match crate::gamepkg::file_open(grant, true, "sms-progress.bin") {
        Ok(value) => value,
        Err(_) => match crate::gamepkg::file_create_new(grant, "sms-progress.bin") {
            Ok(value) => value,
            Err(_) => return,
        },
    };
    let mut raw = [0u8; SAVE_LEN];
    raw[0] = b'S';
    raw[1] = b'M';
    raw[2] = b'S';
    raw[3] = b'3';
    crate::bytes::put_be32(&mut raw, 4, progress.mask);
    crate::bytes::put_be32(&mut raw, 8, progress.collected);
    let mut stored_episode = progress.episode;
    if stored_episode > 127u32 { stored_episode = 127u32; }
    raw[12] = stored_episode as u8;
    let mut stored_shines = progress.shines;
    if stored_shines > 120u32 { stored_shines = 120u32; }
    raw[13] = stored_shines as u8;
    let high_enemies = (progress.enemy_mask >> 32) as u32;
    let low_enemies = progress.enemy_mask as u32;
    crate::bytes::put_be32(&mut raw, 14, high_enemies);
    crate::bytes::put_be32(&mut raw, 18, low_enemies);
    let mut value = progress.shine_flags;
    let mut index = 0usize;
    while index < SHINE_FLAG_BYTES {
        raw[22usize + index] = value as u8;
        value = value >> 8usize;
        index += 1usize;
    }
    raw[37] = (progress.stage & 0x7fu32) as u8;
    raw[38] = (progress.flags & 0x7fu32) as u8;
    serialize_watched_flags(&mut raw, progress);
    if progress.scenario > 255u32 {
        raw[39] = 255u8;
    } else {
        raw[39] = progress.scenario as u8;
    }
    crate::bytes::put_be32(&mut raw, 40usize, progress.gold_coin_count);
    crate::bytes::put_be32(&mut raw, 44usize, progress.red_coin_count);
    let mut record_index = 0usize;
    while record_index < COIN_RECORD_COUNT {
        crate::bytes::put_be32(&mut raw, 48usize + record_index * 4usize, progress.coin_record[record_index]);
        record_index += 1usize;
    }
    let mut flag_index = 0usize;
    while flag_index < BLUE_FLAG_WORDS {
        crate::bytes::put_be64(&mut raw, 84usize + flag_index * 8usize, progress.blue_coin_flags[flag_index]);
        flag_index += 1usize;
    }
    crate::bytes::put_be64(&mut raw, 148usize, progress.coin_taken_mask);
    let mut marker_index = 0usize;
    while marker_index < COIN_EXT_MARKER.len() {
        raw[156usize + marker_index] = COIN_EXT_MARKER[marker_index];
        marker_index += 1usize;
    }
    let _ = crate::gamepkg::file_write(handle, 0u64, &raw);
    let _ = crate::gamepkg::file_close(handle);
}

fn save_grant() -> Option<u64> {
    let list = crate::gamepkg::grants().ok()?;
    let mut index = 0usize;
    while index < list.len() {
        let kind = list[index].kind as u64;
        if kind == 2u64 {
            return Some(list[index].id);
        }
        index += 1usize;
    }
    None
}

fn map_legacy_mask(old: u32) -> u32 {
    let mut mask = old & 0x0000003fu32;
    if (old & 0x00000010u32) != 0u32 { mask = mask | 0x00040000u32; }
    if (old & 0x00000020u32) != 0u32 { mask = mask | 0x00080000u32; }
    if (old & 0x00000040u32) != 0u32 { mask = mask | 0x00200000u32; }
    if (old & 0x00000080u32) != 0u32 { mask = mask | 0x00400000u32; }
    if (old & 0x00000200u32) != 0u32 { mask = mask | 0x00800000u32; }
    if (old & 0x00000400u32) != 0u32 { mask = mask | 0x01000000u32; }
    mask
}

fn legacy_enemy_mask(mask: u32) -> u64 {
    let mut result = 0u64;
    if (mask & 0x00040000u32) != 0u32 { result = result | 0x0001u64; }
    if (mask & 0x00080000u32) != 0u32 { result = result | 0x0002u64; }
    if (mask & 0x00100000u32) != 0u32 { result = result | 0x0004u64; }
    result
}

fn bit_count(value: u32) -> u32 {
    let mut bits = value;
    let mut total = 0u32;
    while bits != 0u32 {
        total += bits & 1u32;
        bits >>= 1u32;
    }
    total
}
