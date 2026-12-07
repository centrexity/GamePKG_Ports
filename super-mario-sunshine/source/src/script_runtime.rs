// Bounded gameplay-side SPCB watcher runtime. The parser/interpreter in
// spc_script.rs stays self-contained; this module only discovers scripts from
// stage/common archives, supplies bounded query return values, consumes call
// records by name, and reports native state changes. Presentation builtins are
// recorded but never guessed.

pub const SCRIPT_WATCHER_CAP: usize = 8usize;
pub const SCRIPT_NAME_CAP: usize = 32usize;
pub const SCRIPT_FLAG_CAP: usize = 64usize;
pub const SCRIPT_TIMER_CAP: usize = 16usize;
pub const SCRIPT_SE_CAP: usize = 4usize;
pub const SCRIPT_STEP_BUDGET: i32 = 1024i32;
pub const SCRIPT_NONE: u32 = 0xffffu32;
pub const SCRIPT_FLAG_NONE: u32 = 0xffff_ffffu32;
pub const SCRIPT_CARD_BOOL_END: u32 = 0x103b4u32;
pub const SCRIPT_CARD_INT_END: u32 = 0x20015u32;
pub const SCRIPT_GAME_BOOL_END: u32 = 0x3001du32;
pub const SCRIPT_GAME_INT_END: u32 = 0x40005u32;
pub const SCRIPT_STAGE_BOOL_END: u32 = 0x50064u32;
pub const SCRIPT_STAGE_INT_END: u32 = 0x60064u32;
pub const SCRIPT_SAVED_OPTION_BOOL_END: u32 = 0x70003u32;
pub const SCRIPT_SAVED_OPTION_INT_END: u32 = 0x80001u32;
pub const SCRIPT_OPTION_BOOL_END: u32 = 0x90002u32;
pub const SCRIPT_OPTION_INT_END: u32 = 0xa0002u32;
pub const SCRIPT_MSF_RED_COIN_COUNT: i32 = 393216i32;
pub const SCRIPT_MSF_RED_COIN_SWITCH: u32 = 327689u32;
// Bounded generated red-coin mirror. These are fixed guest states, not actor
// handles or retail object lifetimes. The name bytes come from scene metadata
// at /data/scene/<stage>/map/scene.bin ("赤コイン 0".."赤コイン 7").
pub const SCRIPT_RED_COIN_SPAWN_CAP: usize = 8usize;
pub const SCRIPT_RED_COIN_UNTOUCHABLE_FRAMES: u32 = 120u32;
pub const SCRIPT_RED_COIN_TIMER_TICKS_PER_SECOND: u32 = 120u32;
pub const SCRIPT_RED_COIN_TIMER_CENTISECONDS_PER_SECOND: u32 = 100u32;
// "赤コイン用スイッチ", 18 Shift-JIS bytes; the switch is identity evidence
// only. This mirror never dereferences a name-registry handle as an actor.
pub const SCRIPT_RED_COIN_SWITCH_NAME: [u8; 18usize] = [
    0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x97u8, 0x70u8,
    0x83u8, 0x58u8, 0x83u8, 0x43u8, 0x83u8, 0x62u8, 0x83u8, 0x60u8,
];
pub const SCRIPT_RED_COIN_GENERATED_NAMES: [[u8; 10usize]; 8usize] = [
    [0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x20u8, 0x30u8],
    [0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x20u8, 0x31u8],
    [0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x20u8, 0x32u8],
    [0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x20u8, 0x33u8],
    [0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x20u8, 0x34u8],
    [0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x20u8, 0x35u8],
    [0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x20u8, 0x36u8],
    [0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x20u8, 0x37u8],
];
pub const SCRIPT_MSF_SHINE_COUNT: u32 = 0x40000u32;
pub const SCRIPT_MSF_GOLD_COIN_COUNT: u32 = 0x40002u32;
pub const SCRIPT_MSF_EPISODE: u32 = 0x40003u32;
// EventWatcher.cpp changeSunglass: one argument, exact system/shine flag ids
// and the two bounded fade request ids. Model fades stay host-side.
pub const SCRIPT_SUNGLASS_ARG_CAP: u32 = 1u32;
pub const SCRIPT_SUNGLASS_ARG_WEAR: i32 = 0i32;
pub const SCRIPT_SUNGLASS_ARG_TAKE_OFF: i32 = 1i32;
pub const SCRIPT_FLAG_SUNGLASSES: u32 = 0x5000Du32;
pub const SCRIPT_FLAG_SHINE_10077: u32 = 0x10077u32;
pub const SCRIPT_SUNGLASS_FADE_WEAR: u8 = 2u8;
pub const SCRIPT_SUNGLASS_FADE_TAKE_OFF: u8 = 3u8;
pub const SCRIPT_TIMER_MODE_NONE: u8 = 0u8;
pub const SCRIPT_TIMER_MODE_COUNT_UP: u8 = 1u8;
pub const SCRIPT_TIMER_MODE_COUNT_DOWN: u8 = 2u8;
pub const SCRIPT_TIMER_MODE_MOVE: u8 = 3u8;
pub const SCRIPT_TIMER_DISPLAY_CAP: i32 = 599999i32;
pub const SCRIPT_BGM_SKY_AND_SEA: u32 = 0x80010020u32;
pub const SCRIPT_BGM_MONTE_RACE: u32 = 0x8001002fu32;
pub const SCRIPT_BGM_MONTE_FANFARE: u32 = 0x80010026u32;
pub const SCRIPT_SE_RACE_START: u32 = 0x4851u32;
// Bounded print / maniCoinFallDown intent. Exact Shift-JIS text is compared in
// place; the guest publishes only fixed ids. No console or particle work.
pub const SCRIPT_PRINT_INTENT_KAGE_GATE_ARRIVED: u8 = 1u8;
pub const SCRIPT_PRINT_INTENT_MARIO_GATE_NEAR: u8 = 2u8;
pub const SCRIPT_MANI_COIN_FALL_INTENT_REQUEST: u8 = 1u8;
pub const SCRIPT_PRINT_KAGE_GATE_ARRIVED_TEXT: [u8; 27usize] = [
    0x83u8, 0x4au8, 0x83u8, 0x51u8, 0x83u8, 0x7du8, 0x83u8, 0x8au8, 0x83u8, 0x49u8,
    0x82u8, 0xaau8, 0x83u8, 0x51u8, 0x81u8, 0x5bu8, 0x83u8, 0x67u8, 0x82u8, 0xc9u8,
    0x92u8, 0x85u8, 0x82u8, 0xa2u8, 0x82u8, 0xbdu8, 0x0au8,
];
pub const SCRIPT_PRINT_MARIO_GATE_NEAR_TEXT: [u8; 25usize] = [
    0x83u8, 0x7du8, 0x83u8, 0x8au8, 0x83u8, 0x49u8, 0x82u8, 0xaau8, 0x83u8, 0x51u8,
    0x81u8, 0x5bu8, 0x83u8, 0x67u8, 0x82u8, 0xc9u8, 0x8bu8, 0xdfu8, 0x82u8, 0xc3u8,
    0x82u8, 0xa2u8, 0x82u8, 0xbdu8, 0x0au8,
];
pub const SCRIPT_TEXT_CAP: usize = 32usize;
pub const SCRIPT_STAGE_NONE: u32 = 0xffff_ffffu32;
pub const SCRIPT_SLOT_POLLUTION: u16 = 16u16;
pub const SCRIPT_SLOT_NEAR_ACTORS: u16 = 17u16;
pub const SCRIPT_SLOT_NEAR_SAME_ACTORS: u16 = 18u16;
pub const SCRIPT_SLOT_WARP_MARIO: u16 = 19u16;
pub const SCRIPT_SLOT_WARP_FRONT: u16 = 20u16;
pub const SCRIPT_SLOT_FORCE_CLOSE_TALK: u16 = 21u16;
pub const SCRIPT_SLOT_ACTOR_FLAG_SET: u16 = 22u16;
pub const SCRIPT_SLOT_ACTOR_FLAG_QUERY: u16 = 23u16;
pub const SCRIPT_SLOT_DUMMY_NPC_CONNECT: u16 = 24u16;
pub const SCRIPT_SLOT_EMARIO_DOWN_QUERY: u16 = 25u16;
pub const SCRIPT_SLOT_EMARIO_GOAL_QUERY: u16 = 26u16;
pub const SCRIPT_SLOT_EMARIO_STATE: u16 = 27u16;
pub const SCRIPT_SLOT_CUBE_QUERY: u16 = 28u16;
pub const SCRIPT_SLOT_WOODBOX_QUERY: u16 = 29u16;
// Bounded guest mode shadow. This is not MarDirector truth and starts no
// camera; it only records an explicit two-tick demo request.
pub const SCRIPT_DEMO_TICK_BUDGET: u32 = 2u32;
pub const SCRIPT_DEMO_CAMERA_DPT: u8 = 1u8;
pub const SCRIPT_DEMO_CAMERA_GATE: u8 = 2u8;
pub const SCRIPT_DEMO_CAMERA_START: u8 = 3u8;
// "dpt_lookup_camera", 17 bytes (ASCII).
pub const SCRIPT_DEMO_CAMERA_DPT_NAME: [u8; 17usize] = [
    0x64u8, 0x70u8, 0x74u8, 0x5fu8, 0x6cu8, 0x6fu8, 0x6fu8, 0x6bu8, 0x75u8, 0x70u8, 0x5fu8,
    0x63u8, 0x61u8, 0x6du8, 0x65u8, 0x72u8, 0x61u8,
];
// "影マリオゲートお絵かきカメラ", 28 bytes (exact Shift-JIS audit bytes).
pub const SCRIPT_DEMO_CAMERA_GATE_NAME: [u8; 28usize] = [
    0x89u8, 0x65u8, 0x83u8, 0x7du8, 0x83u8, 0x8au8, 0x83u8, 0x49u8, 0x83u8, 0x51u8, 0x81u8,
    0x5bu8, 0x83u8, 0x67u8, 0x82u8, 0xa8u8, 0x8au8, 0x47u8, 0x82u8, 0xa9u8, 0x82u8, 0xabu8,
    0x83u8, 0x4au8, 0x83u8, 0x81u8, 0x83u8, 0x89u8,
];
// "startcamera", 11 bytes (ASCII).
pub const SCRIPT_DEMO_CAMERA_START_NAME: [u8; 11usize] = [
    0x73u8, 0x74u8, 0x61u8, 0x72u8, 0x74u8, 0x63u8, 0x61u8, 0x6du8, 0x65u8, 0x72u8, 0x61u8,
];
pub const SCRIPT_LIVE_FLAG_DEAD: u32 = 0x1u32;
pub const SCRIPT_LIVE_FLAG_HIDDEN: u32 = 0x2u32;
pub const SCRIPT_LIVE_FLAG_CLIPPED_OUT: u32 = 0x4u32;
pub const SCRIPT_LIVE_FLAG_DONT_TALK: u32 = 0x10000u32;
pub const SCRIPT_LIVE_FLAG_TALK_REQUESTED: u32 = 0x40000u32;
pub const SCRIPT_HIT_FILTER_NO_COLLISION: u32 = 0x1u32;
pub const SCRIPT_JET_BALLOON_CAP: usize = 2usize;
pub const SCRIPT_JET_BALLOON_NOZZLE_0_COUNT: u32 = 8u32;
pub const SCRIPT_JET_BALLOON_NOZZLE_1_COUNT: u32 = 10u32;
// Bounded E-Mario/Shadow Mario state table. Eight entries cover the two gate
// scripts without unbounded growth; all keys are resolved registry handles.
pub const SCRIPT_EMARIO_STATE_CAP: usize = 8usize;
// Bounded area-cube table: dolpic5 has two records; eight covers the scanned
// stage tables without unbounded growth. Woodboxes are retail indices 1..10.
pub const SCRIPT_CUBE_CAP: usize = 8usize;
pub const SCRIPT_WOODBOX_CAP: usize = 10usize;
pub const SCRIPT_TRANS_SCALE_CAP: usize = 4usize;
// Exact EMDoing values from EnemyMario.hpp and enemyMario.cpp.
pub const SCRIPT_EM_DOING_DOWN_ANIMATION: u8 = 0x0fu8;
pub const SCRIPT_EM_DOING_REACHED_GATE: u8 = 0x18u8;
pub const SCRIPT_EM_DOING_RUN_AWAY_TO_NEAREST_NODE: u8 = 0x10u8;
pub const SCRIPT_EM_DOING_GATE_DRAWING: u8 = 0x17u8;
pub const SCRIPT_EM_DOING_DISAPPEAR: u8 = 0x09u8;
// Exact EMDoing state entered by TEMario::startMonteReplay.
pub const SCRIPT_EM_DOING_REPLAY_TO_GOAL: u8 = 0x19u8;
// Retail audit records use replay ids 0, 1 and 2 only.
pub const SCRIPT_MONTEMAN_REPLAY_ID_MAX: i32 = 2i32;
// Exact Shift-JIS instance name searched by EventWatcher::startMonteman.
pub const SCRIPT_MONTEMAN_NAME: [u8; 10usize] = [
    0x83u8, 0x82u8, 0x83u8, 0x93u8, 0x83u8, 0x65u8, 0x83u8, 0x7du8, 0x83u8, 0x93u8,
];
// Exact Shift-JIS dummy NPC name used by `__forceStartTalkExceptNpc`.
pub const SCRIPT_DUMMY_NPC_NAME: [u8; 12usize] = [
    0x83u8, 0x5fu8, 0x83u8, 0x7eu8, 0x81u8, 0x5bu8,
    0x82u8, 0x6du8, 0x82u8, 0x6fu8, 0x82u8, 0x62u8,
];

// Exact Shift-JIS literals from the retail timer/red-coin SPCB files. Dispatch
// is by symbol name and these argument strings, never by script-local symbol
// index. The shine/camera pair is used by 24 scanned stage scripts.
pub const SCRIPT_SHINE_RED_COIN_NAME: [u8; 22usize] = [
    0x83u8, 0x56u8, 0x83u8, 0x83u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x81u8, 0x69u8,
    0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x97u8, 0x70u8,
    0x81u8, 0x6au8,
];
pub const SCRIPT_CAMERA_RED_COIN_NAME: [u8; 22usize] = [
    0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x83u8, 0x56u8,
    0x83u8, 0x83u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x83u8, 0x4au8, 0x83u8, 0x81u8,
    0x83u8, 0x89u8,
];
pub const SCRIPT_HIDDEN_SIGN_NPC_NAME: [u8; 18usize] = [
    0x8cu8, 0xa9u8, 0x82u8, 0xa6u8, 0x82u8, 0xc8u8, 0x82u8, 0xa2u8, 0x8au8, 0xc5u8,
    0x94u8, 0xc2u8, 0x82u8, 0x6du8, 0x82u8, 0x6fu8, 0x82u8, 0x62u8,
];
// Exact Shift-JIS target used by the five retail dolpic manievent scripts that
// call setEventID. The event belongs to the named Shine object, not the global
// Shine flag.
pub const SCRIPT_MANI_SHINE_NAME: [u8; 20usize] = [
    0x83u8, 0x56u8, 0x83u8, 0x83u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x81u8, 0x69u8,
    0x83u8, 0x7du8, 0x83u8, 0x6au8, 0x89u8, 0xaeu8, 0x97u8, 0x70u8, 0x81u8, 0x6au8,
];
// Retail woodbox Shine names from EventWatcher.cpp. `appearShineForWoodBox`
// receives an index, not an event ID or a Shine name.
pub const SCRIPT_WOODBOX_SHINE_1_NAME: [u8; 22usize] = [
    0x96u8, 0xd8u8, 0x94u8, 0xa0u8, 0x83u8, 0x51u8, 0x81u8, 0x5bu8, 0x83u8, 0x80u8,
    0x97u8, 0x70u8, 0x83u8, 0x56u8, 0x83u8, 0x83u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8,
    0x82u8, 0x50u8,
];
pub const SCRIPT_WOODBOX_SHINE_2_NAME: [u8; 22usize] = [
    0x96u8, 0xd8u8, 0x94u8, 0xa0u8, 0x83u8, 0x51u8, 0x81u8, 0x5bu8, 0x83u8, 0x80u8,
    0x97u8, 0x70u8, 0x83u8, 0x56u8, 0x83u8, 0x83u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8,
    0x82u8, 0x51u8,
];
pub const SCRIPT_WOODBOX_CAMERA_NAME: [u8; 26usize] = [
    0x96u8, 0xd8u8, 0x94u8, 0xa0u8, 0x83u8, 0x51u8, 0x81u8, 0x5bu8, 0x83u8, 0x80u8,
    0x97u8, 0x70u8, 0x83u8, 0x56u8, 0x83u8, 0x83u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8,
    0x83u8, 0x4au8, 0x83u8, 0x81u8, 0x83u8, 0x89u8,
];
// Shift-JIS instance name of the retail area-cube table in map/tables.bin.
pub const SCRIPT_AREA_CUBE_TABLE_NAME: [u8; 22usize] = [
    0x83u8, 0x47u8, 0x83u8, 0x8au8, 0x83u8, 0x41u8, 0x83u8, 0x4cu8, 0x83u8, 0x85u8,
    0x81u8, 0x5bu8, 0x83u8, 0x75u8, 0x83u8, 0x65u8, 0x81u8, 0x5bu8, 0x83u8, 0x75u8,
    0x83u8, 0x8bu8,
];
// Shift-JIS prefix of "ゲーム木箱"; retail appends ASCII digits 1..9 or 10.
pub const SCRIPT_WOODBOX_NAME_PREFIX: [u8; 10usize] = [
    0x96u8, 0xd8u8, 0x94u8, 0xa0u8, 0x83u8, 0x51u8, 0x81u8, 0x5bu8, 0x83u8, 0x80u8,
];

struct BoundedCubeData {
    pub present: usize,
    pub center_x: [f32; SCRIPT_CUBE_CAP],
    pub center_y: [f32; SCRIPT_CUBE_CAP],
    pub center_z: [f32; SCRIPT_CUBE_CAP],
    pub rot_x: [f32; SCRIPT_CUBE_CAP],
    pub rot_y: [f32; SCRIPT_CUBE_CAP],
    pub rot_z: [f32; SCRIPT_CUBE_CAP],
    pub scale_x: [f32; SCRIPT_CUBE_CAP],
    pub scale_y: [f32; SCRIPT_CUBE_CAP],
    pub scale_z: [f32; SCRIPT_CUBE_CAP],
}

struct WoodboxTableNode {
    pub end: u32,
    pub type_name: [u8; 32usize],
    pub type_len: u8,
    pub instance_name: [u8; 32usize],
    pub instance_len: u8,
    pub payload: u32,
}

fn woodbox_be16(data: &[u8], at: usize) -> u16 {
    if at + 2usize > data.len() {
        return 0u16;
    }
    ((data[at] as u16) << 8u16) | data[at + 1usize] as u16
}

fn woodbox_be32(data: &[u8], at: usize) -> u32 {
    if at + 4usize > data.len() {
        return 0u32;
    }
    ((data[at] as u32) << 24u32)
        | ((data[at + 1usize] as u32) << 16u32)
        | ((data[at + 2usize] as u32) << 8u32)
        | data[at + 3usize] as u32
}

fn woodbox_f32(data: &[u8], at: u32) -> f32 {
    f32::from_bits(woodbox_be32(data, at as usize))
}

fn woodbox_read_string(
    data: &[u8],
    at: u32,
    end: u32,
    out: &mut [u8; 32usize],
) -> Option<(u8, u32)> {
    if at + 2u32 > end || at as usize + 2usize > data.len() {
        return None;
    }
    let len = woodbox_be16(data, at as usize);
    if at + 2u32 + len as u32 > end {
        return None;
    }
    let mut at_byte = 0usize;
    while at_byte < len as usize && at_byte < out.len() {
        out[at_byte] = data[at as usize + 2usize + at_byte];
        at_byte += 1usize;
    }
    Some((len as u8, at + 2u32 + len as u32))
}

fn woodbox_read_node(data: &[u8], off: u32, limit: u32) -> Option<WoodboxTableNode> {
    if off + 12u32 > limit || off as usize + 12usize > data.len() {
        return None;
    }
    let size = woodbox_be32(data, off as usize);
    if size < 12u32 || off + size > limit || off as usize + size as usize > data.len() {
        return None;
    }
    let end = off + size;
    let mut type_name = [0u8; 32usize];
    let type_str = woodbox_read_string(data, off + 6u32, end, &mut type_name)?;
    let key_at = type_str.1;
    if key_at + 2u32 > end {
        return None;
    }
    let mut instance_name = [0u8; 32usize];
    let inst_str = woodbox_read_string(data, key_at + 2u32, end, &mut instance_name)?;
    Some(WoodboxTableNode {
        end: end,
        type_name: type_name,
        type_len: type_str.0,
        instance_name: instance_name,
        instance_len: inst_str.0,
        payload: inst_str.1,
    })
}

fn woodbox_start_off(data: &[u8]) -> u32 {
    let len = data.len() as u32;
    let l0 = woodbox_be32(data, 0usize);
    if l0 >= 12u32 && l0 <= len {
        return 0u32;
    }
    if len >= 0x24u32 {
        let l20 = woodbox_be32(data, 0x20usize);
        if l20 >= 12u32 && l20 <= len.saturating_sub(0x20u32) {
            return 0x20u32;
        }
    }
    0u32
}

fn woodbox_node_is(node: &WoodboxTableNode, name: &[u8]) -> bool {
    let len = node.type_len as usize;
    len == name.len()
        && len <= node.type_name.len()
        && {
            let mut at = 0usize;
            while at < len {
                if node.type_name[at] != name[at] {
                    return false;
                }
                at += 1usize;
            }
            true
        }
}

fn woodbox_instance_is(node: &WoodboxTableNode, name: &[u8]) -> bool {
    let len = node.instance_len as usize;
    len == name.len()
        && len <= node.instance_name.len()
        && {
            let mut at = 0usize;
            while at < len {
                if node.instance_name[at] != name[at] {
                    return false;
                }
                at += 1usize;
            }
            true
        }
}

impl BoundedCubeData {
    fn empty() -> BoundedCubeData {
        BoundedCubeData {
            present: 0usize,
            center_x: [0.0f32; SCRIPT_CUBE_CAP],
            center_y: [0.0f32; SCRIPT_CUBE_CAP],
            center_z: [0.0f32; SCRIPT_CUBE_CAP],
            rot_x: [0.0f32; SCRIPT_CUBE_CAP],
            rot_y: [0.0f32; SCRIPT_CUBE_CAP],
            rot_z: [0.0f32; SCRIPT_CUBE_CAP],
            scale_x: [0.0f32; SCRIPT_CUBE_CAP],
            scale_y: [0.0f32; SCRIPT_CUBE_CAP],
            scale_z: [0.0f32; SCRIPT_CUBE_CAP],
        }
    }

    // TCubeGeneralInfo::load reads name, position (xyz), rotation (xyz),
    // scale (xyz), then multiplies scale by 100.0f, then u32 unk30, a skipped
    // u32, and u32 unk34. Only the first three vectors affect isInCube.
    fn parse(data: &[u8]) -> BoundedCubeData {
        let mut result = BoundedCubeData::empty();
        let start = woodbox_start_off(data);
        let root = match woodbox_read_node(data, start, data.len() as u32) {
            Some(value) => value,
            None => return result,
        };
        if !woodbox_node_is(&root, b"NameRefGrp") || root.payload + 4u32 > root.end {
            return result;
        }
        let child_total = woodbox_be32(data, root.payload as usize);
        let mut cursor = root.payload + 4u32;
        let mut child_at = 0u32;
        while child_at < child_total && cursor + 12u32 <= root.end {
            let child = match woodbox_read_node(data, cursor, root.end) {
                Some(value) => value,
                None => return result,
            };
            if woodbox_node_is(&child, b"CubeGeneralInfoTable")
                && woodbox_instance_is(&child, &SCRIPT_AREA_CUBE_TABLE_NAME)
            {
                if child.payload + 4u32 > child.end {
                    return result;
                }
                let record_total = woodbox_be32(data, child.payload as usize);
                let mut record_cursor = child.payload + 4u32;
                let mut record_at = 0u32;
                while record_at < record_total && result.present < SCRIPT_CUBE_CAP {
                    let record = match woodbox_read_node(data, record_cursor, child.end) {
                        Some(value) => value,
                        None => return result,
                    };
                    let p = record.payload;
                    if p + 48u32 > record.end {
                        return result;
                    }
                    let at = result.present;
                    result.center_x[at] = woodbox_f32(data, p);
                    result.center_y[at] = woodbox_f32(data, p + 4u32);
                    result.center_z[at] = woodbox_f32(data, p + 8u32);
                    result.rot_x[at] = woodbox_f32(data, p + 12u32);
                    result.rot_y[at] = woodbox_f32(data, p + 16u32);
                    result.rot_z[at] = woodbox_f32(data, p + 20u32);
                    result.scale_x[at] = woodbox_f32(data, p + 24u32) * 100.0f32;
                    result.scale_y[at] = woodbox_f32(data, p + 28u32) * 100.0f32;
                    result.scale_z[at] = woodbox_f32(data, p + 32u32) * 100.0f32;
                    result.present += 1usize;
                    record_cursor = record.end;
                    record_at += 1u32;
                }
            }
            cursor = child.end;
            child_at += 1u32;
        }
        result
    }
}

fn woodbox_name(index: u32) -> ([u8; 12usize], u32) {
    let mut name = [0u8; 12usize];
    let mut at = 0usize;
    while at < SCRIPT_WOODBOX_NAME_PREFIX.len() {
        name[at] = SCRIPT_WOODBOX_NAME_PREFIX[at];
        at += 1usize;
    }
    if index >= 10u32 {
        name[10usize] = 0x31u8;
        name[11usize] = 0x30u8;
        (name, 12u32)
    } else {
        name[10usize] = 0x30u8 + index as u8;
        (name, 11u32)
    }
}

fn woodbox_short_angle(degrees: f32) -> f32 {
    let scaled = -degrees * (65536.0f32 / 360.0f32);
    let rounded = if scaled >= 0.0f32 {
        f32::floor(scaled + 0.5f32)
    } else {
        f32::ceil(scaled - 0.5f32)
    };
    rounded * (360.0f32 / 65536.0f32) * std::f32::consts::PI / 180.0f32
}

pub struct ScriptWatcher {
    pub active: bool,
    pub name: [u8; SCRIPT_NAME_CAP],
    pub name_len: u32,
    pub interp: crate::spc_script::SpcInterp,
}

impl Clone for ScriptWatcher {
    fn clone(&self) -> ScriptWatcher {
        ScriptWatcher {
            active: self.active,
            name: self.name,
            name_len: self.name_len,
            interp: self.interp.clone(),
        }
    }
}

pub struct ScriptInput {
    pub red_coin_count: u32,
    pub gold_coin_count: u32,
    pub shine_count: u32,
    pub talk_mode: u32,
    pub switch_pressed: u32,
    pub red_coin_switch_timer: u32,
    pub scene_shine_event: u32,
    pub step: f32,
    pub hero_x: f32,
    pub hero_y: f32,
    pub hero_z: f32,
    pub hero_angle: f32,
    pub pollution_degree: u32,
    pub talk_ui_mode: u32,
    pub talk_selected: i32,
}

impl ScriptInput {
    pub fn empty() -> ScriptInput {
        ScriptInput {
            red_coin_count: 0u32,
            gold_coin_count: 0u32,
            shine_count: 0u32,
            talk_mode: 0u32,
            switch_pressed: 0u32,
            red_coin_switch_timer: 0u32,
            scene_shine_event: SCRIPT_NONE,
            step: 0.0f32,
            hero_x: 0.0f32,
            hero_y: 0.0f32,
            hero_z: 0.0f32,
            hero_angle: 0.0f32,
            pollution_degree: 0u32,
            talk_ui_mode: 0u32,
            talk_selected: 0i32,
        }
    }
}

pub struct ScriptOutcome {
    pub dispatch_count: u32,
    pub active_watchers: u32,
    pub shine_event: u32,
    pub event_id: u32,
    pub start_miss: u32,
    pub game_over: u32,
    pub talk_msg: u32,
    pub last_error: u32,
    pub shine_name: [u8; SCRIPT_TEXT_CAP],
    pub shine_name_len: u32,
    pub demo_name: [u8; SCRIPT_TEXT_CAP],
    pub demo_name_len: u32,
    pub bgm_start: u32,
    pub bgm_stop: u32,
    pub se_ids: [u32; SCRIPT_SE_CAP],
    pub se_count: u32,
    pub view_handle: u32,
    pub hide_npc: u32,
    pub red_coin_timer: u32,
    pub red_coin_spawn_count: u32,
    pub red_coin_counter: u32,
    pub jet_balloon_mask: u32,
    pub jet_balloon_counts: [u32; SCRIPT_JET_BALLOON_CAP],
    pub timer_stop: u32,
    pub timer_stop_red_coin: u32,
    pub force_talk: u32,
    pub event_target_scene: u32,
    pub shine_target_scene: u32,
    pub kill_shine_scene: u32,
    pub requested_stage: u32,
    pub requested_scenario: u32,
    pub warp_request: u32,
    pub warp_x: f32,
    pub warp_y: f32,
    pub warp_z: f32,
    pub warp_angle: f32,
    pub place_actor: u32,
    pub place_actor_x: f32,
    pub place_actor_y: f32,
    pub place_actor_z: f32,
    pub place_actor_rot_y: f32,
    pub force_close_talk: u32,
    pub emario_handles: [u32; SCRIPT_EMARIO_STATE_CAP],
    pub emario_doing: [u8; SCRIPT_EMARIO_STATE_CAP],
    pub emario_balloon_msg: [i32; SCRIPT_EMARIO_STATE_CAP],
    pub emario_balloon_duration: [i32; SCRIPT_EMARIO_STATE_CAP],
    pub emario_count: usize,
    pub gate_handles: [u32; SCRIPT_EMARIO_STATE_CAP],
    pub gate_open: [u8; SCRIPT_EMARIO_STATE_CAP],
    pub gate_count: usize,
    pub cube_query_result: i32,
    pub woodbox_query_result: i32,
    pub woodbox_alive_total: u32,
    pub woodbox_dead_mask: u16,
    pub mario_talking: u32,
    pub trans_scale_count: usize,
    pub trans_scale_handles: [u32; SCRIPT_TRANS_SCALE_CAP],
    pub trans_scale_values: [[f32; 6usize]; SCRIPT_TRANS_SCALE_CAP],
    // Bounded guest race state. These are integers/flags, never pointers.
    pub monteman_replay_id: u8,
    pub monteman_running: u32,
    pub monteman_goal: u32,
    pub monteman_handle: u32,
    pub monteman_doing: u8,
    pub monteman_ready_go: u32,
    // Bounded sunglass/shirt state from EventWatcher.cpp changeSunglass.
    // Fade ids are recorded requests; host model work is out of scope.
    pub sunglasses_on: u32,
    pub has_shirt: u32,
    pub sunglass_fade: u8,
    // Bounded two-tick demo-shadow outcome. demo_request_active is the only
    // validity authority; the camera name/kind persist after expiry.
    pub script_mode_normal: u32,
    pub script_mode_demo: u32,
    pub demo_request_active: u32,
    pub demo_ticks_left: u32,
    pub demo_camera_kind: u8,
    pub demo_camera_name: [u8; SCRIPT_TEXT_CAP],
    pub demo_camera_name_len: u32,
    pub demo_camera_started: u32,
    // Bounded generated-coin mirror. No pooled actor, HUD, demo camera, or
    // exact lifetime is represented here.
    pub red_coin_generated_active: u32,
    pub red_coin_generated_spawn_mask: u8,
    pub red_coin_generated_taken_mask: u8,
    pub red_coin_generated_taken: u32,
    pub red_coin_generated_disappear_frames: u32,
    pub red_coin_generated_display_centiseconds: u32,
    pub red_coin_generated_complete: u32,
    // Bounded intent only. No console output or particle presentation.
    pub print_intent_mask: u8,
    pub mani_coin_fall_intent: u8,
}

impl ScriptOutcome {
    pub fn empty() -> ScriptOutcome {
        ScriptOutcome {
            dispatch_count: 0u32,
            active_watchers: 0u32,
            shine_event: SCRIPT_NONE,
            event_id: SCRIPT_NONE,
            start_miss: 0u32,
            game_over: 0u32,
            talk_msg: 0u32,
            last_error: 0u32,
            shine_name: [0u8; SCRIPT_TEXT_CAP],
            shine_name_len: 0u32,
            demo_name: [0u8; SCRIPT_TEXT_CAP],
            demo_name_len: 0u32,
            bgm_start: SCRIPT_NONE,
            bgm_stop: SCRIPT_NONE,
            se_ids: [0u32; SCRIPT_SE_CAP],
            se_count: 0u32,
            view_handle: 0u32,
            hide_npc: 0u32,
            red_coin_timer: SCRIPT_NONE,
            red_coin_spawn_count: 0u32,
            red_coin_counter: 0u32,
            jet_balloon_mask: 0u32,
            jet_balloon_counts: [0u32; SCRIPT_JET_BALLOON_CAP],
            timer_stop: 0u32,
            timer_stop_red_coin: 0u32,
            force_talk: 0u32,
            event_target_scene: SCRIPT_NONE,
            shine_target_scene: SCRIPT_NONE,
            kill_shine_scene: SCRIPT_NONE,
            requested_stage: SCRIPT_STAGE_NONE,
            requested_scenario: 0xffu32,
            warp_request: 0u32,
            warp_x: 0.0f32,
            warp_y: 0.0f32,
            warp_z: 0.0f32,
            warp_angle: 0.0f32,
            place_actor: SCRIPT_STAGE_NONE,
            place_actor_x: 0.0f32,
            place_actor_y: 0.0f32,
            place_actor_z: 0.0f32,
            place_actor_rot_y: 0.0f32,
            force_close_talk: 0u32,
            emario_handles: [0u32; SCRIPT_EMARIO_STATE_CAP],
            emario_doing: [0u8; SCRIPT_EMARIO_STATE_CAP],
            emario_balloon_msg: [0i32; SCRIPT_EMARIO_STATE_CAP],
            emario_balloon_duration: [0i32; SCRIPT_EMARIO_STATE_CAP],
            emario_count: 0usize,
            gate_handles: [0u32; SCRIPT_EMARIO_STATE_CAP],
            gate_open: [0u8; SCRIPT_EMARIO_STATE_CAP],
            gate_count: 0usize,
            cube_query_result: 0i32,
            woodbox_query_result: 0i32,
            woodbox_alive_total: SCRIPT_WOODBOX_CAP as u32,
            woodbox_dead_mask: 0u16,
            mario_talking: 0u32,
            trans_scale_count: 0usize,
            trans_scale_handles: [0u32; SCRIPT_TRANS_SCALE_CAP],
            trans_scale_values: [[0.0f32; 6usize]; SCRIPT_TRANS_SCALE_CAP],
            monteman_replay_id: 0u8,
            monteman_running: 0u32,
            monteman_goal: 0u32,
            monteman_handle: 0u32,
            monteman_doing: 0u8,
            monteman_ready_go: 0u32,
            sunglasses_on: 0u32,
            has_shirt: 0u32,
            sunglass_fade: 0u8,
            script_mode_normal: 1u32,
            script_mode_demo: 0u32,
            demo_request_active: 0u32,
            demo_ticks_left: 0u32,
            demo_camera_kind: 0u8,
            demo_camera_name: [0u8; SCRIPT_TEXT_CAP],
            demo_camera_name_len: 0u32,
            demo_camera_started: 0u32,
            red_coin_generated_active: 0u32,
            red_coin_generated_spawn_mask: 0u8,
            red_coin_generated_taken_mask: 0u8,
            red_coin_generated_taken: 0u32,
            red_coin_generated_disappear_frames: 0u32,
            red_coin_generated_display_centiseconds: 0u32,
            red_coin_generated_complete: 0u32,
            print_intent_mask: 0u8,
            mani_coin_fall_intent: 0u8,
        }
    }
}

pub struct ScriptRuntime {
    pub watchers: Vec<ScriptWatcher>,
    pub registry: crate::name_registry::NameRegistry,
    pub flag_ids: [u32; SCRIPT_FLAG_CAP],
    pub flags: [u32; SCRIPT_FLAG_CAP],
    pub timers: [i32; SCRIPT_TIMER_CAP],
    pub timer_frac: [f32; SCRIPT_TIMER_CAP],
    pub timer_mode: [u8; SCRIPT_TIMER_CAP],
    pub timer_limit: [i32; SCRIPT_TIMER_CAP],
    pub timer_elapsed: [i32; SCRIPT_TIMER_CAP],
    pub dispatch_count: u32,
    pub tick_count: u32,
    pub last_error: u32,
    pub shine_event: u32,
    pub event_id: u32,
    pub start_miss: u32,
    pub game_over: u32,
    pub talk_msg: u32,
    pub bgm_start: u32,
    pub bgm_stop: u32,
    pub hide_npc: u32,
    pub view_handle: u32,
    pub red_coin_counter: u32,
    pub jet_balloon_mask: u32,
    pub jet_balloon_counts: [u32; SCRIPT_JET_BALLOON_CAP],
    pub red_coin_timer: u32,
    pub red_coin_spawn_count: u32,
    pub switch_timer: u32,
    pub scene_shine_event: u32,
    pub timer_stop: u32,
    pub force_talk: u32,
    pub event_target_scene: u32,
    pub shine_target_scene: u32,
    pub kill_shine_scene: u32,
    pub requested_stage: u32,
    pub requested_scenario: u32,
    pub hero_x: f32,
    pub hero_y: f32,
    pub hero_z: f32,
    pub hero_angle: f32,
    pub pollution_degree: u32,
    pub talk_ui_mode: u32,
    pub talk_selected: i32,
    pub warp_request: u32,
    pub warp_x: f32,
    pub warp_y: f32,
    pub warp_z: f32,
    pub warp_angle: f32,
    pub place_actor: u32,
    pub place_actor_x: f32,
    pub place_actor_y: f32,
    pub place_actor_z: f32,
    pub place_actor_rot_y: f32,
    pub force_close_talk: u32,
    pub talking_handle: u32,
    pub talking_name: [u8; SCRIPT_TEXT_CAP],
    pub talking_name_len: u32,
    pub emario_handles: [u32; SCRIPT_EMARIO_STATE_CAP],
    pub emario_doing: [u8; SCRIPT_EMARIO_STATE_CAP],
    pub emario_balloon_msg: [i32; SCRIPT_EMARIO_STATE_CAP],
    pub emario_balloon_duration: [i32; SCRIPT_EMARIO_STATE_CAP],
    pub emario_count: usize,
    pub gate_handles: [u32; SCRIPT_EMARIO_STATE_CAP],
    pub gate_open: [u8; SCRIPT_EMARIO_STATE_CAP],
    pub gate_count: usize,
    pub cube_count: usize,
    pub cube_center_x: [f32; SCRIPT_CUBE_CAP],
    pub cube_center_y: [f32; SCRIPT_CUBE_CAP],
    pub cube_center_z: [f32; SCRIPT_CUBE_CAP],
    pub cube_rot_x: [f32; SCRIPT_CUBE_CAP],
    pub cube_rot_y: [f32; SCRIPT_CUBE_CAP],
    pub cube_rot_z: [f32; SCRIPT_CUBE_CAP],
    pub cube_scale_x: [f32; SCRIPT_CUBE_CAP],
    pub cube_scale_y: [f32; SCRIPT_CUBE_CAP],
    pub cube_scale_z: [f32; SCRIPT_CUBE_CAP],
    pub cube_query_result: i32,
    pub woodbox_query_result: i32,
    pub woodbox_alive_total: u32,
    pub woodbox_dead_mask: u16,
    pub mario_talking: u32,
    pub trans_scale_count: usize,
    pub trans_scale_handles: [u32; SCRIPT_TRANS_SCALE_CAP],
    pub trans_scale_values: [[f32; 6usize]; SCRIPT_TRANS_SCALE_CAP],
    // Bounded guest race state. Native replay playback stays host-side.
    pub monteman_replay_id: u8,
    pub monteman_running: u32,
    pub monteman_goal: u32,
    pub monteman_handle: u32,
    pub monteman_doing: u8,
    pub monteman_ready_go: u32,
    // Bounded sunglass state; no model swap or fade playback is performed.
    pub sunglasses_on: u32,
    pub has_shirt: u32,
    pub sunglass_fade: u8,
    // Bounded mode shadow; no host mode, camera lifecycle, or fade is claimed.
    pub script_mode_normal: u32,
    pub script_mode_demo: u32,
    pub demo_request_active: u32,
    pub demo_start_tick: u32,
    pub demo_ticks_left: u32,
    pub demo_camera_kind: u8,
    pub demo_camera_name: [u8; SCRIPT_TEXT_CAP],
    pub demo_camera_name_len: u32,
    // Bounded generated-coin mirror; host consumes these as state, not actors.
    pub red_coin_generated_active: u32,
    pub red_coin_generated_spawn_mask: u8,
    pub red_coin_generated_taken_mask: u8,
    pub red_coin_generated_taken: u32,
    pub red_coin_generated_disappear_frames: u32,
    pub red_coin_generated_display_centiseconds: u32,
    pub red_coin_generated_complete: u32,
    // Bounded intent only; host consumes these once per tick.
    pub print_intent_mask: u8,
    pub mani_coin_fall_intent: u8,
}

fn same_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut at = 0usize;
    while at < a.len() {
        if a[at] != b[at] {
            return false;
        }
        at += 1usize;
    }
    true
}

fn stored_name_eq(watcher: &ScriptWatcher, name: &[u8]) -> bool {
    let len = watcher.name_len as usize;
    if len == 0usize || len > SCRIPT_NAME_CAP {
        return false;
    }
    same_bytes(&watcher.name[0usize..len], name)
}

fn stored_name_has(watcher: &ScriptWatcher, needle: &[u8]) -> bool {
    let len = watcher.name_len as usize;
    if len == 0usize || len > SCRIPT_NAME_CAP || needle.len() == 0usize || needle.len() > len {
        return false;
    }
    let mut at = 0usize;
    while at + needle.len() <= len {
        let mut hit = true;
        let mut offset = 0usize;
        while offset < needle.len() {
            if watcher.name[at + offset] != needle[offset] {
                hit = false;
                break;
            }
            offset += 1usize;
        }
        if hit {
            return true;
        }
        at += 1usize;
    }
    false
}

fn record_is(record: &crate::spc_script::SpcCallRecord, name: &[u8]) -> bool {
    let len = record.name_len as usize;
    if len == 0usize || len > crate::spc_script::SPC_CALL_NAME_CAP {
        return false;
    }
    same_bytes(&record.name[0usize..len], name)
}

fn demo_camera_kind(name: &[u8]) -> u8 {
    if same_bytes(name, &SCRIPT_DEMO_CAMERA_DPT_NAME) {
        return SCRIPT_DEMO_CAMERA_DPT;
    }
    if same_bytes(name, &SCRIPT_DEMO_CAMERA_GATE_NAME) {
        return SCRIPT_DEMO_CAMERA_GATE;
    }
    if same_bytes(name, &SCRIPT_DEMO_CAMERA_START_NAME) {
        return SCRIPT_DEMO_CAMERA_START;
    }
    0u8
}

fn queue_script_se(outcome: &mut ScriptOutcome, sound_id: u32) {
    if sound_id == SCRIPT_NONE || outcome.se_count >= SCRIPT_SE_CAP as u32 {
        return;
    }
    let se_slot = outcome.se_count as usize;
    outcome.se_ids[se_slot] = sound_id;
    outcome.se_count += 1u32;
}

fn record_monteman_audio(
    outcome: &mut ScriptOutcome,
    record: &crate::spc_script::SpcCallRecord,
    bgm_start: &mut u32,
) -> bool {
    if record_is(record, b"startMontemanBGM") {
        *bgm_start = SCRIPT_BGM_MONTE_RACE;
        outcome.bgm_start = SCRIPT_BGM_MONTE_RACE;
        queue_script_se(outcome, SCRIPT_SE_RACE_START);
        return true;
    }
    if record_is(record, b"startMontemanFanfare") {
        *bgm_start = SCRIPT_BGM_MONTE_FANFARE;
        outcome.bgm_start = SCRIPT_BGM_MONTE_FANFARE;
        return true;
    }
    false
}

fn record_se_call(
    outcome: &mut ScriptOutcome,
    record: &crate::spc_script::SpcCallRecord,
) {
    let mut sound_id = SCRIPT_NONE;
    if record.arg_count >= 1u32 {
        let a0 = record.args[0usize].as_int();
        if record_is(record, b"startSE") {
            if a0 >= 0i32 && a0 < SCRIPT_NONE as i32 {
                sound_id = a0 as u32;
            }
        } else if a0 == 0i32 {
            sound_id = 0x4842u32;
        } else if a0 == 1i32 {
            sound_id = 0x484fu32;
        }
    }
    queue_script_se(outcome, sound_id);
}

fn record_se_dispatch(
    outcome: &mut ScriptOutcome,
    record: &crate::spc_script::SpcCallRecord,
) -> bool {
    if !record_is(record, b"startSE") && !record_is(record, b"startEventSE") {
        return false;
    }
    record_se_call(outcome, record);
    true
}

fn copy_script_name(src: &[u8]) -> ([u8; SCRIPT_TEXT_CAP], u32) {
    let mut out = [0u8; SCRIPT_TEXT_CAP];
    let mut at = 0usize;
    while at < src.len() && at < SCRIPT_TEXT_CAP {
        out[at] = src[at];
        at += 1usize;
    }
    (out, at as u32)
}

fn script_name_eq(src: &[u8], wanted: &[u8]) -> bool {
    same_bytes(src, wanted)
}

fn copied_name_eq(src: &[u8; SCRIPT_TEXT_CAP], len: u32, wanted: &[u8]) -> bool {
    let name_count = len as usize;
    if name_count > SCRIPT_TEXT_CAP || name_count != wanted.len() {
        return false;
    }
    same_bytes(&src[0usize..name_count], wanted)
}

// Exact generated-coin identity. Only the ten-byte Shift-JIS names found in
// scene metadata are accepted; sym_index and registry handles are irrelevant.
pub fn red_coin_generated_index(name: &[u8]) -> Option<usize> {
    let mut slot = 0usize;
    while slot < SCRIPT_RED_COIN_SPAWN_CAP {
        if same_bytes(name, &SCRIPT_RED_COIN_GENERATED_NAMES[slot]) {
            return Some(slot);
        }
        slot += 1usize;
    }
    None
}

fn wrap_degrees(value: f32) -> f32 {
    let mut result = value;
    while result > 180.0f32 {
        result -= 360.0f32;
    }
    while result < -180.0f32 {
        result += 360.0f32;
    }
    result
}

fn query_record_kind(record: &crate::spc_script::SpcCallRecord) -> u8 {
    if record_is(record, b"isNearActors") {
        return 1u8;
    }
    if record_is(record, b"isNearSameActors") {
        return 2u8;
    }
    if record_is(record, b"isOnLiveActorFlag") {
        return 3u8;
    }
    if record_is(record, b"getAddressFromViewObjName")
        || record_is(record, b"getNameRefHandle")
    {
        return 4u8;
    }
    if record_is(record, b"connectDummyNpc") {
        return 5u8;
    }
    if record_is(record, b"isEMarioDownWaitingToTalk") {
        return 6u8;
    }
    if record_is(record, b"isEMarioReachedToGoal") {
        return 7u8;
    }
    if record_is(record, b"isInsideCube") {
        return 8u8;
    }
    if record_is(record, b"checkWoodBox") {
        return 9u8;
    }
    0u8
}

fn record_string(
    watcher: &ScriptWatcher,
    value: &crate::spc_script::SpcValue,
) -> ([u8; SCRIPT_TEXT_CAP], u32) {
    if value.kind != crate::spc_script::SPC_KIND_STR {
        return ([0u8; SCRIPT_TEXT_CAP], 0u32);
    }
    copy_script_name(watcher.interp.binary.data_string(value.data_value))
}

fn data_index_for_name(watcher: &ScriptWatcher, name: &[u8]) -> Option<u32> {
    let data_count = watcher.interp.binary.header.data_num as usize;
    let mut data_index = 0usize;
    while data_index < data_count && data_index < watcher.interp.binary.data_extents.len() {
        if script_name_eq(
            watcher.interp.binary.data_string(data_index as u32),
            name,
        ) {
            return Some(data_index as u32);
        }
        data_index += 1usize;
    }
    None
}

fn actor_flag_set_kind(record: &crate::spc_script::SpcCallRecord) -> u8 {
    if record_is(record, b"setHide4LiveActor") {
        return 1u8;
    }
    if record_is(record, b"setDead4LiveActor") {
        return 2u8;
    }
    if record_is(record, b"setFlagNPCDontTalk") {
        return 3u8;
    }
    0u8
}

fn flag_record_kind(record: &crate::spc_script::SpcCallRecord) -> u8 {
    if record_is(record, b"setSystemFlag") {
        return 1u8;
    }
    if record_is(record, b"setOnSystemFlag") {
        return 2u8;
    }
    if record_is(record, b"setOffSystemFlag") {
        return 3u8;
    }
    0u8
}

fn flag_bank_kind(index: u32) -> u8 {
    let bank = index >> 16u32;
    if bank == 1u32 && index < SCRIPT_CARD_BOOL_END {
        return 1u8;
    }
    if bank == 2u32 && index < SCRIPT_CARD_INT_END {
        return 2u8;
    }
    if bank == 3u32 && index < SCRIPT_GAME_BOOL_END {
        return 1u8;
    }
    if bank == 4u32 && index < SCRIPT_GAME_INT_END {
        return 2u8;
    }
    if bank == 5u32 && index < SCRIPT_STAGE_BOOL_END {
        return 1u8;
    }
    if bank == 6u32 && index < SCRIPT_STAGE_INT_END {
        return 2u8;
    }
    if bank == 7u32 && index < SCRIPT_SAVED_OPTION_BOOL_END {
        return 1u8;
    }
    if bank == 8u32 && index < SCRIPT_SAVED_OPTION_INT_END {
        return 2u8;
    }
    if bank == 9u32 && index < SCRIPT_OPTION_BOOL_END {
        return 1u8;
    }
    if bank == 10u32 && index < SCRIPT_OPTION_INT_END {
        return 2u8;
    }
    0u8
}

fn timer_start_limit(kind: i32, time: i32) -> i32 {
    if kind == 2i32 {
        time.saturating_mul(100i32)
    } else {
        0i32
    }
}

fn timer_display_value(mode: u8, elapsed: i32, limit: i32) -> i32 {
    let mut value = elapsed;
    if mode == SCRIPT_TIMER_MODE_COUNT_DOWN {
        value = limit - elapsed;
        if value < 0i32 {
            value = 0i32;
        }
    }
    if value > SCRIPT_TIMER_DISPLAY_CAP {
        value = SCRIPT_TIMER_DISPLAY_CAP;
    }
    value
}

fn configure_watcher(watcher: &mut ScriptWatcher) {
    let _ = watcher.interp.set_hook(0u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"getSystemFlag", 0u16);
    let _ = watcher.interp.set_hook(1u16, crate::spc_script::SPC_HOOK_YIELD);
    let _ = watcher.interp.bind_native(b"yield", 1u16);
    let _ = watcher.interp.set_hook(2u16, crate::spc_script::SPC_HOOK_EXIT);
    let _ = watcher.interp.bind_native(b"exit", 2u16);
    let _ = watcher.interp.set_hook(3u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"getTime", 3u16);
    let _ = watcher.interp.set_hook(4u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"getRestTime", 4u16);
    let _ = watcher.interp.set_hook(5u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"coinNum", 5u16);
    let _ = watcher.interp.set_hook(6u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"isTalkModeNow", 6u16);
    let _ = watcher.interp.set_hook(7u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"getAddressFromViewObjName", 7u16);
    let _ = watcher.interp.set_hook(8u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"__forceStartTalk", 8u16);
    let _ = watcher.interp.bind_native(b"__forceStartTalkExceptNpc", 8u16);
    let _ = watcher.interp.set_hook(9u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"getTalkMode", 9u16);
    let _ = watcher.interp.bind_native(b"getNameRefHandle", 7u16);
    let _ = watcher.interp.set_hook(10u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"getTalkNPCName", 10u16);
    let _ = watcher.interp.set_hook(11u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"getTalkNPC", 11u16);
    let _ = watcher.interp.set_hook(12u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"getTalkSelectedValue", 12u16);
    let _ = watcher.interp.set_hook(13u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"checkCurNerve4Npc", 13u16);
    let _ = watcher.interp.set_hook(14u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"isGameModeNormal", 14u16);
    let _ = watcher.interp.set_hook(15u16, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"isDemoMode", 15u16);
    let _ = watcher.interp.set_hook(SCRIPT_SLOT_POLLUTION, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"getPollutionLevel", SCRIPT_SLOT_POLLUTION);
    let _ = watcher.interp.set_hook(SCRIPT_SLOT_NEAR_ACTORS, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"isNearActors", SCRIPT_SLOT_NEAR_ACTORS);
    let _ = watcher
        .interp
        .set_hook(SCRIPT_SLOT_NEAR_SAME_ACTORS, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher
        .interp
        .bind_native(b"isNearSameActors", SCRIPT_SLOT_NEAR_SAME_ACTORS);
    let _ = watcher.interp.set_hook(SCRIPT_SLOT_WARP_MARIO, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"warpMario", SCRIPT_SLOT_WARP_MARIO);
    let _ = watcher.interp.set_hook(SCRIPT_SLOT_WARP_FRONT, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher.interp.bind_native(b"warpFrontToMario", SCRIPT_SLOT_WARP_FRONT);
    let _ = watcher
        .interp
        .set_hook(SCRIPT_SLOT_FORCE_CLOSE_TALK, crate::spc_script::SPC_HOOK_RECORD);
    let _ = watcher
        .interp
        .bind_native(b"forceCloseTalk", SCRIPT_SLOT_FORCE_CLOSE_TALK);
    let _ = watcher.interp.set_hook(
        SCRIPT_SLOT_ACTOR_FLAG_SET,
        crate::spc_script::SPC_HOOK_RECORD,
    );
    let _ = watcher
        .interp
        .bind_native(b"setFlagNPCDontTalk", SCRIPT_SLOT_ACTOR_FLAG_SET);
    let _ = watcher
        .interp
        .bind_native(b"setHide4LiveActor", SCRIPT_SLOT_ACTOR_FLAG_SET);
    let _ = watcher
        .interp
        .bind_native(b"setDead4LiveActor", SCRIPT_SLOT_ACTOR_FLAG_SET);
    let _ = watcher.interp.set_hook(
        SCRIPT_SLOT_ACTOR_FLAG_QUERY,
        crate::spc_script::SPC_HOOK_RECORD,
    );
    let _ = watcher
        .interp
        .bind_native(b"isOnLiveActorFlag", SCRIPT_SLOT_ACTOR_FLAG_QUERY);
    let _ = watcher.interp.set_hook(
        SCRIPT_SLOT_DUMMY_NPC_CONNECT,
        crate::spc_script::SPC_HOOK_RECORD,
    );
    let _ = watcher
        .interp
        .bind_native(b"connectDummyNpc", SCRIPT_SLOT_DUMMY_NPC_CONNECT);
    let _ = watcher.interp.set_hook(
        SCRIPT_SLOT_EMARIO_DOWN_QUERY,
        crate::spc_script::SPC_HOOK_RECORD,
    );
    let _ = watcher
        .interp
        .bind_native(b"isEMarioDownWaitingToTalk", SCRIPT_SLOT_EMARIO_DOWN_QUERY);
    let _ = watcher.interp.set_hook(
        SCRIPT_SLOT_EMARIO_GOAL_QUERY,
        crate::spc_script::SPC_HOOK_RECORD,
    );
    let _ = watcher
        .interp
        .bind_native(b"isEMarioReachedToGoal", SCRIPT_SLOT_EMARIO_GOAL_QUERY);
    // Void mutations share one RECORD slot: no native return is consumed, and
    // dispatch is by SpcCallRecord.name/name_hash, never by sym_index.
    let _ = watcher.interp.set_hook(
        SCRIPT_SLOT_EMARIO_STATE,
        crate::spc_script::SPC_HOOK_RECORD,
    );
    let _ = watcher
        .interp
        .bind_native(b"startEMarioRunAway", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"startEMarioGateDrawing", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"startEMarioDisappear", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"startOpenModelGate", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"setNpcBalloonMessage", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher.interp.set_hook(
        SCRIPT_SLOT_CUBE_QUERY,
        crate::spc_script::SPC_HOOK_RECORD,
    );
    let _ = watcher
        .interp
        .bind_native(b"isInsideCube", SCRIPT_SLOT_CUBE_QUERY);
    let _ = watcher.interp.set_hook(
        SCRIPT_SLOT_WOODBOX_QUERY,
        crate::spc_script::SPC_HOOK_RECORD,
    );
    let _ = watcher
        .interp
        .bind_native(b"checkWoodBox", SCRIPT_SLOT_WOODBOX_QUERY);
    // Void woodbox builtins share the existing RECORD slot 27; no extra slot
    // is consumed because dispatch never uses sym_index.
    let _ = watcher
        .interp
        .bind_native(b"refreshWoodBox", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"killWoodBox", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"setTransScale", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"startMarioTalking", SCRIPT_SLOT_EMARIO_STATE);
    // Monteman builtins reuse slot 27. Dispatch is by SpcCallRecord.name via
    // record_is; script-local sym_index never selects semantics.
    let _ = watcher
        .interp
        .bind_native(b"startMonteman", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"monteManReachFlag", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"appearReadyGo", SCRIPT_SLOT_EMARIO_STATE);
    // changeSunglass shares slot 27. Dispatch is by exact ASCII name via
    // record_is; script-local sym_index never selects semantics.
    let _ = watcher
        .interp
        .bind_native(b"changeSunglass", SCRIPT_SLOT_EMARIO_STATE);
    // fireStartDemoCamera shares slot 27. Exact ASCII name only; script-local
    // sym_index never selects semantics. No new hook slot or arg window.
    let _ = watcher
        .interp
        .bind_native(b"fireStartDemoCamera", SCRIPT_SLOT_EMARIO_STATE);
    // print / maniCoinFallDown share slot 27. Dispatch is by exact ASCII name
    // via record_is; script-local sym_index never selects semantics.
    let _ = watcher
        .interp
        .bind_native(b"print", SCRIPT_SLOT_EMARIO_STATE);
    let _ = watcher
        .interp
        .bind_native(b"maniCoinFallDown", SCRIPT_SLOT_EMARIO_STATE);
    // `appearShineForWoodBox` keeps its existing name-based Shine dispatch;
    // it is deliberately not rebound here.
    watcher.interp.steps_to_do = SCRIPT_STEP_BUDGET;
    watcher.interp.steps_left = SCRIPT_STEP_BUDGET;
}

fn script_watcher_empty() -> ScriptWatcher {
    ScriptWatcher {
        active: false,
        name: [0u8; SCRIPT_NAME_CAP],
        name_len: 0u32,
        interp: crate::spc_script::SpcInterp::new(
            crate::spc_script::SpcBinary::empty(),
            0i32,
        ),
    }
}

fn watcher_from(name: &[u8], bytes: &[u8]) -> Option<ScriptWatcher> {
    let binary = match crate::spc_script::SpcBinary::parse(bytes) {
        Ok(value) => value,
        Err(_) => return None,
    };
    let mut watcher = ScriptWatcher {
        active: true,
        name: [0u8; SCRIPT_NAME_CAP],
        name_len: 0u32,
        interp: crate::spc_script::SpcInterp::new(binary, SCRIPT_STEP_BUDGET),
    };
    let mut at = 0usize;
    while at < name.len() && at < SCRIPT_NAME_CAP {
        watcher.name[at] = name[at];
        at += 1usize;
    }
    watcher.name_len = at as u32;
    configure_watcher(&mut watcher);
    Some(watcher)
}

fn read_packed(
    image: &mut crate::image::Image,
    table: &crate::fst::Fst,
    path: &[u8],
    limit: usize,
) -> std::result::Result<Vec<u8>, i32> {
    let slot = match crate::fst::find_file(table, path) {
        Some(value) => value,
        None => return Err(-3i32),
    };
    let size = crate::fst::file_length(table, slot) as usize;
    if size == 0usize || size > limit {
        return Err(-4i32);
    }
    let mut bytes = Vec::with_capacity(size);
    bytes.resize(size, 0u8);
    let got = crate::fst::read_file(image, table, slot, 0u64, &mut bytes)?;
    bytes.truncate(got);
    Ok(bytes)
}

fn decode_archive(packed: Vec<u8>) -> std::result::Result<Vec<u8>, i32> {
    if packed.len() >= 4usize
        && packed[0usize] == b'Y'
        && packed[1usize] == b'a'
        && packed[2usize] == b'z'
        && packed[3usize] == b'0'
    {
        return crate::yaz0::decode(&packed, 33554432usize);
    }
    Ok(packed)
}

impl ScriptRuntime {
    pub fn empty() -> ScriptRuntime {
        ScriptRuntime {
            watchers: Vec::with_capacity(SCRIPT_WATCHER_CAP),
            registry: crate::name_registry::name_registry_create(),
            flag_ids: [SCRIPT_FLAG_NONE; SCRIPT_FLAG_CAP],
            flags: [0u32; SCRIPT_FLAG_CAP],
            timers: [0i32; SCRIPT_TIMER_CAP],
            timer_frac: [0.0f32; SCRIPT_TIMER_CAP],
            timer_mode: [SCRIPT_TIMER_MODE_NONE; SCRIPT_TIMER_CAP],
            timer_limit: [0i32; SCRIPT_TIMER_CAP],
            timer_elapsed: [0i32; SCRIPT_TIMER_CAP],
            dispatch_count: 0u32,
            tick_count: 0u32,
            last_error: 0u32,
            shine_event: SCRIPT_NONE,
            event_id: SCRIPT_NONE,
            start_miss: 0u32,
            game_over: 0u32,
            talk_msg: 0u32,
            bgm_start: SCRIPT_NONE,
            bgm_stop: SCRIPT_NONE,
            hide_npc: 0u32,
            view_handle: 0u32,
            red_coin_counter: 0u32,
            jet_balloon_mask: 0u32,
            jet_balloon_counts: [0u32; SCRIPT_JET_BALLOON_CAP],
            red_coin_timer: SCRIPT_NONE,
            red_coin_spawn_count: 0u32,
            switch_timer: 0u32,
            scene_shine_event: SCRIPT_NONE,
            timer_stop: 0u32,
            force_talk: 0u32,
            event_target_scene: SCRIPT_NONE,
            shine_target_scene: SCRIPT_NONE,
            kill_shine_scene: SCRIPT_NONE,
            requested_stage: SCRIPT_STAGE_NONE,
            requested_scenario: 0xffu32,
            hero_x: 0.0f32,
            hero_y: 0.0f32,
            hero_z: 0.0f32,
            hero_angle: 0.0f32,
            pollution_degree: 0u32,
            talk_ui_mode: 0u32,
            talk_selected: 0i32,
            warp_request: 0u32,
            warp_x: 0.0f32,
            warp_y: 0.0f32,
            warp_z: 0.0f32,
            warp_angle: 0.0f32,
            place_actor: SCRIPT_STAGE_NONE,
            place_actor_x: 0.0f32,
            place_actor_y: 0.0f32,
            place_actor_z: 0.0f32,
            place_actor_rot_y: 0.0f32,
            force_close_talk: 0u32,
            talking_handle: 0u32,
            talking_name: [0u8; SCRIPT_TEXT_CAP],
            talking_name_len: 0u32,
            emario_handles: [0u32; SCRIPT_EMARIO_STATE_CAP],
            emario_doing: [0u8; SCRIPT_EMARIO_STATE_CAP],
            emario_balloon_msg: [0i32; SCRIPT_EMARIO_STATE_CAP],
            emario_balloon_duration: [0i32; SCRIPT_EMARIO_STATE_CAP],
            emario_count: 0usize,
            gate_handles: [0u32; SCRIPT_EMARIO_STATE_CAP],
            gate_open: [0u8; SCRIPT_EMARIO_STATE_CAP],
            gate_count: 0usize,
            cube_count: 0usize,
            cube_center_x: [0.0f32; SCRIPT_CUBE_CAP],
            cube_center_y: [0.0f32; SCRIPT_CUBE_CAP],
            cube_center_z: [0.0f32; SCRIPT_CUBE_CAP],
            cube_rot_x: [0.0f32; SCRIPT_CUBE_CAP],
            cube_rot_y: [0.0f32; SCRIPT_CUBE_CAP],
            cube_rot_z: [0.0f32; SCRIPT_CUBE_CAP],
            cube_scale_x: [0.0f32; SCRIPT_CUBE_CAP],
            cube_scale_y: [0.0f32; SCRIPT_CUBE_CAP],
            cube_scale_z: [0.0f32; SCRIPT_CUBE_CAP],
            cube_query_result: 0i32,
            woodbox_query_result: 0i32,
            woodbox_alive_total: SCRIPT_WOODBOX_CAP as u32,
            woodbox_dead_mask: 0u16,
            mario_talking: 0u32,
            trans_scale_count: 0usize,
            trans_scale_handles: [0u32; SCRIPT_TRANS_SCALE_CAP],
            trans_scale_values: [[0.0f32; 6usize]; SCRIPT_TRANS_SCALE_CAP],
            monteman_replay_id: 0u8,
            monteman_running: 0u32,
            monteman_goal: 0u32,
            monteman_handle: 0u32,
            monteman_doing: 0u8,
            monteman_ready_go: 0u32,
            sunglasses_on: 0u32,
            has_shirt: 0u32,
            sunglass_fade: 0u8,
            script_mode_normal: 1u32,
            script_mode_demo: 0u32,
            demo_request_active: 0u32,
            demo_start_tick: 0u32,
            demo_ticks_left: 0u32,
            demo_camera_kind: 0u8,
            demo_camera_name: [0u8; SCRIPT_TEXT_CAP],
            demo_camera_name_len: 0u32,
            red_coin_generated_active: 0u32,
            red_coin_generated_spawn_mask: 0u8,
            red_coin_generated_taken_mask: 0u8,
            red_coin_generated_taken: 0u32,
            red_coin_generated_disappear_frames: 0u32,
            red_coin_generated_display_centiseconds: 0u32,
            red_coin_generated_complete: 0u32,
            print_intent_mask: 0u8,
            mani_coin_fall_intent: 0u8,
        }
    }

    pub fn watcher_count(&self) -> usize {
        self.watchers.len()
    }

    pub fn dispatch_total(&self) -> u32 {
        self.dispatch_count
    }

    pub fn flag_value(&self, index: u32) -> u32 {
        let mut at = 0usize;
        while at < SCRIPT_FLAG_CAP {
            if self.flag_ids[at] == index {
                return self.flags[at];
            }
            at += 1usize;
        }
        0u32
    }

    pub fn timer_value(&self, slot: usize) -> i32 {
        if slot >= SCRIPT_TIMER_CAP {
            0i32
        } else {
            self.timers[slot]
        }
    }

    pub fn timer_limit_value(&self, slot: usize) -> i32 {
        if slot >= SCRIPT_TIMER_CAP {
            0i32
        } else {
            self.timer_limit[slot]
        }
    }

    fn flag_find(&self, index: u32) -> usize {
        let mut at = 0usize;
        while at < SCRIPT_FLAG_CAP {
            if self.flag_ids[at] == index {
                return at;
            }
            at += 1usize;
        }
        SCRIPT_FLAG_CAP
    }

    fn flag_set(&mut self, index: u32, value: u32) {
        let kind = flag_bank_kind(index);
        if kind == 0u8 {
            return;
        }
        let mut slot = self.flag_find(index);
        if slot == SCRIPT_FLAG_CAP {
            slot = 0usize;
            while slot < SCRIPT_FLAG_CAP && self.flag_ids[slot] != SCRIPT_FLAG_NONE {
                slot += 1usize;
            }
            if slot == SCRIPT_FLAG_CAP {
                return;
            }
            self.flag_ids[slot] = index;
        }
        if kind == 1u8 {
            self.flags[slot] = value & 1u32;
        } else {
            self.flags[slot] = value;
        }
    }

    fn timer_configure(&mut self, slot: usize, mode: u8, limit: i32, value: i32) {
        if slot >= SCRIPT_TIMER_CAP {
            return;
        }
        self.timer_mode[slot] = mode;
        self.timer_limit[slot] = limit;
        self.timer_elapsed[slot] = 0i32;
        self.timers[slot] = value;
        self.timer_frac[slot] = 0.0f32;
    }

    fn watcher_is_red_coin_timer(&self, index: usize) -> bool {
        if index >= self.watchers.len() {
            return false;
        }
        stored_name_has(&self.watchers[index], b"timerredcoin")
    }

    fn scene_for_name(&self, name: &[u8]) -> Option<u32> {
        let registry_index = crate::name_registry::name_registry_resolve_name(
            &self.registry,
            name,
        )?;
        let scene_index = crate::name_registry::name_registry_scene_index(
            &self.registry,
            registry_index,
        )?;
        if scene_index >= 0xfffeu16 {
            None
        } else {
            Some(scene_index as u32 + 1u32)
        }
    }

    fn scene_for_arg(
        &self,
        watcher_index: usize,
        value: &crate::spc_script::SpcValue,
    ) -> Option<u32> {
        if value.kind == crate::spc_script::SPC_KIND_STR {
            let (name, len) = record_string(&self.watchers[watcher_index], value);
            if len == 0u32 {
                None
            } else {
                self.scene_for_name(&name[0usize..len as usize])
            }
        } else if value.kind == crate::spc_script::SPC_KIND_DATA {
            let name = self.watchers[watcher_index]
                .interp
                .binary
                .data_string(value.data_value);
            self.scene_for_name(name)
        } else {
            let handle = value.as_int();
            if handle <= 0i32 {
                None
            } else {
                let registry_index = crate::name_registry::name_registry_resolve_handle(
                    &self.registry,
                    handle as u32,
                )?;
                let scene_index = crate::name_registry::name_registry_scene_index(
                    &self.registry,
                    registry_index,
                )?;
                if scene_index >= 0xfffeu16 {
                    None
                } else {
                    Some(scene_index as u32 + 1u32)
                }
            }
        }
    }

    fn publish_flag_return(&mut self, watcher_index: usize, flag: u32) {
        if watcher_index >= self.watchers.len() {
            return;
        }
        let value = self.flag_value(flag);
        let _ = self.watchers[watcher_index]
            .interp
            .set_native_arg_return(0u16, flag as i32, crate::spc_script::SpcValue::int(value as i32));
    }

    fn actor_index_for_arg(
        &self,
        watcher_index: usize,
        value: &crate::spc_script::SpcValue,
    ) -> Option<usize> {
        if value.kind == crate::spc_script::SPC_KIND_STR {
            let (name, len) = record_string(&self.watchers[watcher_index], value);
            if len == 0u32 {
                None
            } else {
                crate::name_registry::name_registry_resolve_name(&self.registry, &name[0..len as usize])
            }
        } else if value.kind == crate::spc_script::SPC_KIND_DATA {
            let name = self.watchers[watcher_index]
                .interp
                .binary
                .data_string(value.data_value);
            crate::name_registry::name_registry_resolve_name(&self.registry, name)
        } else {
            let handle = value.as_int();
            if handle <= 0i32 {
                None
            } else {
                crate::name_registry::name_registry_resolve_handle(&self.registry, handle as u32)
            }
        }
    }

    fn handle_for_arg(
        &self,
        watcher_index: usize,
        value: &crate::spc_script::SpcValue,
    ) -> u32 {
        if let Some(index) = self.actor_index_for_arg(watcher_index, value) {
            self.registry.entries[index].handle
        } else if value.kind != crate::spc_script::SPC_KIND_STR
            && value.kind != crate::spc_script::SPC_KIND_DATA
            && value.as_int() > 0i32
        {
            // A raw int is already a bounded synthetic handle. Unknown names
            // resolve to zero, matching the retail search failure value.
            value.as_int() as u32
        } else {
            0u32
        }
    }

    fn apply_start_monteman(&mut self, record: &crate::spc_script::SpcCallRecord) {
        // EventWatcher verifies one argument and pops it before the name search.
        if record.arg_count != 1u32
            || record.args[0usize].kind != crate::spc_script::SPC_KIND_INT
        {
            return;
        }
        let replay = record.args[0usize].as_int();
        if replay < 0i32 || replay > SCRIPT_MONTEMAN_REPLAY_ID_MAX {
            return;
        }
        let handle = match crate::name_registry::name_registry_resolve_name(
            &self.registry,
            &SCRIPT_MONTEMAN_NAME,
        ) {
            Some(index) => self.registry.entries[index].handle,
            None => 0u32,
        };
        if handle != 0u32 {
            if let Some(slot_at) = self.ensure_emario_slot(handle) {
                self.emario_doing[slot_at] = SCRIPT_EM_DOING_REPLAY_TO_GOAL;
            }
            self.monteman_handle = handle;
        }
        if self.monteman_running != 0u32 && self.monteman_replay_id as i32 == replay {
            return;
        }
        self.monteman_replay_id = replay as u8;
        self.monteman_running = 1u32;
        self.monteman_goal = 0u32;
        self.monteman_doing = SCRIPT_EM_DOING_REPLAY_TO_GOAL;
    }

    fn capture_talk_call(
        &mut self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) {
        if watcher_index >= self.watchers.len() || record.arg_count == 0u32 {
            return;
        }
        let handle = if record_is(record, b"__forceStartTalkExceptNpc") {
            // Retail discards the caller's NPC argument and searches only the
            // exact dummy-NPC name. If that object is absent, it pushes zero
            // and leaves the talking NPC unchanged.
            match crate::name_registry::name_registry_resolve_name(
                &self.registry,
                &SCRIPT_DUMMY_NPC_NAME,
            ) {
                Some(index) => self.registry.entries[index].handle,
                None => return,
            }
        } else {
            self.handle_for_arg(watcher_index, &record.args[0usize])
        };
        self.talking_handle = handle;
        self.talking_name_len = 0u32;
        if handle != 0u32 {
            if let Some(index) =
                crate::name_registry::name_registry_resolve_handle(&self.registry, handle)
            {
                let name = crate::name_registry::name_registry_entry_name(&self.registry, index);
                let copied = copy_script_name(name);
                self.talking_name = copied.0;
                self.talking_name_len = copied.1;
            }
        }
    }

    fn actor_flag_query_value(
        &self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) -> i32 {
        if record.arg_count < 2u32 || watcher_index >= self.watchers.len() {
            return 0i32;
        }
        let mask = record.args[0usize].as_int() as u32;
        let index = match self.actor_index_for_arg(watcher_index, &record.args[1usize]) {
            Some(value) => value,
            None => return 0i32,
        };
        (crate::name_registry::name_registry_live_flags(&self.registry, index) & mask) as i32
    }

    fn apply_actor_flag_call(
        &mut self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) {
        let kind = actor_flag_set_kind(record);
        if kind == 0u8 || record.arg_count < 2u32 || watcher_index >= self.watchers.len() {
            return;
        }
        let enabled = record.args[0usize].as_int() != 0i32;
        let index = match self.actor_index_for_arg(watcher_index, &record.args[1usize]) {
            Some(value) => value,
            None => return,
        };
        let live_mask = if kind == 1u8 {
            SCRIPT_LIVE_FLAG_HIDDEN
        } else if kind == 2u8 {
            SCRIPT_LIVE_FLAG_DEAD
        } else {
            SCRIPT_LIVE_FLAG_DONT_TALK
        };
        let _ = crate::name_registry::name_registry_set_live_flag(
            &mut self.registry,
            index,
            live_mask,
            enabled,
        );
        if kind == 1u8 || kind == 2u8 {
            let _ = crate::name_registry::name_registry_set_hit_filter(
                &mut self.registry,
                index,
                enabled,
            );
        }
    }

    // Validation is pure so replay can derive the arg-keyed return without
    // mutating registry state a second time. The actor handle must resolve to
    // the exact Shift-JIS dummy name and the bounded low-16 dummy actor type.
    fn dummy_connect_valid(
        &self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) -> bool {
        if watcher_index >= self.watchers.len() || record.arg_count == 0u32 {
            return false;
        }
        let actor = match self.actor_index_for_arg(watcher_index, &record.args[0usize]) {
            Some(value) => value,
            None => return false,
        };
        let name = crate::name_registry::name_registry_entry_name(&self.registry, actor);
        if !same_bytes(name, &SCRIPT_DUMMY_NPC_NAME[0usize..]) {
            return false;
        }
        if crate::name_registry::name_registry_actor_type(&self.registry, actor)
            != crate::name_registry::NAME_REGISTRY_NPC_DUMMY_TYPE_LOW
        {
            return false;
        }
        crate::name_registry::name_registry_dummy_index(&self.registry).is_some()
    }

    fn connect_dummy_npc(
        &mut self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) -> i32 {
        if !self.dummy_connect_valid(watcher_index, record) {
            return 0i32;
        }
        let actor = match self.actor_index_for_arg(watcher_index, &record.args[0usize]) {
            Some(value) => value,
            None => return 0i32,
        };
        let dummy = match crate::name_registry::name_registry_dummy_index(&self.registry) {
            Some(value) => value,
            None => return 0i32,
        };
        let handle = self.registry.entries[actor].handle;
        let position = crate::name_registry::name_registry_position(&self.registry, actor);
        let rotation_y = crate::name_registry::name_registry_rotation_y(&self.registry, actor);
        if !crate::name_registry::name_registry_set_dummy_connect_handle(
            &mut self.registry,
            dummy,
            handle,
        ) {
            return 0i32;
        }
        let (x, y, z) = match position {
            Some(value) => value,
            None => return 0i32,
        };
        let _ = crate::name_registry::name_registry_set_position(
            &mut self.registry,
            dummy,
            x,
            y,
            z,
        );
        if let Some(value) = rotation_y {
            let _ = crate::name_registry::name_registry_set_rotation_y(
                &mut self.registry,
                dummy,
                value,
            );
        }
        1i32
    }

    // Void builtins: dispatch by record name, not by symbol index. They are
    // applied once during the first record scan; replay only re-runs the
    // interpreter for native return values.
    fn apply_dummy_npc_call(
        &mut self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) {
        if watcher_index >= self.watchers.len() {
            return;
        }
        if record_is(record, b"connectDummyNpc") {
            let _ = self.connect_dummy_npc(watcher_index, record);
            return;
        }
        let dummy = match crate::name_registry::name_registry_dummy_index(&self.registry) {
            Some(value) => value,
            None => return,
        };
        if record_is(record, b"onTalkToDummyNpc") {
            // Retail verifies exactly zero arguments here and searches the
            // exact dummy name, not the caller stack.
            if record.arg_count != 0u32 {
                return;
            }
            let mask = SCRIPT_LIVE_FLAG_DEAD | SCRIPT_LIVE_FLAG_TALK_REQUESTED;
            let _ = crate::name_registry::name_registry_set_live_flag(
                &mut self.registry,
                dummy,
                mask,
                false,
            );
            let _ = crate::name_registry::name_registry_set_talk_forbid_count(
                &mut self.registry,
                dummy,
                crate::name_registry::NAME_REGISTRY_NPC_TALK_FORBID_COUNT,
            );
            return;
        }
        if record_is(record, b"setNpcTalkForbidCount") {
            if record.arg_count < 2u32 {
                return;
            }
            let npc_forbid_count = record.args[0usize].as_int() as u16;
            let npc = match self.actor_index_for_arg(watcher_index, &record.args[1usize]) {
                Some(value) => value,
                None => return,
            };
            let _ = crate::name_registry::name_registry_set_talk_forbid_count(
                &mut self.registry,
                npc,
                npc_forbid_count,
            );
        }
    }

    // Bounded gameplay state keyed by resolved registry handles. Queries do
    // not allocate slots; mutations create at most one slot per handle.
    fn emario_slot_for_handle(&self, handle: u32) -> Option<usize> {
        if handle == 0u32 {
            return None;
        }
        let mut slot_at = 0usize;
        while slot_at < self.emario_count {
            if self.emario_handles[slot_at] == handle {
                return Some(slot_at);
            }
            slot_at += 1usize;
        }
        None
    }

    fn emario_slot_for_arg(
        &self,
        watcher_index: usize,
        value: &crate::spc_script::SpcValue,
    ) -> Option<usize> {
        self.emario_slot_for_handle(self.handle_for_arg(watcher_index, value))
    }

    fn ensure_emario_slot(&mut self, handle: u32) -> Option<usize> {
        if handle == 0u32 {
            return None;
        }
        let existing = self.emario_slot_for_handle(handle);
        if existing.is_some() {
            return existing;
        }
        if self.emario_count >= SCRIPT_EMARIO_STATE_CAP {
            return None;
        }
        let slot_at = self.emario_count;
        self.emario_handles[slot_at] = handle;
        self.emario_doing[slot_at] = 0u8;
        self.emario_balloon_msg[slot_at] = 0i32;
        self.emario_balloon_duration[slot_at] = 0i32;
        self.emario_count += 1usize;
        Some(slot_at)
    }

    fn ensure_gate_slot(&mut self, handle: u32) -> Option<usize> {
        if handle == 0u32 {
            return None;
        }
        let mut slot_at = 0usize;
        while slot_at < self.gate_count {
            if self.gate_handles[slot_at] == handle {
                return Some(slot_at);
            }
            slot_at += 1usize;
        }
        if self.gate_count >= SCRIPT_EMARIO_STATE_CAP {
            return None;
        }
        slot_at = self.gate_count;
        self.gate_handles[slot_at] = handle;
        self.gate_open[slot_at] = 0u8;
        self.gate_count += 1usize;
        Some(slot_at)
    }

    // Pure exact-state test. Public to the crate so focused harness tests can
    // seed bounded state and verify 1/0 replies by argument key without
    // relying on a retail mutation that never sets these two states.
    pub(crate) fn emario_query_value(
        &self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
        wanted: u8,
    ) -> i32 {
        if watcher_index >= self.watchers.len() || record.arg_count == 0u32 {
            return 0i32;
        }
        let slot_at = match self.emario_slot_for_arg(watcher_index, &record.args[0usize]) {
            Some(value) => value,
            None => return 0i32,
        };
        if self.emario_doing[slot_at] == wanted {
            1i32
        } else {
            0i32
        }
    }

    // Retail mutation builtins. `args[0]` is stack top / first retail pop.
    fn apply_emario_call(
        &mut self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) {
        if watcher_index >= self.watchers.len() || record.arg_count == 0u32 {
            return;
        }
        if record_is(record, b"startOpenModelGate") {
            let handle = self.handle_for_arg(watcher_index, &record.args[0usize]);
            match self.ensure_gate_slot(handle) {
                Some(slot_at) => self.gate_open[slot_at] = 1u8,
                None => return,
            }
            return;
        }
        if record_is(record, b"setNpcBalloonMessage") {
            // audit_calls.txt push order is [npc, message, duration], so retail
            // pops duration first, then message, then the NPC handle.
            if record.arg_count < 3u32 {
                return;
            }
            let duration = record.args[0usize].as_int();
            let message = record.args[1usize].as_int();
            let handle = self.handle_for_arg(watcher_index, &record.args[2usize]);
            match self.ensure_emario_slot(handle) {
                Some(slot_at) => {
                    self.emario_balloon_msg[slot_at] = message;
                    self.emario_balloon_duration[slot_at] = duration;
                }
                None => return,
            }
            return;
        }
        let doing = if record_is(record, b"startEMarioRunAway") {
            // TEMario::forceRunAway selects 0x10, not the 0x01 enum alias.
            SCRIPT_EM_DOING_RUN_AWAY_TO_NEAREST_NODE
        } else if record_is(record, b"startEMarioGateDrawing") {
            SCRIPT_EM_DOING_GATE_DRAWING
        } else if record_is(record, b"startEMarioDisappear") {
            SCRIPT_EM_DOING_DISAPPEAR
        } else {
            return
        };
        let handle = self.handle_for_arg(watcher_index, &record.args[0usize]);
        match self.ensure_emario_slot(handle) {
            Some(slot_at) => self.emario_doing[slot_at] = doing,
            None => return,
        }
        // TEMario::forceDisappear also conditionally clears the boss-lives
        // flag in MSMainProc, but ScriptInput carries no current stage or
        // scenario. That side effect remains deferred; do not guess it.
    }

    fn actor_distance_sq(&self, a: usize, b: usize) -> f32 {
        let pa = match crate::name_registry::name_registry_position(&self.registry, a) {
            Some(value) => value,
            None => return 1.0e30f32,
        };
        let pb = match crate::name_registry::name_registry_position(&self.registry, b) {
            Some(value) => value,
            None => return 1.0e30f32,
        };
        let dx = pa.0 - pb.0;
        let dy = pa.1 - pb.1;
        let dz = pa.2 - pb.2;
        dx * dx + dy * dy + dz * dz
    }

    fn near_actor_count(&self, watcher_index: usize, record: &crate::spc_script::SpcCallRecord) -> i32 {
        let argc = record.arg_count as usize;
        if argc < 3usize || watcher_index >= self.watchers.len() {
            return 0i32;
        }
        let anchor = match self.actor_index_for_arg(watcher_index, &record.args[argc - 1usize]) {
            Some(value) => value,
            None => return 0i32,
        };
        let distance = record.args[argc - 2usize].as_float();
        let limit = distance * distance;
        let mut near_count = 1i32;
        let mut at = 0usize;
        while at + 1usize < argc {
            if let Some(other) = self.actor_index_for_arg(watcher_index, &record.args[at]) {
                if self.actor_distance_sq(anchor, other) <= limit {
                    near_count = near_count.saturating_add(1i32);
                }
            }
            at += 1usize;
        }
        near_count
    }

    fn near_same_actor_count(
        &self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) -> i32 {
        let argc = record.arg_count as usize;
        if argc < 3usize || watcher_index >= self.watchers.len() {
            return 0i32;
        }
        let typed = match self.actor_index_for_arg(watcher_index, &record.args[0usize]) {
            Some(value) => value,
            None => return 0i32,
        };
        let anchor = match self.actor_index_for_arg(watcher_index, &record.args[argc - 1usize]) {
            Some(value) => value,
            None => return 0i32,
        };
        let actor_type = crate::name_registry::name_registry_actor_type(&self.registry, typed);
        let distance = record.args[argc - 2usize].as_float();
        let limit = distance * distance;
        let mut near_count = 0i32;
        let mut at = 0usize;
        while at < self.registry.count {
            if self.registry.entries[at].source == crate::name_registry::NAME_REGISTRY_SOURCE_INSTANCE
                && crate::name_registry::name_registry_actor_type(&self.registry, at) == actor_type
                && self.actor_distance_sq(anchor, at) <= limit
            {
                near_count = near_count.saturating_add(1i32);
            }
            at += 1usize;
        }
        near_count
    }

    fn apply_flag_call(&mut self, watcher_index: usize, record: &crate::spc_script::SpcCallRecord) {
        let argc = record.arg_count as usize;
        let a0 = record.args[0usize].as_int();
        let a1 = record.args[1usize].as_int();
        let kind = flag_record_kind(record);
        if kind == 1u8 {
            let value = if argc > 0usize { a0 as u32 } else { 0u32 };
            let flag = if argc > 1usize { a1 as u32 } else { SCRIPT_FLAG_NONE };
            self.flag_set(flag, value);
            self.publish_flag_return(watcher_index, flag);
        } else if kind == 2u8 && argc > 0usize {
            self.flag_set(a0 as u32, 1u32);
            self.publish_flag_return(watcher_index, a0 as u32);
        } else if kind == 3u8 && argc > 0usize {
            self.flag_set(a0 as u32, 0u32);
            self.publish_flag_return(watcher_index, a0 as u32);
        }
    }

    pub fn set_registry(&mut self, registry: crate::name_registry::NameRegistry) {
        self.registry = registry;
        self.sync_woodbox_state();
    }

    pub fn load_cube_data(&mut self, data: &[u8]) {
        let parsed = BoundedCubeData::parse(data);
        self.cube_count = parsed.present;
        self.cube_center_x = parsed.center_x;
        self.cube_center_y = parsed.center_y;
        self.cube_center_z = parsed.center_z;
        self.cube_rot_x = parsed.rot_x;
        self.cube_rot_y = parsed.rot_y;
        self.cube_rot_z = parsed.rot_z;
        self.cube_scale_x = parsed.scale_x;
        self.cube_scale_y = parsed.scale_y;
        self.cube_scale_z = parsed.scale_z;
    }

    fn woodbox_registry_index(&self, index: u32) -> Option<usize> {
        if index == 0u32 || index > SCRIPT_WOODBOX_CAP as u32 {
            return None;
        }
        let (name, len) = woodbox_name(index);
        crate::name_registry::name_registry_resolve_name(
            &self.registry,
            &name[0usize..len as usize],
        )
    }

    fn woodbox_is_alive(&self, index: u32) -> bool {
        let at = match self.woodbox_registry_index(index) {
            Some(value) => value,
            // Retail treats a missing object as not dead; keep that behaviour
            // instead of inventing a dead flag for an unresolved name.
            None => return true,
        };
        crate::name_registry::name_registry_live_flags(&self.registry, at)
            & SCRIPT_LIVE_FLAG_DEAD
            == 0u32
    }

    fn sync_woodbox_state(&mut self) {
        let mut dead_mask = 0u16;
        let mut alive_total = 0u32;
        let mut at = 1u32;
        while at <= SCRIPT_WOODBOX_CAP as u32 {
            if self.woodbox_is_alive(at) {
                alive_total += 1u32;
            } else {
                dead_mask |= 1u16 << (at - 1u32);
            }
            at += 1u32;
        }
        self.woodbox_dead_mask = dead_mask;
        self.woodbox_alive_total = alive_total;
    }

    fn apply_woodbox_range(
        &mut self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
        dead: bool,
    ) {
        if watcher_index >= self.watchers.len() || record.arg_count < 2u32 {
            return;
        }
        // Retail pops p1 then p2; args[0] is p1 (high), args[1] is p2 (low).
        let high_arg = record.args[0usize].as_int();
        let low_arg = record.args[1usize].as_int();
        let mut at = if low_arg < 1i32 { 1i32 } else { low_arg };
        let high = if high_arg > SCRIPT_WOODBOX_CAP as i32 {
            SCRIPT_WOODBOX_CAP as i32
        } else {
            high_arg
        };
        while at <= high {
            if let Some(index) = self.woodbox_registry_index(at as u32) {
                let _ = crate::name_registry::name_registry_set_live_flag(
                    &mut self.registry,
                    index,
                    SCRIPT_LIVE_FLAG_DEAD,
                    dead,
                );
            }
            at += 1i32;
        }
        self.sync_woodbox_state();
    }

    fn check_woodbox_value(
        &mut self,
        record: &crate::spc_script::SpcCallRecord,
    ) -> i32 {
        if record.arg_count < 2u32 {
            return 0i32;
        }
        let high_arg = record.args[0usize].as_int();
        let low_arg = record.args[1usize].as_int();
        let mut at = if low_arg < 1i32 { 1i32 } else { low_arg };
        let high = if high_arg > SCRIPT_WOODBOX_CAP as i32 {
            SCRIPT_WOODBOX_CAP as i32
        } else {
            high_arg
        };
        let mut woodbox_alive_total = 0i32;
        while at <= high {
            if self.woodbox_is_alive(at as u32) {
                woodbox_alive_total += 1i32;
            }
            at += 1i32;
        }
        self.woodbox_query_result = woodbox_alive_total;
        woodbox_alive_total
    }

    fn is_inside_cube_value(
        &mut self,
        input: &ScriptInput,
        record: &crate::spc_script::SpcCallRecord,
    ) -> i32 {
        if record.arg_count == 0u32 {
            return 0i32;
        }
        let cube_id = record.args[0usize].as_int();
        if cube_id < 0i32 || cube_id as usize >= self.cube_count {
            self.cube_query_result = 0i32;
            return 0i32;
        }
        let at = cube_id as usize;
        // evIsInsideCube raises Mario's position by 10 before the cube test.
        let mut dx = input.hero_x - self.cube_center_x[at];
        let mut dy = input.hero_y + 10.0f32 - self.cube_center_y[at];
        let mut dz = input.hero_z - self.cube_center_z[at];
        if self.cube_rot_z[at] != 0.0f32 {
            let angle = woodbox_short_angle(self.cube_rot_z[at]);
            let cos_z = f32::cos(angle);
            let sin_z = f32::sin(angle);
            let dy_sin_z = dy * sin_z;
            dy = dx * sin_z + dy * cos_z;
            dx = dx * cos_z - dy_sin_z;
        }
        if self.cube_rot_y[at] != 0.0f32 {
            let angle = woodbox_short_angle(self.cube_rot_y[at]);
            let cos_y = f32::cos(angle);
            let sin_y = f32::sin(angle);
            let dz_sin_y = dz * sin_y;
            dz = -dx * sin_y + dz * cos_y;
            dx = dx * cos_y + dz_sin_y;
        }
        if self.cube_rot_x[at] != 0.0f32 {
            let angle = woodbox_short_angle(self.cube_rot_x[at]);
            let cos_x = f32::cos(angle);
            let sin_x = f32::sin(angle);
            let dz_sin_x = dz * sin_x;
            dz = dy * sin_x + dz * cos_x;
            dy = dy * cos_x - dz_sin_x;
        }
        let inside = -self.cube_scale_x[at] * 0.5f32 < dx
            && dx < self.cube_scale_x[at] * 0.5f32
            && 0.0f32 < dy
            && dy < self.cube_scale_y[at]
            && -self.cube_scale_z[at] * 0.5f32 < dz
            && dz < self.cube_scale_z[at] * 0.5f32;
        let result = if inside { 1i32 } else { 0i32 };
        self.cube_query_result = result;
        result
    }

    fn apply_set_trans_scale(
        &mut self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) {
        if watcher_index >= self.watchers.len() || record.arg_count < 7u32 {
            return;
        }
        // Retail pops tz, ty, tx, sz, sy, sx, target.
        let handle = self.handle_for_arg(watcher_index, &record.args[6usize]);
        if handle == 0u32 {
            return;
        }
        // The same call is seen in the pre-replay scan and again in final
        // dispatch. Updating an existing handle keeps the bounded table stable
        // and matches retail, where a second call overwrites the same object.
        let mut at = self.trans_scale_count;
        let mut scan = 0usize;
        while scan < self.trans_scale_count {
            if self.trans_scale_handles[scan] == handle {
                at = scan;
                break;
            }
            scan += 1usize;
        }
        if at == self.trans_scale_count {
            if self.trans_scale_count < SCRIPT_TRANS_SCALE_CAP {
                self.trans_scale_count += 1usize;
            } else {
                at = SCRIPT_TRANS_SCALE_CAP - 1usize;
            }
        }
        self.trans_scale_handles[at] = handle;
        self.trans_scale_values[at][0usize] = record.args[5usize].as_float();
        self.trans_scale_values[at][1usize] = record.args[4usize].as_float();
        self.trans_scale_values[at][2usize] = record.args[3usize].as_float();
        self.trans_scale_values[at][3usize] = record.args[2usize].as_float();
        self.trans_scale_values[at][4usize] = record.args[1usize].as_float();
        self.trans_scale_values[at][5usize] = record.args[0usize].as_float();
    }

    pub fn name_registry(&self) -> &crate::name_registry::NameRegistry {
        &self.registry
    }

    pub fn add_script(&mut self, name: &[u8], bytes: &[u8]) -> bool {
        if self.watchers.len() >= SCRIPT_WATCHER_CAP {
            return false;
        }
        let mut duplicate = false;
        let mut at = 0usize;
        while at < self.watchers.len() {
            if stored_name_eq(&self.watchers[at], name) {
                duplicate = true;
                break;
            }
            at += 1usize;
        }
        if duplicate {
            return false;
        }
        let watcher = match watcher_from(name, bytes) {
            Some(value) => value,
            None => return false,
        };
        let at = self.watchers.len();
        self.watchers
            .resize(at + 1usize, script_watcher_empty());
        self.watchers[at] = watcher;
        true
    }

    pub fn from_archives(
        image: &mut crate::image::Image,
        table: &crate::fst::Fst,
        stage_arc: &[u8],
    ) -> ScriptRuntime {
        let mut result = ScriptRuntime::empty();
        result.load_archive(stage_arc);
        if let Some(value) = crate::rarc::find(stage_arc, b"map", b"tables.bin") {
            if value.offset <= stage_arc.len()
                && value.length <= stage_arc.len() - value.offset
            {
                result.load_cube_data(&stage_arc[value.offset..value.offset + value.length]);
            }
        }
        let common = match read_packed(image, table, b"/data/common.szs", 33554432usize) {
            Ok(value) => value,
            Err(_) => return result,
        };
        let arc = match decode_archive(common) {
            Ok(value) => value,
            Err(_) => return result,
        };
        result.load_archive(&arc);
        result
    }

    fn load_archive(&mut self, arc: &[u8]) {
        let mut nth = 0usize;
        while nth < SCRIPT_WATCHER_CAP && self.watchers.len() < SCRIPT_WATCHER_CAP {
            let entry = match crate::rarc::extract_suffix_nth(
                arc,
                b".sb",
                nth,
                crate::spc_script::SPC_MAX_BINARY_LEN,
            ) {
                Ok(value) => value,
                Err(_) => break,
            };
            self.add_script(&entry.0, &entry.1);
            nth += 1usize;
        }
    }

    fn set_returns(&mut self, index: usize, input: &ScriptInput) {
        if index >= self.watchers.len() {
            return;
        }
        let timer = self.timers[0usize];
        let report_time = timer;
        let gold = input.gold_coin_count as i32;
        // Talk mode is a host-facing state. The switch flag only gates the
        // script branch; feeding it back as talk mode would keep the retail
        // wait-for-talk coroutine suspended forever because this native port
        // has no talk UI that can close the dialogue.
        let talk = input.talk_mode as i32;
        let hidden_registry_index =
            crate::name_registry::name_registry_resolve_name(&self.registry, &SCRIPT_HIDDEN_SIGN_NPC_NAME);
        let hidden_handle = match hidden_registry_index {
            Some(value) => (value + 1usize) as i32,
            None => 0i32,
        };
        let handle = if hidden_registry_index.is_some() {
            hidden_handle
        } else if self.registry.count > 0usize {
            1i32
        } else {
            0i32
        };
        let fallback_name_data =
            data_index_for_name(&self.watchers[index], &SCRIPT_HIDDEN_SIGN_NPC_NAME);
        let talk_name_data = if self.talking_handle != 0u32 && self.talking_name_len > 0u32 {
            data_index_for_name(
                &self.watchers[index],
                &self.talking_name[0usize..self.talking_name_len as usize],
            )
        } else {
            None
        };
        self.view_handle = handle as u32;
        if self.demo_request_active != 0u32 {
            self.script_mode_normal = 0u32;
            self.script_mode_demo = 1u32;
        } else {
            self.script_mode_normal = 1u32;
            self.script_mode_demo = 0u32;
        }
        let mode_normal = self.script_mode_normal as i32;
        let mode_demo = self.script_mode_demo as i32;
        let monteman_reach = if self.monteman_goal != 0u32 { 1i32 } else { 0i32 };
        let mut flag_keys = [SCRIPT_FLAG_NONE; SCRIPT_FLAG_CAP];
        let mut flag_values = [0u32; SCRIPT_FLAG_CAP];
        let mut flag_at = 0usize;
        while flag_at < SCRIPT_FLAG_CAP {
            flag_keys[flag_at] = self.flag_ids[flag_at];
            flag_values[flag_at] = self.flags[flag_at];
            flag_at += 1usize;
        }
        let mut clear_slot = 0u16;
        while (clear_slot as usize) < crate::spc_script::SPC_HOOK_CAP {
            self.watchers[index].interp.clear_native_return(clear_slot);
            clear_slot = clear_slot.saturating_add(1u16);
        }
        let watcher = &mut self.watchers[index];
        let _ = watcher
            .interp
            .set_native_return(0u16, crate::spc_script::SpcValue::int(0i32));
        let mut flag_at = 0usize;
        while flag_at < SCRIPT_FLAG_CAP {
            if flag_keys[flag_at] != SCRIPT_FLAG_NONE {
                let _ = watcher.interp.set_native_arg_return(
                    0u16,
                    flag_keys[flag_at] as i32,
                    crate::spc_script::SpcValue::int(flag_values[flag_at] as i32),
                );
            }
            flag_at += 1usize;
        }
        let _ = watcher.interp.set_native_return(
            1u16,
            crate::spc_script::SpcValue::int(timer),
        );
        let _ = watcher.interp.set_native_return(
            2u16,
            crate::spc_script::SpcValue::int(timer),
        );
        let _ = watcher.interp.set_native_return(
            3u16,
            crate::spc_script::SpcValue::int(report_time),
        );
        let _ = watcher.interp.set_native_return(
            4u16,
            crate::spc_script::SpcValue::int(report_time),
        );
        let _ = watcher.interp.set_native_return(5u16, crate::spc_script::SpcValue::int(gold));
        let _ = watcher.interp.set_native_return(6u16, crate::spc_script::SpcValue::int(talk));
        let _ = watcher.interp.set_native_return(7u16, crate::spc_script::SpcValue::int(handle));
        let _ = watcher.interp.set_native_return(8u16, crate::spc_script::SpcValue::int(1i32));
        let _ = watcher.interp.set_native_return(
            9u16,
            crate::spc_script::SpcValue::int(input.talk_ui_mode as i32),
        );
        match talk_name_data.or(fallback_name_data) {
            Some(value) => {
                let _ = watcher
                    .interp
                    .set_native_return(10u16, crate::spc_script::SpcValue::from_data(value));
            }
            None => {
                let _ = watcher
                    .interp
                    .set_native_return(10u16, crate::spc_script::SpcValue::empty());
            }
        }
        let npc_handle = if self.talking_handle != 0u32 {
            self.talking_handle
        } else {
            hidden_handle as u32
        };
        let _ = watcher
            .interp
            .set_native_return(11u16, crate::spc_script::SpcValue::int(npc_handle as i32));
        let _ = watcher.interp.set_native_return(
            12u16,
            crate::spc_script::SpcValue::int(input.talk_selected),
        );
        let _ = watcher
            .interp
            .set_native_return(13u16, crate::spc_script::SpcValue::int(0i32));
        let _ = watcher
            .interp
            .set_native_return(14u16, crate::spc_script::SpcValue::int(mode_normal));
        let _ = watcher
            .interp
            .set_native_return(15u16, crate::spc_script::SpcValue::int(mode_demo));
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_POLLUTION,
            crate::spc_script::SpcValue::int(input.pollution_degree as i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_NEAR_ACTORS,
            crate::spc_script::SpcValue::int(0i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_NEAR_SAME_ACTORS,
            crate::spc_script::SpcValue::int(0i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_WARP_MARIO,
            crate::spc_script::SpcValue::int(0i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_WARP_FRONT,
            crate::spc_script::SpcValue::int(0i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_FORCE_CLOSE_TALK,
            crate::spc_script::SpcValue::int(0i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_DUMMY_NPC_CONNECT,
            crate::spc_script::SpcValue::int(0i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_EMARIO_DOWN_QUERY,
            crate::spc_script::SpcValue::int(0i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_EMARIO_GOAL_QUERY,
            crate::spc_script::SpcValue::int(0i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_EMARIO_STATE,
            crate::spc_script::SpcValue::int(monteman_reach),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_CUBE_QUERY,
            crate::spc_script::SpcValue::int(0i32),
        );
        let _ = watcher.interp.set_native_return(
            SCRIPT_SLOT_WOODBOX_QUERY,
            crate::spc_script::SpcValue::int(0i32),
        );
        if hidden_handle != 0i32 {
            if let Some(value) = talk_name_data {
                let _ = watcher.interp.set_native_arg_return(
                    7u16,
                    value as i32,
                    crate::spc_script::SpcValue::int(hidden_handle),
                );
            }
        }
    }

    fn dispatch_shine_call(
        &mut self,
        outcome: &mut ScriptOutcome,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) {
        let argc = record.arg_count as usize;
        if record_is(record, b"killShine") {
            if argc > 0usize {
                if let Some(scene) = self.scene_for_arg(watcher_index, &record.args[0usize]) {
                    outcome.kill_shine_scene = scene;
                    self.kill_shine_scene = scene;
                }
            }
            return;
        }
        let mut shine_name = ([0u8; SCRIPT_TEXT_CAP], 0u32);
        let mut demo_name = ([0u8; SCRIPT_TEXT_CAP], 0u32);
        if record_is(record, b"appearShineForWoodBox") {
            let index = if argc > 0usize && record.args[0usize].as_int() == 0i32 {
                0usize
            } else {
                1usize
            };
            let name = if index == 0usize {
                &SCRIPT_WOODBOX_SHINE_1_NAME[0usize..]
            } else {
                &SCRIPT_WOODBOX_SHINE_2_NAME[0usize..]
            };
            shine_name = copy_script_name(name);
            demo_name = copy_script_name(&SCRIPT_WOODBOX_CAMERA_NAME[0usize..]);
        } else {
            let shine_arg = if record_is(record, b"appearShine") {
                1usize
            } else if record_is(record, b"appearShineFromNPC")
                || record_is(record, b"appearShineFromKageMario")
            {
                2usize
            } else {
                1usize
            };
            if argc > shine_arg {
                shine_name = record_string(
                    &self.watchers[watcher_index],
                    &record.args[shine_arg],
                );
            }
            if (record_is(record, b"appearShine") || record_is(record, b"appearShineFromNPC"))
                && argc > 0usize
            {
                demo_name = record_string(
                    &self.watchers[watcher_index],
                    &record.args[0usize],
                );
            }
        }
        outcome.shine_name = shine_name.0;
        outcome.shine_name_len = shine_name.1;
        outcome.demo_name = demo_name.0;
        outcome.demo_name_len = demo_name.1;
        if record_is(record, b"appearShine")
            && copied_name_eq(&shine_name.0, shine_name.1, &SCRIPT_SHINE_RED_COIN_NAME)
            && copied_name_eq(&demo_name.0, demo_name.1, &SCRIPT_CAMERA_RED_COIN_NAME)
            && self.scene_shine_event < 120u32
        {
            outcome.shine_event = self.scene_shine_event;
            self.shine_event = self.scene_shine_event;
        }
        let len = shine_name.1 as usize;
        if len > 0usize && len <= SCRIPT_TEXT_CAP {
            if let Some(scene) = self.scene_for_name(&shine_name.0[0usize..len]) {
                outcome.shine_target_scene = scene;
                self.shine_target_scene = scene;
            }
        } else if record_is(record, b"appearShine")
            && argc > 0usize
            && record.args[0usize].as_int() >= 0i32
            && record.args[0usize].as_int() < 120i32
        {
            let event = record.args[0usize].as_int() as u32;
            outcome.shine_event = event;
            self.shine_event = event;
        }
    }

fn dispatch_warp_calls(
    &mut self,
    outcome: &mut ScriptOutcome,
    watcher_index: usize,
    record: &crate::spc_script::SpcCallRecord,
    input: &ScriptInput,
    argc: usize,
    a0: i32,
) -> bool {
    if record_is(record, b"warpMario") {
        // Retail pops angle, z, y, x; record.args[0] is the stack top.
        if argc >= 4usize {
            let angle = record.args[0usize].as_int() as f32;
            let z = record.args[1usize].as_int() as f32;
            let y = record.args[2usize].as_int() as f32;
            let x = record.args[3usize].as_int() as f32;
            outcome.warp_request = 1u32;
            outcome.warp_x = x;
            outcome.warp_y = y;
            outcome.warp_z = z;
            outcome.warp_angle = wrap_degrees(angle);
            self.warp_request = 1u32;
            self.warp_x = x;
            self.warp_y = y;
            self.warp_z = z;
            self.warp_angle = outcome.warp_angle;
        }
        return true;
    }
    if record_is(record, b"warpFrontToMario") {
        // Retail places the actor 400 units in front of Mario and turns it
        // to face him. `warpFrontToMario` itself pushes an empty result.
        if argc > 0usize {
            outcome.view_handle = a0 as u32;
            let actor_index = self.actor_index_for_arg(watcher_index, &record.args[0usize]);
            if let Some(index) = actor_index {
                let radians = input.hero_angle * std::f32::consts::PI / 180.0f32;
                let sin_angle = f32::sin(radians);
                let cos_angle = f32::cos(radians);
                let scene = crate::name_registry::name_registry_scene_index(
                    &self.registry,
                    index,
                );
                let target = match scene {
                    Some(value) if value < 0xfffeu16 => value as u32 + 1u32,
                    _ => index as u32 + 1u32,
                };
                outcome.place_actor = target;
                outcome.place_actor_x = input.hero_x + 400.0f32 * sin_angle;
                outcome.place_actor_y = input.hero_y;
                outcome.place_actor_z = input.hero_z + 400.0f32 * cos_angle;
                outcome.place_actor_rot_y = wrap_degrees(input.hero_angle - 180.0f32);
                self.place_actor = target;
                self.place_actor_x = outcome.place_actor_x;
                self.place_actor_y = outcome.place_actor_y;
                self.place_actor_z = outcome.place_actor_z;
                self.place_actor_rot_y = outcome.place_actor_rot_y;
            }
        }
        return true;
    }
    false
}

    fn dispatch_call_core(
        &mut self,
        outcome: &mut ScriptOutcome,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
        input: &ScriptInput,
        argc: usize,
        a0: i32,
        a1: i32,
    ) -> bool {
        if record_is(record, b"getSystemFlag")
            || record_is(record, b"getTime")
            || record_is(record, b"getRestTime")
            || record_is(record, b"coinNum")
            || record_is(record, b"isTalkModeNow")
            || record_is(record, b"getNameRefName")
            || record_is(record, b"getNPCType")
            || record_is(record, b"isMapEventFinishedAll")
            || record_is(record, b"yield")
            || record_is(record, b"exit")
            || record_is(record, b"getPollutionLevel")
            || record_is(record, b"isNearActors")
            || record_is(record, b"isNearSameActors")
            || record_is(record, b"isInsideCube")
            || record_is(record, b"checkWoodBox")
            || record_is(record, b"fireStartDemoCamera")
        {
            return true;
        }
        if record_is(record, b"appearShine")
            || record_is(record, b"appearShineFromNPC")
            || record_is(record, b"appearShineFromNPCWithoutDemo")
            || record_is(record, b"appearShineForWoodBox")
            || record_is(record, b"appearShineFromKageMario")
            || record_is(record, b"killShine")
        {
            self.dispatch_shine_call(outcome, watcher_index, record);
            return true;
        }
        if record_is(record, b"refreshWoodBox") {
            self.apply_woodbox_range(watcher_index, record, false);
            return true;
        }
        if record_is(record, b"killWoodBox") {
            self.apply_woodbox_range(watcher_index, record, true);
            return true;
        }
        if record_is(record, b"setTransScale") {
            self.apply_set_trans_scale(watcher_index, record);
            return true;
        }
        if record_is(record, b"startMarioTalking") {
            // Retail calls gpMarioOriginal->startTalking(); only the bounded
            // intent is recorded. The talk pose itself stays host-side.
            self.mario_talking = 1u32;
            outcome.mario_talking = 1u32;
            return true;
        }
        if record_is(record, b"setNextStage") {
            // Retail scripts push stage first and scenario second; record args
            // are top-of-stack, so args[0] is scenario and args[1] is stage.
            // A -1 scenario asks the progression table to choose one.
            if argc >= 2usize {
                let scenario = a0 as u32 & 0xffu32;
                let stage = if a1 < 0i32 {
                    SCRIPT_STAGE_NONE
                } else {
                    a1 as u32
                };
                outcome.requested_stage = stage;
                outcome.requested_scenario = scenario;
                self.requested_stage = stage;
                self.requested_scenario = scenario;
            }
            return true;
        }
        if record_is(record, b"setEventID") {
            // Retail passes (event_id, target name/handle). The event is stored
            // on that named Shine object, not on the global Shine state.
            if argc >= 2usize && a0 >= 0i32 && a0 < 120i32 {
                let event = a0 as u32;
                let mut registry_index = None;
                if record.args[1usize].kind == crate::spc_script::SPC_KIND_STR {
                    let (name, len) = record_string(
                        &self.watchers[watcher_index],
                        &record.args[1usize],
                    );
                    if copied_name_eq(&name, len, &SCRIPT_MANI_SHINE_NAME) {
                        registry_index = crate::name_registry::name_registry_resolve_name(
                            &self.registry,
                            &name[0usize..len as usize],
                        );
                    }
                } else if record.args[1usize].kind == crate::spc_script::SPC_KIND_DATA {
                    let name = self.watchers[watcher_index]
                        .interp
                        .binary
                        .data_string(record.args[1usize].data_value);
                    if script_name_eq(name, &SCRIPT_MANI_SHINE_NAME) {
                        registry_index = crate::name_registry::name_registry_resolve_name(
                            &self.registry,
                            name,
                        );
                    }
                } else if a1 > 0i32 {
                    registry_index = crate::name_registry::name_registry_resolve_handle(
                        &self.registry,
                        a1 as u32,
                    );
                }
                let mut scene_index = None;
                if let Some(value) = registry_index {
                    scene_index = crate::name_registry::name_registry_scene_index(
                        &self.registry,
                        value,
                    );
                }
                if let Some(value) = scene_index {
                    if value < 0xfffeu16 {
                        outcome.event_id = event;
                        outcome.event_target_scene = value as u32 + 1u32;
                        self.event_id = event;
                        self.event_target_scene = value as u32 + 1u32;
                    }
                }
            }
            return true;
        }
        if record_is(record, b"getAddressFromViewObjName")
            || record_is(record, b"getNameRefHandle")
        {
            // Retail pops one string and searches TNameRefGen; the guest port
            // returns the bounded name_registry handle for any known name (or
            // the existing bounded synthetic integer handle). No raw retail
            // pointer is claimed.
            if argc > 0usize {
                outcome.view_handle = self.handle_for_arg(watcher_index, &record.args[0usize]);
            }
            return true;
        }
        if record_is(record, b"setHide4LiveActor") {
            if argc >= 2usize && a0 != 0i32
                && record.args[1usize].kind == crate::spc_script::SPC_KIND_STR
            {
                let (name, len) = record_string(
                    &self.watchers[watcher_index],
                    &record.args[1usize],
                );
                if copied_name_eq(&name, len, &SCRIPT_HIDDEN_SIGN_NPC_NAME) {
                    outcome.hide_npc = 1u32;
                    self.hide_npc = 1u32;
                }
            }
            return true;
        }
        if self.dispatch_warp_calls(outcome, watcher_index, record, input, argc, a0) {
            return true;
        }
        false
    }

    fn spawn_red_coin_generated(&mut self, outcome: &mut ScriptOutcome) {
        let switch_ticks = self.switch_timer;
        self.red_coin_generated_active = 1u32;
        self.red_coin_generated_spawn_mask = 0xffu8;
        self.red_coin_generated_taken_mask = 0u8;
        self.red_coin_generated_taken = 0u32;
        self.red_coin_generated_disappear_frames =
            switch_ticks.saturating_sub(SCRIPT_RED_COIN_UNTOUCHABLE_FRAMES);
        self.red_coin_generated_display_centiseconds = switch_ticks
            / SCRIPT_RED_COIN_TIMER_TICKS_PER_SECOND
            * SCRIPT_RED_COIN_TIMER_CENTISECONDS_PER_SECOND;
        self.red_coin_generated_complete = 0u32;
        outcome.red_coin_generated_active = self.red_coin_generated_active;
        outcome.red_coin_generated_spawn_mask = self.red_coin_generated_spawn_mask;
        outcome.red_coin_generated_taken_mask = self.red_coin_generated_taken_mask;
        outcome.red_coin_generated_taken = self.red_coin_generated_taken;
        outcome.red_coin_generated_disappear_frames = self.red_coin_generated_disappear_frames;
        outcome.red_coin_generated_display_centiseconds =
            self.red_coin_generated_display_centiseconds;
        outcome.red_coin_generated_complete = self.red_coin_generated_complete;
    }

    fn sync_red_coin_generated(&mut self, outcome: &mut ScriptOutcome) {
        if self.red_coin_generated_active == 0u32 {
            self.red_coin_generated_taken_mask = 0u8;
            self.red_coin_generated_taken = 0u32;
            self.red_coin_generated_complete = 0u32;
            outcome.red_coin_generated_taken_mask = 0u8;
            outcome.red_coin_generated_taken = 0u32;
            outcome.red_coin_generated_complete = 0u32;
            return;
        }
        // Read the flag the script can itself observe, not a private copy.
        let taken = self.flag_value(SCRIPT_MSF_RED_COIN_COUNT as u32);
        let slot_cap = SCRIPT_RED_COIN_SPAWN_CAP as u32;
        let bounded_taken = if taken > slot_cap { slot_cap } else { taken };
        let mut mask = 0u8;
        let mut slot = 0u32;
        while slot < bounded_taken {
            mask |= 1u8 << slot;
            slot += 1u32;
        }
        self.red_coin_generated_taken_mask = mask;
        self.red_coin_generated_taken = bounded_taken;
        self.red_coin_generated_complete = if bounded_taken >= slot_cap { 1u32 } else { 0u32 };
        outcome.red_coin_generated_taken_mask = self.red_coin_generated_taken_mask;
        outcome.red_coin_generated_taken = self.red_coin_generated_taken;
        outcome.red_coin_generated_complete = self.red_coin_generated_complete;
    }

    fn dispatch_call_talk_audio(
        &mut self,
        outcome: &mut ScriptOutcome,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
        a0: i32,
        a1: i32,
    ) -> bool {
        if record_is(record, b"forceCloseTalk") {
            outcome.force_close_talk = 1u32;
            self.force_close_talk = 1u32;
            return true;
        }
        if record_is(record, b"__forceStartTalk")
            || record_is(record, b"__forceStartTalkExceptNpc")
        {
            // The call itself is the gameplay intent. Do not require the
            // registry handle to be nonzero: the native port records the talk
            // request and lets the staged text layer present it.
            outcome.force_talk = 1u32;
            self.force_talk = 1u32;
            // The retail helper waits for `isTalkModeNow` inside the same
            // interpreter run. Publish talk mode immediately so the script can
            // reach `setTalkMsgID` instead of yielding before the message.
            let _ = self.watchers[watcher_index]
                .interp
                .set_native_return(6u16, crate::spc_script::SpcValue::int(1i32));
            return true;
        }
        if record_is(record, b"appear8RedCoinsAndTimer") {
            // Retail verifies zero arguments. Name and arity gate the bounded
            // lifecycle; sym_index is never consulted.
            if record.arg_count == 0u32 {
                outcome.red_coin_timer = self.switch_timer;
                outcome.red_coin_spawn_count = 8u32;
                self.red_coin_timer = self.switch_timer;
                self.red_coin_spawn_count = 8u32;
                let value = self.switch_timer as i32;
                self.timer_configure(0usize, SCRIPT_TIMER_MODE_COUNT_DOWN, value, value);
                self.spawn_red_coin_generated(outcome);
            }
            return true;
        }
        if record_is(record, b"startAppearJetBalloon") {
            if a0 == 1i32 && a1 == 0i32 {
                outcome.jet_balloon_mask |= 1u32;
                outcome.jet_balloon_counts[0usize] = SCRIPT_JET_BALLOON_NOZZLE_0_COUNT;
                self.jet_balloon_mask |= 1u32;
                self.jet_balloon_counts[0usize] = SCRIPT_JET_BALLOON_NOZZLE_0_COUNT;
            } else if a0 == 1i32 && a1 == 1i32 {
                outcome.jet_balloon_mask |= 2u32;
                outcome.jet_balloon_counts[1usize] = SCRIPT_JET_BALLOON_NOZZLE_1_COUNT;
                self.jet_balloon_mask |= 2u32;
                self.jet_balloon_counts[1usize] = SCRIPT_JET_BALLOON_NOZZLE_1_COUNT;
            } else if a0 == 1i32 && a1 == 2i32 {
                outcome.red_coin_counter = 1u32;
                self.red_coin_counter = 1u32;
            }
            return true;
        }
        if record_is(record, b"startBGM") {
            outcome.bgm_start = a0 as u32;
            self.bgm_start = a0 as u32;
            return true;
        }
        if record_is(record, b"stopBGM") {
            outcome.bgm_stop = a0 as u32;
            self.bgm_stop = a0 as u32;
            return true;
        }
        if record_monteman_audio(outcome, record, &mut self.bgm_start) {
            return true;
        }
        if record_se_dispatch(outcome, record) {
            return true;
        }
        false
    }

    fn dispatch_call_timers_flags(
        &mut self,
        outcome: &mut ScriptOutcome,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
        argc: usize,
        a0: i32,
        a1: i32,
    ) -> bool {
        if record_is(record, b"insertTimer") {
            let time = if argc > 0usize { a0 } else { 0i32 };
            let kind = if argc > 1usize { a1 } else { 0i32 };
            let limit = timer_start_limit(kind, time);
            if kind == 1i32 {
                self.timer_configure(0usize, SCRIPT_TIMER_MODE_COUNT_UP, limit, 0i32);
            } else if kind == 2i32 {
                let value = if time > 0i32 { limit } else { self.timers[0usize] };
                self.timer_configure(0usize, SCRIPT_TIMER_MODE_COUNT_DOWN, limit, value);
            } else {
                let value = self.timers[0usize];
                self.timer_configure(0usize, SCRIPT_TIMER_MODE_NONE, limit, value);
            }
            return true;
        }
        if record_is(record, b"startTimer") {
            let time = if argc > 0usize { a0 } else { 0i32 };
            let value = self.timers[0usize];
            self.timer_configure(
                0usize,
                SCRIPT_TIMER_MODE_MOVE,
                time.saturating_mul(100i32),
                value,
            );
            return true;
        }
        if record_is(record, b"stopTimer") {
            let value = self.timers[0usize];
            self.timer_configure(0usize, SCRIPT_TIMER_MODE_NONE, self.timer_limit[0usize], value);
            outcome.timer_stop = 1u32;
            self.timer_stop = 1u32;
            if self.watcher_is_red_coin_timer(watcher_index) {
                outcome.timer_stop_red_coin = 1u32;
            }
            return true;
        }
        if flag_record_kind(record) != 0u8 {
            self.apply_flag_call(watcher_index, record);
            return true;
        }
        if record_is(record, b"startMiss") {
            outcome.start_miss = outcome.start_miss.saturating_add(1u32);
            self.start_miss = self.start_miss.saturating_add(1u32);
            return true;
        }
        if record_is(record, b"gameOver") {
            outcome.game_over = outcome.game_over.saturating_add(1u32);
            self.game_over = self.game_over.saturating_add(1u32);
            return true;
        }
        if record_is(record, b"setTalkMsgID") {
            if a0 == 1i32 && a1 >= 0i32 {
                outcome.talk_msg = a1 as u32;
                self.talk_msg = a1 as u32;
            }
            return true;
        }
        false
    }

    fn dispatch_call_monteman(
        &mut self,
        outcome: &mut ScriptOutcome,
        record: &crate::spc_script::SpcCallRecord,
    ) -> bool {
        if record_is(record, b"startMonteman") {
            self.apply_start_monteman(record);
            outcome.monteman_replay_id = self.monteman_replay_id;
            outcome.monteman_running = self.monteman_running;
            outcome.monteman_goal = self.monteman_goal;
            outcome.monteman_handle = self.monteman_handle;
            outcome.monteman_doing = self.monteman_doing;
            return true;
        }
        if record_is(record, b"monteManReachFlag") {
            // The value is published only through the slot-27 generic return.
            outcome.monteman_goal = self.monteman_goal;
            return true;
        }
        if record_is(record, b"appearReadyGo") {
            // Retail calls the console's startAppearReady(); the guest records
            // only a bounded request. Literal Ready/Go text stays host-side.
            self.monteman_ready_go = 1u32;
            outcome.monteman_ready_go = 1u32;
            return true;
        }
        false
    }

    // EventWatcher.cpp verifies exactly one argument. Arg 0 wears sunglasses:
    // fade request 2, flag 0x5000D set, shirt restored only with shine 0x10077.
    // Arg 1 takes them off: fade request 3, flag cleared, shirt cleared.
    fn apply_change_sunglass(
        &mut self,
        record: &crate::spc_script::SpcCallRecord,
    ) -> bool {
        if !record_is(record, b"changeSunglass")
            || record.arg_count != SCRIPT_SUNGLASS_ARG_CAP
        {
            return false;
        }
        let arg = record.args[0usize].as_int();
        if arg == SCRIPT_SUNGLASS_ARG_WEAR {
            self.sunglasses_on = 1u32;
            self.sunglass_fade = SCRIPT_SUNGLASS_FADE_WEAR;
            self.flag_set(SCRIPT_FLAG_SUNGLASSES, 1u32);
            if self.flag_value(SCRIPT_FLAG_SHINE_10077) != 0u32 {
                self.has_shirt = 1u32;
            }
            return true;
        }
        if arg == SCRIPT_SUNGLASS_ARG_TAKE_OFF {
            self.sunglasses_on = 0u32;
            self.has_shirt = 0u32;
            self.sunglass_fade = SCRIPT_SUNGLASS_FADE_TAKE_OFF;
            self.flag_set(SCRIPT_FLAG_SUNGLASSES, 0u32);
            return true;
        }
        false
    }

    fn dispatch_call_sunglass(
        &mut self,
        outcome: &mut ScriptOutcome,
        record: &crate::spc_script::SpcCallRecord,
    ) -> bool {
        if !record_is(record, b"changeSunglass") {
            return false;
        }
        if self.apply_change_sunglass(record) {
            outcome.sunglasses_on = self.sunglasses_on;
            outcome.has_shirt = self.has_shirt;
            outcome.sunglass_fade = self.sunglass_fade;
        }
        true
    }

    // Exactly one STR/DATA argument and one exact known camera name. No raw
    // index or pointer into the script is retained.
    fn record_demo_camera_name(
        &self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) -> Option<([u8; SCRIPT_TEXT_CAP], u32)> {
        if watcher_index >= self.watchers.len() || record.arg_count != 1u32 {
            return None;
        }
        let value = &record.args[0usize];
        if value.kind != crate::spc_script::SPC_KIND_STR
            && value.kind != crate::spc_script::SPC_KIND_DATA
        {
            return None;
        }
        let name = self.watchers[watcher_index]
            .interp
            .binary
            .data_string(value.data_value);
        if name.len() == 0usize || name.len() > SCRIPT_TEXT_CAP {
            return None;
        }
        Some(copy_script_name(name))
    }

    fn apply_demo_camera_call(
        &mut self,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
        started: &mut u32,
    ) -> bool {
        if !record_is(record, b"fireStartDemoCamera") {
            return false;
        }
        let name = match self.record_demo_camera_name(watcher_index, record) {
            Some(value) => value,
            None => return false,
        };
        let kind = demo_camera_kind(&name.0[0usize..name.1 as usize]);
        if kind == 0u8 {
            return false;
        }
        if self.demo_request_active != 0u32 {
            return true;
        }
        self.demo_request_active = 1u32;
        self.demo_start_tick = self.tick_count;
        self.demo_ticks_left = SCRIPT_DEMO_TICK_BUDGET;
        self.demo_camera_kind = kind;
        self.demo_camera_name = name.0;
        self.demo_camera_name_len = name.1;
        *started = 1u32;
        true
    }

    // Retail console text is reduced to fixed ids. The exact Shift-JIS bytes
    // are compared in a bounded SCRIPT_TEXT_CAP buffer and never stored.
    fn dispatch_call_intent(
        &mut self,
        outcome: &mut ScriptOutcome,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
    ) -> bool {
        if record_is(record, b"print") {
            if record.arg_count == 1u32 && watcher_index < self.watchers.len() {
                let trace_text =
                    record_string(&self.watchers[watcher_index], &record.args[0usize]);
                if copied_name_eq(
                    &trace_text.0,
                    trace_text.1,
                    &SCRIPT_PRINT_KAGE_GATE_ARRIVED_TEXT,
                ) {
                    self.print_intent_mask |= SCRIPT_PRINT_INTENT_KAGE_GATE_ARRIVED;
                    outcome.print_intent_mask = self.print_intent_mask;
                } else if copied_name_eq(
                    &trace_text.0,
                    trace_text.1,
                    &SCRIPT_PRINT_MARIO_GATE_NEAR_TEXT,
                ) {
                    self.print_intent_mask |= SCRIPT_PRINT_INTENT_MARIO_GATE_NEAR;
                    outcome.print_intent_mask = self.print_intent_mask;
                }
            }
            return true;
        }
        if record_is(record, b"maniCoinFallDown") {
            // Retail starts a star/particle presentation; guest records id 1.
            if record.arg_count == 0u32 {
                self.mani_coin_fall_intent = SCRIPT_MANI_COIN_FALL_INTENT_REQUEST;
                outcome.mani_coin_fall_intent = self.mani_coin_fall_intent;
            }
            return true;
        }
        false
    }

    fn dispatch_call(
        &mut self,
        outcome: &mut ScriptOutcome,
        watcher_index: usize,
        record: &crate::spc_script::SpcCallRecord,
        input: &ScriptInput,
    ) {
        if watcher_index >= self.watchers.len() {
            return;
        }
        self.dispatch_count = self.dispatch_count.saturating_add(1u32);
        let argc = record.arg_count as usize;
        let a0 = record.args[0usize].as_int();
        let a1 = record.args[1usize].as_int();
        if self.dispatch_call_core(outcome, watcher_index, record, input, argc, a0, a1) {
            return;
        }
        if self.dispatch_call_monteman(outcome, record) {
            return;
        }
        if self.dispatch_call_sunglass(outcome, record) {
            return;
        }
        if self.dispatch_call_intent(outcome, watcher_index, record) {
            return;
        }
        if self.dispatch_call_talk_audio(outcome, watcher_index, record, a0, a1) {
            return;
        }
        let _ = self.dispatch_call_timers_flags(outcome, watcher_index, record, argc, a0, a1);
    }
    fn advance_timers(&mut self, step: f32) {
        if step <= 0.0f32 {
            return;
        }
        let mut centiseconds = step * 100.0f32;
        if centiseconds > 8.0f32 {
            centiseconds = 8.0f32;
        }
        let mut at = 0usize;
        while at < SCRIPT_TIMER_CAP {
            if self.timer_mode[at] != SCRIPT_TIMER_MODE_NONE {
                self.timer_frac[at] = self.timer_frac[at] + centiseconds;
                let whole = self.timer_frac[at] as i32;
                if whole > 0i32 {
                    self.timer_frac[at] = self.timer_frac[at] - whole as f32;
                    self.timer_elapsed[at] = self.timer_elapsed[at].saturating_add(whole);
                    self.timers[at] = timer_display_value(
                        self.timer_mode[at],
                        self.timer_elapsed[at],
                        self.timer_limit[at],
                    );
                }
            }
            at += 1usize;
        }
    }

    pub fn tick(&mut self, input: &ScriptInput) -> ScriptOutcome {
        let mut outcome = ScriptOutcome::empty();
        let before = self.dispatch_count;
        self.tick_count = self.tick_count.saturating_add(1u32);
        // Budget expires once per tick at the top, never in set_returns().
        if self.demo_request_active != 0u32 {
            if self.tick_count > self.demo_start_tick && self.demo_ticks_left > 1u32 {
                self.demo_ticks_left = self.demo_ticks_left.saturating_sub(1u32);
            } else {
                self.demo_request_active = 0u32;
                self.demo_ticks_left = 0u32;
            }
        }
        self.advance_timers(input.step);
        self.scene_shine_event = input.scene_shine_event;
        self.switch_timer = input.red_coin_switch_timer;
        self.flag_set(
            SCRIPT_MSF_RED_COIN_COUNT as u32,
            input.red_coin_count,
        );
        let switch_value = if input.switch_pressed != 0u32 { 1u32 } else { 0u32 };
        self.flag_set(SCRIPT_MSF_RED_COIN_SWITCH, switch_value);
        self.sync_red_coin_generated(&mut outcome);
        self.shine_event = SCRIPT_NONE;
        self.event_id = SCRIPT_NONE;
        self.event_target_scene = SCRIPT_NONE;
        self.shine_target_scene = SCRIPT_NONE;
        self.kill_shine_scene = SCRIPT_NONE;
        self.requested_stage = SCRIPT_STAGE_NONE;
        self.requested_scenario = 0xffu32;
        self.start_miss = 0u32;
        self.game_over = 0u32;
        self.talk_msg = 0u32;
        self.bgm_start = SCRIPT_NONE;
        self.bgm_stop = SCRIPT_NONE;
        self.timer_stop = 0u32;
        self.force_talk = 0u32;
        self.red_coin_counter = 0u32;
        self.jet_balloon_mask = 0u32;
        self.jet_balloon_counts = [0u32; SCRIPT_JET_BALLOON_CAP];
        self.red_coin_timer = SCRIPT_NONE;
        self.red_coin_spawn_count = 0u32;
        self.hide_npc = 0u32;
        self.view_handle = 0u32;
        self.warp_request = 0u32;
        self.warp_x = 0.0f32;
        self.warp_y = 0.0f32;
        self.warp_z = 0.0f32;
        self.warp_angle = 0.0f32;
        self.place_actor = SCRIPT_STAGE_NONE;
        self.place_actor_x = 0.0f32;
        self.place_actor_y = 0.0f32;
        self.place_actor_z = 0.0f32;
        self.place_actor_rot_y = 0.0f32;
        self.force_close_talk = 0u32;
        self.mario_talking = 0u32;
        self.cube_query_result = 0i32;
        self.woodbox_query_result = 0i32;
        self.trans_scale_count = 0usize;
        self.emario_handles = [0u32; SCRIPT_EMARIO_STATE_CAP];
        self.emario_doing = [0u8; SCRIPT_EMARIO_STATE_CAP];
        self.emario_balloon_msg = [0i32; SCRIPT_EMARIO_STATE_CAP];
        self.emario_balloon_duration = [0i32; SCRIPT_EMARIO_STATE_CAP];
        self.emario_count = 0usize;
        self.gate_handles = [0u32; SCRIPT_EMARIO_STATE_CAP];
        self.gate_open = [0u8; SCRIPT_EMARIO_STATE_CAP];
        self.gate_count = 0usize;
        self.print_intent_mask = 0u8;
        self.mani_coin_fall_intent = 0u8;
        self.hero_x = input.hero_x;
        self.hero_y = input.hero_y;
        self.hero_z = input.hero_z;
        self.hero_angle = input.hero_angle;
        self.pollution_degree = input.pollution_degree;
        self.talk_ui_mode = input.talk_ui_mode;
        self.talk_selected = input.talk_selected;
        let mut index = 0usize;
        while index < self.watchers.len() {
            let mut active = false;
            let mut running = false;
            let mut error = 0u32;
            {
                let watcher = &self.watchers[index];
                active = watcher.active;
                running = watcher.interp.running;
                error = watcher.interp.error;
            }
            if active && running && error == 0u32 {
                self.set_returns(index, input);
                let mut calls: Vec<crate::spc_script::SpcCallRecord> =
                    Vec::with_capacity(crate::spc_script::SPC_CALL_CAP);
                calls.resize(
                    crate::spc_script::SPC_CALL_CAP,
                    crate::spc_script::SpcCallRecord::empty(),
                );
                let mut calls_len = 0usize;
                let mut baseline = crate::spc_script::SpcInterp::new(
                    crate::spc_script::SpcBinary::empty(),
                    0i32,
                );
                {
                    let watcher = &mut self.watchers[index];
                    baseline = watcher.interp.clone();
                    watcher.interp.steps_left = watcher.interp.steps_to_do;
                    let _ = watcher.interp.run(SCRIPT_STEP_BUDGET as u32);
                    let mut call_index = 0usize;
                    while call_index < watcher.interp.call_count
                        && call_index < crate::spc_script::SPC_CALL_CAP
                    {
                        calls[call_index] = watcher.interp.calls[call_index].copy();
                        calls_len = call_index + 1usize;
                        call_index += 1usize;
                    }
                    watcher.interp.call_count = 0usize;
                }
                let mut needs_replay = false;
                let mut query_slots: Vec<u16> = Vec::with_capacity(calls_len);
                let mut query_keys: Vec<[i32; crate::spc_script::SPC_CALL_ARGS_CAP]> =
                    Vec::with_capacity(calls_len);
                let mut query_values: Vec<i32> = Vec::with_capacity(calls_len);
                let mut query_key_counts: Vec<usize> = Vec::with_capacity(calls_len);
                let mut call_index = 0usize;
                while call_index < calls_len {
                    let record = &calls[call_index];
                    if flag_record_kind(record) != 0u8 {
                        needs_replay = true;
                    }
                    if actor_flag_set_kind(record) != 0u8 {
                        needs_replay = true;
                        self.apply_actor_flag_call(index, record);
                    }
                    if record_is(record, b"__forceStartTalk")
                        || record_is(record, b"__forceStartTalkExceptNpc")
                    {
                        needs_replay = true;
                        self.capture_talk_call(index, record);
                    }
                    if record_is(record, b"forceCloseTalk") {
                        needs_replay = true;
                        self.talking_handle = 0u32;
                        self.talking_name_len = 0u32;
                    }
                    if record_is(record, b"connectDummyNpc")
                        || record_is(record, b"onTalkToDummyNpc")
                        || record_is(record, b"setNpcTalkForbidCount")
                    {
                        self.apply_dummy_npc_call(index, record);
                    }
                    if record_is(record, b"startEMarioRunAway")
                        || record_is(record, b"startEMarioGateDrawing")
                        || record_is(record, b"startEMarioDisappear")
                        || record_is(record, b"startOpenModelGate")
                        || record_is(record, b"setNpcBalloonMessage")
                    {
                        self.apply_emario_call(index, record);
                    }
                    if record_is(record, b"refreshWoodBox") {
                        self.apply_woodbox_range(index, record, false);
                    }
                    if record_is(record, b"killWoodBox") {
                        self.apply_woodbox_range(index, record, true);
                    }
                    if record_is(record, b"setTransScale") {
                        self.apply_set_trans_scale(index, record);
                    }
                    if record_is(record, b"startMarioTalking") {
                        self.mario_talking = 1u32;
                    }
                    if record_is(record, b"startMonteman") {
                        self.apply_start_monteman(record);
                    }
                    if record_is(record, b"changeSunglass") {
                        self.apply_change_sunglass(record);
                    }
                    if record_is(record, b"fireStartDemoCamera")
                        && self.apply_demo_camera_call(
                            index,
                            record,
                            &mut outcome.demo_camera_started,
                        )
                    {
                        needs_replay = true;
                    }
                    if record_is(record, b"appearReadyGo") {
                        self.monteman_ready_go = 1u32;
                    }
                    if record_is(record, b"monteManReachFlag") {
                        // Zero args: refresh the shared generic return after
                        // bounded state updates. No arg-keyed entry is added.
                        needs_replay = true;
                    }
                    let query_kind = query_record_kind(record);
                    if query_kind != 0u8 {
                        needs_replay = true;
                        let arg_total = record.arg_count as usize;
                        let mut key_count = arg_total;
                        if key_count > crate::spc_script::SPC_CALL_ARGS_CAP {
                            key_count = crate::spc_script::SPC_CALL_ARGS_CAP;
                        }
                        let mut keys = [0i32; crate::spc_script::SPC_CALL_ARGS_CAP];
                        let mut key_at = 0usize;
                        while key_at < key_count {
                            keys[key_at] = record.args[key_at].arg_key();
                            key_at += 1usize;
                        }
                        let slot = if query_kind == 1u8 {
                            SCRIPT_SLOT_NEAR_ACTORS
                        } else if query_kind == 2u8 {
                            SCRIPT_SLOT_NEAR_SAME_ACTORS
                        } else if query_kind == 3u8 {
                            SCRIPT_SLOT_ACTOR_FLAG_QUERY
                        } else if query_kind == 5u8 {
                            SCRIPT_SLOT_DUMMY_NPC_CONNECT
                        } else if query_kind == 6u8 {
                            SCRIPT_SLOT_EMARIO_DOWN_QUERY
                        } else if query_kind == 7u8 {
                            SCRIPT_SLOT_EMARIO_GOAL_QUERY
                        } else if query_kind == 8u8 {
                            SCRIPT_SLOT_CUBE_QUERY
                        } else if query_kind == 9u8 {
                            SCRIPT_SLOT_WOODBOX_QUERY
                        } else {
                            7u16
                        };
                        let value = if query_kind == 1u8 {
                            self.near_actor_count(index, record)
                        } else if query_kind == 2u8 {
                            self.near_same_actor_count(index, record)
                        } else if query_kind == 3u8 {
                            self.actor_flag_query_value(index, record)
                        } else if query_kind == 5u8 {
                            if self.dummy_connect_valid(index, record) {
                                1i32
                            } else {
                                0i32
                            }
                        } else if query_kind == 6u8 {
                            self.emario_query_value(
                                index,
                                record,
                                SCRIPT_EM_DOING_DOWN_ANIMATION,
                            )
                        } else if query_kind == 7u8 {
                            self.emario_query_value(
                                index,
                                record,
                                SCRIPT_EM_DOING_REACHED_GATE,
                            )
                        } else if query_kind == 8u8 {
                            self.is_inside_cube_value(input, record)
                        } else if query_kind == 9u8 {
                            self.check_woodbox_value(record)
                        } else if record.arg_count > 0u32 {
                            self.handle_for_arg(index, &record.args[0usize]) as i32
                        } else {
                            0i32
                        };
                        { let __push_value = slot; let __push_at = query_slots.len(); query_slots.resize(__push_at + 1usize, __push_value.clone()); query_slots[__push_at] = __push_value; };
                        { let __push_value = keys; let __push_at = query_keys.len(); query_keys.resize(__push_at + 1usize, __push_value.clone()); query_keys[__push_at] = __push_value; };
                        { let __push_value = key_count; let __push_at = query_key_counts.len(); query_key_counts.resize(__push_at + 1usize, __push_value.clone()); query_key_counts[__push_at] = __push_value; };
                        { let __push_value = value; let __push_at = query_values.len(); query_values.resize(__push_at + 1usize, __push_value.clone()); query_values[__push_at] = __push_value; };
                    }
                    call_index += 1usize;
                }
                if needs_replay {
                    call_index = 0usize;
                    while call_index < calls_len {
                        self.apply_flag_call(index, &calls[call_index]);
                        call_index += 1usize;
                    }
                    {
                        let watcher = &mut self.watchers[index];
                        watcher.interp = baseline.clone();
                    }
                    self.set_returns(index, input);
                    let mut query_index = 0usize;
                    while query_index < query_values.len() {
                        let key_count = query_key_counts[query_index];
                        if key_count > 0usize && index < self.watchers.len() {
                            let _ = self.watchers[index].interp.set_native_arg_return_many(
                                query_slots[query_index],
                                &query_keys[query_index][0usize..key_count],
                                crate::spc_script::SpcValue::int(query_values[query_index]),
                            );
                        }
                        query_index += 1usize;
                    }
                    calls_len = 0usize;
                    {
                        let watcher = &mut self.watchers[index];
                        watcher.interp.steps_left = watcher.interp.steps_to_do;
                        let _ = watcher.interp.run(SCRIPT_STEP_BUDGET as u32);
                        call_index = 0usize;
                        while call_index < watcher.interp.call_count
                            && call_index < crate::spc_script::SPC_CALL_CAP
                        {
                            calls[call_index] = watcher.interp.calls[call_index].copy();
                            calls_len = call_index + 1usize;
                            call_index += 1usize;
                        }
                        watcher.interp.call_count = 0usize;
                    }
                }
                call_index = 0usize;
                while call_index < calls_len {
                    self.dispatch_call(&mut outcome, index, &calls[call_index], input);
                    call_index += 1usize;
                }
                let mut stopped = false;
                let mut next_error = 0u32;
                {
                    let watcher = &mut self.watchers[index];
                    stopped = !watcher.interp.running || watcher.interp.error != 0u32;
                    next_error = watcher.interp.error;
                    watcher.active = !stopped;
                }
                if next_error != 0u32 {
                    self.last_error = next_error;
                }
            }
            index += 1usize;
        }
        outcome.dispatch_count = self.dispatch_count.saturating_sub(before);
        outcome.active_watchers = 0u32;
        let mut at = 0usize;
        while at < self.watchers.len() {
            if self.watchers[at].active {
                outcome.active_watchers = outcome.active_watchers.saturating_add(1u32);
            }
            at += 1usize;
        }
        outcome.shine_event = self.shine_event;
        outcome.event_id = self.event_id;
        outcome.event_target_scene = self.event_target_scene;
        outcome.shine_target_scene = self.shine_target_scene;
        outcome.kill_shine_scene = self.kill_shine_scene;
        outcome.requested_stage = self.requested_stage;
        outcome.requested_scenario = self.requested_scenario;
        outcome.start_miss = self.start_miss;
        outcome.game_over = self.game_over;
        outcome.talk_msg = self.talk_msg;
        outcome.last_error = self.last_error;
        outcome.bgm_start = self.bgm_start;
        outcome.bgm_stop = self.bgm_stop;
        outcome.view_handle = self.view_handle;
        outcome.hide_npc = self.hide_npc;
        outcome.red_coin_timer = self.red_coin_timer;
        outcome.red_coin_spawn_count = self.red_coin_spawn_count;
        outcome.red_coin_counter = self.red_coin_counter;
        outcome.red_coin_generated_active = self.red_coin_generated_active;
        outcome.red_coin_generated_spawn_mask = self.red_coin_generated_spawn_mask;
        outcome.red_coin_generated_taken_mask = self.red_coin_generated_taken_mask;
        outcome.red_coin_generated_taken = self.red_coin_generated_taken;
        outcome.red_coin_generated_disappear_frames = self.red_coin_generated_disappear_frames;
        outcome.red_coin_generated_display_centiseconds =
            self.red_coin_generated_display_centiseconds;
        outcome.red_coin_generated_complete = self.red_coin_generated_complete;
        outcome.jet_balloon_mask = self.jet_balloon_mask;
        outcome.jet_balloon_counts = self.jet_balloon_counts;
        outcome.timer_stop = self.timer_stop;
        outcome.force_talk = self.force_talk;
        outcome.warp_request = self.warp_request;
        outcome.warp_x = self.warp_x;
        outcome.warp_y = self.warp_y;
        outcome.warp_z = self.warp_z;
        outcome.warp_angle = self.warp_angle;
        outcome.place_actor = self.place_actor;
        outcome.place_actor_x = self.place_actor_x;
        outcome.place_actor_y = self.place_actor_y;
        outcome.place_actor_z = self.place_actor_z;
        outcome.place_actor_rot_y = self.place_actor_rot_y;
        outcome.force_close_talk = self.force_close_talk;
        outcome.cube_query_result = self.cube_query_result;
        outcome.woodbox_query_result = self.woodbox_query_result;
        outcome.woodbox_alive_total = self.woodbox_alive_total;
        outcome.woodbox_dead_mask = self.woodbox_dead_mask;
        outcome.mario_talking = self.mario_talking;
        outcome.trans_scale_count = self.trans_scale_count;
        outcome.trans_scale_handles = self.trans_scale_handles;
        outcome.trans_scale_values = self.trans_scale_values;
        outcome.monteman_replay_id = self.monteman_replay_id;
        outcome.monteman_running = self.monteman_running;
        outcome.monteman_goal = self.monteman_goal;
        outcome.monteman_handle = self.monteman_handle;
        outcome.monteman_doing = self.monteman_doing;
        outcome.monteman_ready_go = self.monteman_ready_go;
        outcome.sunglasses_on = self.sunglasses_on;
        outcome.has_shirt = self.has_shirt;
        outcome.sunglass_fade = self.sunglass_fade;
        outcome.script_mode_normal = self.script_mode_normal;
        outcome.script_mode_demo = self.script_mode_demo;
        outcome.demo_request_active = self.demo_request_active;
        outcome.demo_ticks_left = self.demo_ticks_left;
        outcome.demo_camera_kind = self.demo_camera_kind;
        outcome.demo_camera_name = self.demo_camera_name;
        outcome.demo_camera_name_len = self.demo_camera_name_len;
        outcome.print_intent_mask = self.print_intent_mask;
        outcome.mani_coin_fall_intent = self.mani_coin_fall_intent;
        outcome.emario_handles = self.emario_handles;
        outcome.emario_doing = self.emario_doing;
        outcome.emario_balloon_msg = self.emario_balloon_msg;
        outcome.emario_balloon_duration = self.emario_balloon_duration;
        outcome.emario_count = self.emario_count;
        outcome.gate_handles = self.gate_handles;
        outcome.gate_open = self.gate_open;
        outcome.gate_count = self.gate_count;
        outcome
    }
}
