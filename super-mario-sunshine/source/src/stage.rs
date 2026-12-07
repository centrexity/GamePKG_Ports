use crate::prm::GessoParams;
use crate::prm::HamuKuriParams;
use crate::prm::KukkuParams;
use crate::prm::NpcParams;
use crate::prm::PakkunParams;
use crate::prm::TelesaParams;
use crate::pollution::PollutionRuntime;
pub struct BmdVert { pub x: f32, pub y: f32, pub z: f32, pub u: f32, pub v: f32, pub color: [u8; 4] }
pub struct BmdTri {
    pub a: u16, pub b: u16, pub c: u16, pub mat: u16,
    pub tex: [u16; 3], pub clr: [u16; 3], pub color: [[u8; 4]; 3],
    pub gpu_uv: [[f32; 2]; 3], pub gpu_color: [[u8; 4]; 3], pub tex_slot: u16,
}
impl Clone for BmdVert {
    fn clone(&self) -> BmdVert {
        BmdVert { x: self.x, y: self.y, z: self.z, u: self.u, v: self.v, color: self.color }
    }
}
impl Clone for BmdTri {
    fn clone(&self) -> BmdTri {
        BmdTri { a: self.a, b: self.b, c: self.c, mat: self.mat,
            tex: self.tex, clr: self.clr, color: self.color,
            gpu_uv: self.gpu_uv, gpu_color: self.gpu_color, tex_slot: self.tex_slot }
    }
}
pub struct ActorGeometry {
    pub file: [u8; 32], pub file_len: u8,
    pub verts: Vec<BmdVert>, pub tris: Vec<BmdTri>, pub states: Vec<MatState>,
    pub gpu_frames: Vec<Option<crate::bti::Frame>>,
    pub gpu_filter: Vec<u8>, pub gpu_wrap: Vec<(u8, u8)>,
    pub vcount: u32, pub tcount: u32,
}
pub struct ActorInstance {
    pub geo: u16, pub kind: u8,
    pub x: f32, pub y: f32, pub z: f32,
    pub rx: f32, pub ry: f32, pub rz: f32,
    pub sx: f32, pub sy: f32, pub sz: f32,
    pub alpha: f32,
}
impl Clone for ActorGeometry {
    fn clone(&self) -> ActorGeometry {
        ActorGeometry { file: self.file, file_len: self.file_len,
            verts: self.verts.clone(), tris: self.tris.clone(), states: self.states.clone(),
            gpu_frames: self.gpu_frames.clone(), gpu_filter: self.gpu_filter.clone(),
            gpu_wrap: self.gpu_wrap.clone(), vcount: self.vcount, tcount: self.tcount }
    }
}
impl Clone for ActorInstance {
    fn clone(&self) -> ActorInstance {
        ActorInstance { geo: self.geo, kind: self.kind,
            x: self.x, y: self.y, z: self.z,
            rx: self.rx, ry: self.ry, rz: self.rz,
            sx: self.sx, sy: self.sy, sz: self.sz,
            alpha: self.alpha }
    }
}
struct MatBind { pub color: [u8; 4], pub texture: u16, pub uv_mtx: Option<[f32; 6]> }
impl Clone for MatBind {
    fn clone(&self) -> MatBind {
        MatBind { color: self.color.clone(), texture: self.texture.clone(), uv_mtx: self.uv_mtx.clone() }
    }
}

pub struct MatState { pub words: [u32; 27usize] }
impl Clone for MatState {
    fn clone(&self) -> MatState { MatState { words: self.words } }
}
impl Copy for MatState {}
pub struct StateVariant { pub words: [u32; 27usize], pub variant: u64, pub ready: u32 }
impl Clone for StateVariant {
    fn clone(&self) -> StateVariant {
        StateVariant { words: self.words.clone(), variant: self.variant.clone(), ready: self.ready.clone() }
    }
}

struct VtxLayout {
    pub components: [u32; 26], pub typ: [u32; 26], pub frac: [u32; 26],
    pub off: [u32; 26], pub stride: [u32; 26],
}
pub struct ColVert { pub x: f32, pub y: f32, pub z: f32 }
impl Clone for ColVert {
    fn clone(&self) -> ColVert {
        ColVert { x: self.x.clone(), y: self.y.clone(), z: self.z.clone() }
    }
}

// flags is the group BGType, group is optional per-triangle mData.
// sound/unk7 come from the two retail per-triangle u8 attribute arrays.
pub struct ColTri { pub a: u16, pub b: u16, pub c: u16, pub flags: u16, pub group: u16, pub sound: u8, pub unk7: u8 }
impl Clone for ColTri {
    fn clone(&self) -> ColTri {
        ColTri { a: self.a.clone(), b: self.b.clone(), c: self.c.clone(), flags: self.flags.clone(), group: self.group.clone(), sound: self.sound.clone(), unk7: self.unk7.clone() }
    }
}

pub struct ColHit { pub y: f32, pub nx: f32, pub ny: f32, pub nz: f32, pub flags: u16, pub group: u16, pub sound: u8, pub unk7: u8 }

pub struct RalNode {
    pub x: f32, pub y: f32, pub z: f32,
    pub pitch: u16,
    pub connections: [u16; 8],
}
impl Clone for RalNode {
    fn clone(&self) -> RalNode {
        RalNode { x: self.x, y: self.y, z: self.z, pitch: self.pitch, connections: self.connections }
    }
}
impl Copy for RalNode {}

pub struct RalGraph {
    pub name: [u8; 32],
    pub name_len: u8,
    pub nodes: Vec<RalNode>,
}
impl Clone for RalGraph {
    fn clone(&self) -> RalGraph {
        RalGraph { name: self.name, name_len: self.name_len, nodes: self.nodes.clone() }
    }
}

pub struct SceneObj {
    pub x: f32, pub y: f32, pub z: f32,
    pub rx: f32, pub ry: f32, pub rz: f32,
    pub sx: f32, pub sy: f32, pub sz: f32,
    pub name: [u8; 32], pub name_len: u8,
    pub type_key: u16, pub type_name_len: u8, pub type_name: [u8; 32],
    pub instance_key: u16, pub instance_name_len: u8, pub instance_name: [u8; 32],
    pub manager_len: u8, pub manager: [u8; 32],
    pub model_len: u8, pub model: [u8; 32],
    pub param_name_len: u8, pub param_name: [u8; 32],
    pub param0: u32, pub param1: u32,
    pub payload_len: u32, pub kind: u8,
    pub actor: u16,
    pub coin_kind: u8,
    pub coin_event: u32,
    pub hidden_coin: u8,
    pub appear_speed: f32,
    pub appear_y_speed: f32,
    pub hide_timer: u32,
    pub shine_event: u32,
    pub hundred_coin: u8,
    // Retail TRedCoinSwitch identity/tail, preserved as scene metadata. The
    // object keeps its original type name and generic kind; nothing is renamed.
    pub red_coin_switch: u8,
    pub red_coin_switch_timer: u32,
    pub red_coin_switch_slot: u16,
}
impl Clone for SceneObj {
    fn clone(&self) -> SceneObj {
        SceneObj { x: self.x.clone(), y: self.y.clone(), z: self.z.clone(), rx: self.rx.clone(), ry: self.ry.clone(), rz: self.rz.clone(), sx: self.sx.clone(), sy: self.sy.clone(), sz: self.sz.clone(), name: self.name.clone(), name_len: self.name_len.clone(), type_key: self.type_key.clone(), type_name_len: self.type_name_len.clone(), type_name: self.type_name.clone(), instance_key: self.instance_key.clone(), instance_name_len: self.instance_name_len.clone(), instance_name: self.instance_name.clone(), manager_len: self.manager_len.clone(), manager: self.manager.clone(), model_len: self.model_len.clone(), model: self.model.clone(), param_name_len: self.param_name_len.clone(), param_name: self.param_name.clone(), param0: self.param0.clone(), param1: self.param1.clone(), payload_len: self.payload_len.clone(), kind: self.kind.clone(), actor: self.actor.clone(), coin_kind: self.coin_kind.clone(), coin_event: self.coin_event.clone(), hidden_coin: self.hidden_coin.clone(), appear_speed: self.appear_speed.clone(), appear_y_speed: self.appear_y_speed.clone(), hide_timer: self.hide_timer.clone(), shine_event: self.shine_event.clone(), hundred_coin: self.hundred_coin.clone(), red_coin_switch: self.red_coin_switch.clone(), red_coin_switch_timer: self.red_coin_switch_timer.clone(), red_coin_switch_slot: self.red_coin_switch_slot.clone() }
    }
}


pub const COIN_KIND_GOLD: u8 = 0u8;
pub const COIN_KIND_RED: u8 = 1u8;
pub const COIN_KIND_BLUE: u8 = 2u8;
// Kukku's tenth-drop loose one-up (mushroom1upR). Retail scene FlowerCoin is a
// TCoin subclass and is parsed as a normal gold coin below.
pub const COIN_KIND_ONEUP: u8 = 3u8;

struct SceneMeta {
    pub type_key: u16,
    pub type_name_len: u8,
    pub type_name: [u8; 32],
    pub instance_key: u16,
    pub instance_name_len: u8,
    pub instance_name: [u8; 32],
    pub manager_len: u8,
    pub manager: [u8; 32],
    pub model_len: u8,
    pub model: [u8; 32],
    pub param_name_len: u8,
    pub param_name: [u8; 32],
    pub param0: u32,
    pub param1: u32,
    pub payload_len: u32,
    pub kind: u8,
    pub coin_kind: u8,
    pub coin_event: u32,
    pub hidden_coin: u8,
    pub appear_speed: f32,
    pub appear_y_speed: f32,
    pub hide_timer: u32,
    pub shine_event: u32,
    pub hundred_coin: u8,
    // TRedCoinSwitch metadata carried from scene.bin into world state.
    pub red_coin_switch: u8,
    pub red_coin_switch_timer: u32,
    pub red_coin_switch_slot: u16,
}

pub struct StageData {
    pub episode: u8,
    pub packed_len: u64,
    pub arc_len: u64,
    pub scene_bin_len: u64,
    pub map_col_len: u64,
    pub tables_bin_len: u64,
    pub map_bmd_len: u64,
    pub sky_bmd_len: u64,
    pub sea_bmd_len: u64,
    pub bmd_count: u64,
    pub col_count: u64,
    pub bin_count: u64,
    pub prm_count: u64,
    pub jpa_count: u64,
    pub bck_count: u64,
    pub map_col_ok: u32,
    pub map_bmd_j3d2: u32,
    pub bmd_sections: u32,
    pub bmd_vtx1: u32,
    pub bmd_shp1: u32,
    pub col_n0: u32,
    pub col_n1: u32,
    pub col_n2: u32,
    pub scene_names: u32,
    pub scene_groups: u32,
    pub vtx_pos_off: u32,
    pub vtx_nrm_off: u32,
    pub col_n3: u32,
}

pub struct PakkunAnmTiming {
    pub loaded: u32,
    pub ends: [i32; 10usize],
    pub cues: [[i32; 4usize]; 10usize],
    pub cue_len: [u8; 10usize],
}

pub struct GessoAnmTiming {
    pub loaded: u32,
    pub ends: [i32; 23usize],
}

const GESSO_BCK_NAMES: [&[u8]; 23usize] = [
    b"gero_run1.bck",
    b"gero_run_loop1.bck",
    b"geso_180turn1.bck",
    b"geso_down1.bck",
    b"geso_fall1.bck",
    b"geso_gero1.bck",
    b"geso_hit1.bck",
    b"geso_land1.bck",
    b"geso_mahi_end1.bck",
    b"geso_mahi_loop1.bck",
    b"geso_mahi_start1.bck",
    b"geso_punch1.bck",
    b"geso_run1.bck",
    b"geso_search1.bck",
    b"geso_stairland1.bck",
    b"geso_surf1.bck",
    b"geso_turn_down1.bck",
    b"geso_turn_gero1.bck",
    b"geso_turn_hit1.bck",
    b"geso_turn_up1.bck",
    b"geso_turn_wait1.bck",
    b"geso_wait1.bck",
    b"stamp_gero_osen1.bck",
];

const PAKKUN_BCK_NAMES: [&[u8]; 10usize] = [
    b"pakun_crush_to_hide.bck",
    b"pakun_damage.bck",
    b"pakun_down.bck",
    b"pakun_hide.bck",
    b"pakun_hit.bck",
    b"pakun_hit_end.bck",
    b"pakun_hit_start.bck",
    b"pakun_set.bck",
    b"pakun_shoot.bck",
    b"pakun_wait.bck",
];

const PAKKUN_BAS_NAMES: [&[u8]; 10usize] = [
    b"pakun_crush_to_hide.bas",
    b"pakun_damage.bas",
    b"pakun_down.bas",
    b"pakun_hide.bas",
    b"",
    b"",
    b"",
    b"pakun_set.bas",
    b"pakun_shoot.bas",
    b"",
];

pub struct StageRuntime {
    pub loaded: u32,
    pub episode: u8,
    pub verts_total: u32,
    sample_count: u32,
    pub min_x: i32, pub max_x: i32,
    pub min_y: i32, pub max_y: i32,
    pub min_z: i32, pub max_z: i32,
    pub spawn_x: i32, pub spawn_y: i32, pub spawn_z: i32,
    pub px: [i16; 1024], pub py: [i16; 1024], pub pz: [i16; 1024],
    pub col_verts: Vec<ColVert>,
    pub col_tris: Vec<ColTri>,
    pub col_loaded: u32,
    pub col_floor_hits: u32,
    pub col_wall_hits: u32,
    pub col_ceil_hits: u32,
    pub col_flags: u32,
    pub col_tri_flagged: u32,
    pub col_groups: u32,
    pub col_ceil_tris: u32,
    pub col_spawn_ceil_y: i32,
    pub col_spawn_ceil_y0: i32,
    pub col_spawn_ceil_y2k: i32,
    pub col_spawn_ceil_any_y: i32,
    pub col_special_hits: u32,
    pub col_bg_normal: u32,
    pub col_bg_water: u32,
    pub col_bg_warp: u32,
    pub col_bg_map_change: u32,
    pub col_bg_phase: u32,
    pub col_bg_hydrophobic: u32,
    pub col_bg_oob: u32,
    pub col_bg_wet: u32,
    pub col_bg_bounce: u32,
    pub col_bg_sand: u32,
    pub col_bg_death: u32,
    pub col_bg_custom: u32,
    pub col_bg_shadow: u32,
    pub col_bg_camera_skip: u32,
    pub col_flag_floor_hits: u32,
    pub col_flag_wall_hits: u32,
    pub scene_coin_pickups: u32,
    pub col_flag_c0: u32,
    pub col_flag_c1: u32,
    pub col_flag_c2: u32,
    pub col_flag_f0: u32,
    pub col_flag_f514: u32,
    pub col_flag_foth: u32,
    pub col_grp_g0: u32,
    pub col_grp_g514: u32,
    pub col_grp_goth: u32,
    pub scene_goal_touch: u32,
    pub col_contact_flag: u32,
    pub col_contact_group: u32,
    pub col_contact_flag2: u32,
    pub col_contact_group2: u32,
    pub col_resp_731: u32,
    pub col_resp_1668_1670: u32,
    pub col_resp_1030_1050: u32,
    pub col_resp_1030_1024: u32,
    pub col_resp_15_36: u32,
    pub col_resp_oth: u32,
    pub col_sample_hits: u32,
    pub scene_enemy_touch: u32,
    pub col_contact_flag3: u32,
    pub col_contact_group3: u32,
    pub col_contact_flag4: u32,
    pub col_contact_group4: u32,
    pub scene_spawn_found: u32,
    pub scene_spawn_x: i32, pub scene_spawn_y: i32, pub scene_spawn_z: i32,
    pub mario_pos_count: u32,
    pub mario_pos_x: [f32; 8],
    pub mario_pos_y: [f32; 8],
    pub mario_pos_z: [f32; 8],
    pub mario_pos_yaw: [f32; 8],
    pub start_after_valid: [u32; 9],
    pub start_after_pitch_ratio: [f32; 9],
    pub start_after_yaw: [f32; 9],
    pub ral_graphs: Vec<RalGraph>,
    pub ral_loaded: u32,
    pub scene_objs: u32,
    pub scene_objects: Vec<SceneObj>,
    pub bmd_verts: Vec<BmdVert>,
    pub bmd_tris: Vec<BmdTri>,
    pub bmd_mat_states: Vec<MatState>,
    pub bmd_state_cache: Vec<StateVariant>,
    pub bmd_vtx_tex: Vec<[f32; 2]>,
    pub bmd_vtx_color: Vec<[u8; 4]>,
    pub bmd_gpu_frames: Vec<Option<crate::bti::Frame>>,
    pub bmd_gpu_texture_ids: Vec<u64>,
    pub bmd_gpu_filter: Vec<u8>,
    pub bmd_gpu_wrap: Vec<(u8, u8)>,
    pub bmd_vcount: u32,
    pub bmd_tcount: u32,
    pub bmd_loaded: u32,
    pub bmd_shp1_off: u32,
    pub bmd_shp1_sz: u32,
    pub bmd_shp_batches: u32,
    pub bmd_shp_pkts: u32,
    pub bmd_mat_count: u32,
    pub bmd_tex_count: u32,
    pub bmd_mat_textured: u32,
    pub bmd_tex_decoded: u32,
    pub bmd_pixel_samples: u32,
    pub bmd_tex_lin_filter: u32,
    pub bmd_tex_trilin_filter: u32,
    pub bmd_tex_mag_linear: u32,
    pub bmd_bilinear_samples: u32,
    pub bmd_nearest_samples: u32,
    pub bmd_dbg0: u32,
    pub bmd_dbg1: u32,
    pub bmd_draw_ok: u32,
    pub bmd_draw_err: u32,
    pub state_prepare_failed: u32,
    pub stage_loaded_rt: u32,
    pub frame_count: u32,
    pub scene_nodes: u32,
    pub scene_groups: u32,
    pub scene_leaves: u32,
    pub scene_xform: u32,
    pub scene_spawn_used: u32,
    pub scene_coin_objs: u32,
    pub scene_hidden_coin_objs: u32,
    pub scene_shine_objs: u32,
    pub scene_shine_event: u32,
    pub scene_hundred_coin_event: u32,
    pub scene_hundred_coin_count: u32,
    // Retail TRedCoinSwitch state. The retail scene graph identifies the actor
    // by type "RedCoinSwitch" and instance "赤コイン用スイッチ"; this port keeps
    // the scene metadata unchanged and records only the bounded runtime slots.
    pub red_coin_switch_count: u32,
    pub red_coin_switch_x: [f32; 8usize],
    pub red_coin_switch_y: [f32; 8usize],
    pub red_coin_switch_z: [f32; 8usize],
    pub red_coin_switch_timer: [u32; 8usize],
    pub red_coin_switch_pressed: [bool; 8usize],
    pub red_coin_switch_hidden: [bool; 8usize],
    pub red_coin_switch_activated: [bool; 8usize],
    pub red_coin_switch_event_id: [u16; 8usize],
    // Retail /scene/map/tables.bin EventTable (TNameRefAryT<TStageEventInfo>).
    // Storage is fixed so the scanner sees no dynamic EventTable state.
    pub event_table_count: u32,
    pub event_table_unk_c: [u32; 32usize],
    pub event_table_strings: [[[u8; 32usize]; 6usize]; 32usize],
    pub event_table_string_lens: [[u8; 6usize]; 32usize],
    pub event_table_trailing: [[u8; 8usize]; 32usize],
    pub event_table_trailing_len: [u8; 32usize],
    pub event_table_table_index: [u16; 32usize],
    pub event_table_event_ids: [u16; 32usize],
    pub event_table_resolved_objects: [u16; 32usize],
    pub scene_enemy_objs: u32,
    pub scene_kukku_objs: u32,
    pub scene_wired: u32,
    pub scene_wired_coin: u32,
    pub scene_wired_enemy: u32,
    pub scene_wired_goal: u32,
    pub actor_geos: Vec<ActorGeometry>,
    pub actor_geo_count: u32,
    pub actor_instances: Vec<ActorInstance>,
    pub actor_inst_count: u32,
    pub actor_loaded: u32,
    pub actor_err: u32,
    pub actor_verts: u32,
    pub actor_tris: u32,
    pub telesa_prm: TelesaParams,
    pub npc_prm: NpcParams,
    pub hamukuri_prm: HamuKuriParams,
    pub kukku_prm: KukkuParams,
    pub gesso_prm: GessoParams,
    pub pakkun_prm: PakkunParams,
    pub stay_pakkun_prm: PakkunParams,
    pub pakkun_anm: PakkunAnmTiming,
    pub gesso_anm: GessoAnmTiming,
    pollution: PollutionRuntime,
    pub script: crate::script_runtime::ScriptRuntime,
}

pub fn empty_pakkun_timing() -> PakkunAnmTiming {
    PakkunAnmTiming {
        loaded: 0u32,
        ends: [0i32; 10usize],
        cues: [[0i32; 4usize]; 10usize],
        cue_len: [0u8; 10usize],
    }
}

pub fn copy_pakkun_timing(src: &PakkunAnmTiming) -> PakkunAnmTiming {
    PakkunAnmTiming {
        loaded: src.loaded,
        ends: src.ends,
        cues: src.cues,
        cue_len: src.cue_len,
    }
}

pub fn empty_gesso_timing() -> GessoAnmTiming {
    GessoAnmTiming {
        loaded: 0u32,
        ends: [0i32; 23usize],
    }
}

pub fn copy_gesso_timing(src: &GessoAnmTiming) -> GessoAnmTiming {
    GessoAnmTiming {
        loaded: src.loaded,
        ends: src.ends,
    }
}

pub fn parse_bck_end(data: &[u8]) -> i32 {
    if data.len() < 0x2cusize { return 0i32; }
    if data[0usize] != b'J' || data[1usize] != b'3' || data[2usize] != b'D' || data[3usize] != b'1'
        || data[4usize] != b'b' || data[5usize] != b'c' || data[6usize] != b'k' || data[7usize] != b'1'
    { return 0i32; }
    if data[0x20usize] != b'A' || data[0x21usize] != b'N' || data[0x22usize] != b'K' || data[0x23usize] != b'1'
    { return 0i32; }
    let value = be16d(data, 0x2au32) as i32;
    if value < 0i32 || value > 4096i32 { return 0i32; }
    value
}

pub fn load_gesso_anm_timing(arc: &[u8]) -> GessoAnmTiming {
    let mut timing = empty_gesso_timing();
    let mut index: usize = 0usize;
    while index < GESSO_BCK_NAMES.len() {
        if let Ok(bck) = crate::rarc::extract_named_anywhere(arc, GESSO_BCK_NAMES[index], 262144usize) {
            timing.ends[index] = parse_bck_end(&bck);
        }
        index += 1usize;
    }
    if timing.ends[11usize] > 0i32 && timing.ends[2usize] > 0i32 && timing.ends[4usize] > 0i32 {
        timing.loaded = 1u32;
    }
    timing
}

pub fn parse_bas_cues(data: &[u8], slots: &mut [i32; 4usize]) -> u8 {
    if data.len() < 0x28usize { return 0u8; }
    let mut at: usize = 0x08usize;
    let mut seen: u8 = 0u8;
    while at + 0x20usize <= data.len() && seen < 4u8 {
        let sound = be32d(data, at as u32);
        let raw = f32::from_bits(be32d(data, (at + 4usize) as u32));
        if sound != 0u32 && raw >= 0.0f32 && raw < 65536.0f32 {
            slots[seen as usize] = (raw + 0.5f32) as i32;
            seen += 1u8;
        }
        at += 0x20usize;
    }
    seen
}

pub fn load_pakkun_anm_timing(arc: &[u8]) -> PakkunAnmTiming {
    let mut timing = empty_pakkun_timing();
    let mut index: usize = 0usize;
    while index < PAKKUN_BCK_NAMES.len() {
        if let Ok(bck) = crate::rarc::extract_named_anywhere(arc, PAKKUN_BCK_NAMES[index], 262144usize) {
            timing.ends[index] = parse_bck_end(&bck);
        }
        if PAKKUN_BAS_NAMES[index].len() > 0usize {
            if let Ok(bas) = crate::rarc::extract_named_anywhere(arc, PAKKUN_BAS_NAMES[index], 262144usize) {
                timing.cue_len[index] = parse_bas_cues(&bas, &mut timing.cues[index]);
            }
        }
        index += 1usize;
    }
    if timing.ends[6usize] > 0i32 || timing.ends[4usize] > 0i32 || timing.ends[5usize] > 0i32 {
        timing.loaded = 1u32;
    }
    timing
}

fn b8d(data: &[u8], i: u32) -> u8 { let j = i as usize; if j >= data.len() { 0 } else { data[j] } }
fn be16d(data: &[u8], i: u32) -> u32 {
    let j = i as usize; if j + 2 > data.len() { return 0; }
    ((data[j] as u32) << 8) | (data[j + 1] as u32)
}
fn be32d(data: &[u8], i: u32) -> u32 {
    let j = i as usize; if j + 4 > data.len() { return 0; }
    ((data[j] as u32) << 24) | ((data[j + 1] as u32) << 16) | ((data[j + 2] as u32) << 8) | (data[j + 3] as u32)
}
fn i16d(data: &[u8], i: u32) -> i32 {
    let v = be16d(data, i);
    if v >= 0x8000 { (v as i32) - 0x10000 } else { v as i32 }
}

pub fn scene_ral_graph_index(rt: &StageRuntime, name: &[u8; 32], len: u8) -> u16 {
    if len == 0u8 { return 0xffffu16; }
    let wanted = len as usize;
    let mut gi: usize = 0usize;
    while gi < rt.ral_graphs.len() {
        let graph = &rt.ral_graphs[gi];
        if graph.name_len as usize == wanted {
            let mut ni: usize = 0usize;
            while ni < wanted {
                if graph.name[ni] != name[ni] { break; }
                ni += 1usize;
            }
            if ni == wanted { return gi as u16; }
        }
        gi += 1usize;
    }
    0xffffu16
}

pub fn scene_ral_node(rt: &StageRuntime, graph: u16, node: u16) -> Option<RalNode> {
    if graph == 0xffffu16 || node == 0xffffu16 { return None; }
    let gi = graph as usize;
    if gi >= rt.ral_graphs.len() { return None; }
    let ni = node as usize;
    if ni >= rt.ral_graphs[gi].nodes.len() { return None; }
    Some(rt.ral_graphs[gi].nodes[ni])
}

pub fn scene_ral_nearest_node(rt: &StageRuntime, graph: u16, x: f32, y: f32, z: f32) -> u16 {
    if graph == 0xffffu16 { return 0xffffu16; }
    let gi = graph as usize;
    if gi >= rt.ral_graphs.len() { return 0xffffu16; }
    let nodes = &rt.ral_graphs[gi].nodes;
    if nodes.len() == 0usize { return 0xffffu16; }
    let mut best: u16 = 0u16;
    let mut best_sq: f32 = 3.4028235e38f32;
    let mut ni: usize = 0usize;
    while ni < nodes.len() {
        let dx = nodes[ni].x - x;
        let dy = nodes[ni].y - y;
        let dz = nodes[ni].z - z;
        let dist = dx * dx + dy * dy + dz * dz;
        if dist < best_sq {
            best_sq = dist;
            best = ni as u16;
        }
        ni += 1usize;
    }
    best
}

pub fn scene_ral_connection_count(rt: &StageRuntime, graph: u16, node: u16) -> usize {
    if graph == 0xffffu16 || node == 0xffffu16 { return 0usize; }
    let gi = graph as usize;
    if gi >= rt.ral_graphs.len() { return 0usize; }
    let ni = node as usize;
    if ni >= rt.ral_graphs[gi].nodes.len() { return 0usize; }
    let mut connection_total = 0usize;
    let mut li: usize = 0usize;
    while li < 8usize {
        let neighbor = rt.ral_graphs[gi].nodes[ni].connections[li];
        if neighbor != 0xffffu16 && (neighbor as usize) < rt.ral_graphs[gi].nodes.len() {
            connection_total += 1usize;
        }
        li += 1usize;
    }
    connection_total
}

pub fn scene_ral_next_node(rt: &StageRuntime, graph: u16, current: u16, previous: u16) -> u16 {
    if graph == 0xffffu16 || current == 0xffffu16 { return 0xffffu16; }
    let gi = graph as usize;
    if gi >= rt.ral_graphs.len() { return 0xffffu16; }
    let nodes = &rt.ral_graphs[gi].nodes;
    let ci = current as usize;
    if ci >= nodes.len() { return 0xffffu16; }
    let mut valid: [u16; 8] = [0xffffu16; 8];
    let mut valid_count: usize = 0usize;
    let mut li: usize = 0usize;
    while li < 8usize {
        let neighbor = nodes[ci].connections[li];
        if neighbor != 0xffffu16 && (neighbor as usize) < nodes.len() {
            valid[valid_count] = neighbor;
            valid_count += 1usize;
        }
        li += 1usize;
    }
    if valid_count == 0usize { return current; }
    if valid_count == 1usize { return valid[0usize]; }
    if valid_count == 2usize && previous != 0xffffu16 {
        if valid[0usize] != previous { return valid[0usize]; }
        return valid[1usize];
    }
    let mut best: u16 = current;
    let mut best_sq: f32 = 3.4028235e38f32;
    let mut vi: usize = 0usize;
    while vi < valid_count {
        let neighbor = valid[vi];
        if neighbor != previous {
            let dx = nodes[neighbor as usize].x - nodes[ci].x;
            let dy = nodes[neighbor as usize].y - nodes[ci].y;
            let dz = nodes[neighbor as usize].z - nodes[ci].z;
            let dist = dx * dx + dy * dy + dz * dz;
            if dist < best_sq {
                best_sq = dist;
                best = neighbor;
            }
        }
        vi += 1usize;
    }
    best
}

fn parse_scene_ral(data: &[u8]) -> Vec<RalGraph> {
    let mut graphs: Vec<RalGraph> = Vec::new();
    if data.len() < 12usize { return graphs; }
    let end = data.len() as u32;
    let mut di: u32 = 0u32;
    while di + 12u32 <= end && di < 65536u32 {
        let node_count = be32d(data, di);
        if node_count == 0u32 { break; }
        let name_off = be32d(data, di + 4u32);
        let nodes_off = be32d(data, di + 8u32);
        let mut name = [0u8; 32];
        let mut ral_name_len: u8 = 0u8;
        let mut ni: u32 = 0u32;
        while ni < 31u32 && name_off + ni < end {
            let byte = b8d(data, name_off + ni);
            if byte == 0u8 { break; }
            name[ni as usize] = byte;
            ral_name_len += 1u8;
            ni += 1u32;
        }
        let mut nodes: Vec<RalNode> = Vec::new();
        let mut ri: u32 = 0u32;
        while ri < node_count && ri < 4096u32 {
            let base = nodes_off + ri * 68u32;
            if base + 68u32 > end { break; }
            let mut connections = [0xffffu16; 8];
            let mut ci: usize = 0usize;
            while ci < 8usize {
                let value = be16d(data, base + 20u32 + ci as u32 * 2u32);
                if value != 0u32 { connections[ci] = value as u16; }
                ci += 1usize;
            }
            { let __push_value = RalNode {
                x: i16d(data, base) as f32,
                y: i16d(data, base + 2u32) as f32,
                z: i16d(data, base + 4u32) as f32,
                pitch: be16d(data, base + 12u32) as u16,
                connections: connections,
            }; let __push_at = nodes.len(); nodes.resize(__push_at + 1usize, __push_value.clone()); nodes[__push_at] = __push_value; };
            ri += 1u32;
        }
        { let __push_value = RalGraph { name: name, name_len: ral_name_len, nodes: nodes }; let __push_at = graphs.len(); graphs.resize(__push_at + 1usize, __push_value.clone()); graphs[__push_at] = __push_value; };
        di += 12u32;
    }
    graphs
}

pub fn bg_base(t: u16) -> u16 { t & 0x1fffu16 }
pub fn bg_is_shadow(t: u16) -> bool { (t & 0x4000u16) != 0u16 }
pub fn bg_is_camera_skip(t: u16) -> bool { (t & 0x8000u16) != 0u16 }

// Exact retail BGType checks from doldecomp MapData.hpp. The property bits
// 0x4000 (shadow) and 0x8000 (camera no-clip) are separate from the base type.
pub fn bg_is_water(t: u16) -> bool {
    let b = bg_base(t);
    b >= 0x0100u16 && b <= 0x0106u16
}
pub fn bg_is_water_surface(t: u16) -> bool { bg_is_water(t) }
pub fn bg_is_warp(t: u16) -> bool { t == 0x0200u16 || t == 0x0201u16 }
pub fn bg_is_map_change(t: u16) -> bool { t == 0x0202u16 || t == 0x0203u16 }
pub fn bg_is_phase(t: u16) -> bool {
    let b = bg_base(t);
    (b >= 0x0400u16 && b < 0x0500u16) || b == 0x0801u16 || bg_is_map_change(t) || (b == 0x0201u16)
}
pub fn bg_is_hydrophobic(t: u16) -> bool { bg_base(t) == 0x0500u16 }
pub fn bg_is_oob(t: u16) -> bool { bg_base(t) == 0x0600u16 }
pub fn bg_is_sand(t: u16) -> bool { bg_base(t) == 0x0701u16 }
pub fn bg_is_death(t: u16) -> bool { t == 0x0800u16 }
pub fn bg_is_wet_ground(t: u16) -> bool { bg_base(t) == 0x0004u16 }
pub fn bg_is_bounce(t: u16) -> bool { bg_base(t) == 0x0007u16 }

fn empty_actor_geometry() -> ActorGeometry {
    ActorGeometry { file: [0u8; 32], file_len: 0u8,
        verts: Vec::new(), tris: Vec::new(), states: Vec::new(),
        gpu_frames: Vec::new(), gpu_filter: Vec::new(), gpu_wrap: Vec::new(),
        vcount: 0u32, tcount: 0u32 }
}
fn empty_actor_instance() -> ActorInstance {
    ActorInstance { geo: 0xffffu16, kind: 0u8,
        x: 0.0f32, y: 0.0f32, z: 0.0f32,
        rx: 0.0f32, ry: 0.0f32, rz: 0.0f32,
        sx: 1.0f32, sy: 1.0f32, sz: 1.0f32,
        alpha: 1.0f32 }
}
impl StageRuntime {
    pub fn pollution_initial(&self) -> u32 {
        self.pollution.initial_degree
    }

    pub fn pollution_runtime(&self) -> &PollutionRuntime {
        &self.pollution
    }

    pub fn set_pollution(&mut self, value: PollutionRuntime) {
        self.pollution = value;
    }
}

fn default_runtime() -> StageRuntime {
    let mut actor_geos: Vec<ActorGeometry> = Vec::new();
    actor_geos.resize(16usize, empty_actor_geometry());
    let mut actor_instances: Vec<ActorInstance> = Vec::new();
    actor_instances.resize(256usize, empty_actor_instance());
    StageRuntime {
        loaded: 0, episode: 0, verts_total: 0, sample_count: 0,
        min_x: 0, max_x: 0, min_y: 0, max_y: 0, min_z: 0, max_z: 0,
        spawn_x: 0, spawn_y: 0, spawn_z: 0,
        px: [0i16; 1024], py: [0i16; 1024], pz: [0i16; 1024],
        col_verts: Vec::new(), col_tris: Vec::new(), col_loaded: 0,
        col_floor_hits: 0, col_wall_hits: 0, col_ceil_hits: 0,
        col_flags: 0, col_tri_flagged: 0, col_groups: 0, col_ceil_tris: 0, col_spawn_ceil_y: -999999, col_spawn_ceil_y0: -999999, col_spawn_ceil_y2k: -999999, col_spawn_ceil_any_y: -999999, col_special_hits: 0, col_bg_normal: 0, col_bg_water: 0, col_bg_warp: 0, col_bg_map_change: 0, col_bg_phase: 0, col_bg_hydrophobic: 0, col_bg_oob: 0, col_bg_wet: 0, col_bg_bounce: 0, col_bg_sand: 0, col_bg_death: 0, col_bg_custom: 0, col_bg_shadow: 0, col_bg_camera_skip: 0, col_flag_floor_hits: 0, col_flag_wall_hits: 0, scene_coin_pickups: 0, col_flag_c0: 0, col_flag_c1: 0, col_flag_c2: 0, col_flag_f0: 0, col_flag_f514: 0, col_flag_foth: 0, col_grp_g0: 0, col_grp_g514: 0, col_grp_goth: 0, scene_goal_touch: 0, col_contact_flag: 0, col_contact_group: 0, col_contact_flag2: 0, col_contact_group2: 0, col_resp_731: 0, col_resp_1668_1670: 0, col_resp_1030_1050: 0, col_resp_1030_1024: 0, col_resp_15_36: 0, col_resp_oth: 0, col_sample_hits: 0, scene_enemy_touch: 0, col_contact_flag3: 0, col_contact_group3: 0, col_contact_flag4: 0, col_contact_group4: 0,
        scene_spawn_found: 0, scene_spawn_x: 0, scene_spawn_y: 0, scene_spawn_z: 0,
        mario_pos_count: 0,
        mario_pos_x: [0.0f32; 8], mario_pos_y: [0.0f32; 8],
        mario_pos_z: [0.0f32; 8], mario_pos_yaw: [0.0f32; 8],
        start_after_valid: [0u32; 9],
        start_after_pitch_ratio: [0.0f32; 9],
        start_after_yaw: [0.0f32; 9],
        ral_graphs: Vec::new(), ral_loaded: 0u32,
        scene_objs: 0,
        scene_objects: Vec::new(),
        bmd_verts: Vec::new(), bmd_tris: Vec::new(), bmd_mat_states: Vec::new(), bmd_state_cache: Vec::new(), bmd_vtx_tex: Vec::new(), bmd_vtx_color: Vec::new(), bmd_gpu_frames: Vec::new(), bmd_gpu_texture_ids: Vec::new(), bmd_gpu_filter: Vec::new(), bmd_gpu_wrap: Vec::new(), bmd_vcount: 0, bmd_tcount: 0, bmd_loaded: 0, bmd_shp1_off: 0, bmd_shp1_sz: 0, bmd_shp_batches: 0, bmd_shp_pkts: 0, bmd_mat_count: 0, bmd_tex_count: 0, bmd_mat_textured: 0, bmd_tex_decoded: 0, bmd_pixel_samples: 0, bmd_tex_lin_filter: 0, bmd_tex_trilin_filter: 0, bmd_tex_mag_linear: 0, bmd_bilinear_samples: 0, bmd_nearest_samples: 0, bmd_dbg0: 0, bmd_dbg1: 0, bmd_draw_ok: 0, bmd_draw_err: 0, state_prepare_failed: 0, stage_loaded_rt: 0, frame_count: 0, scene_nodes: 0, scene_groups: 0, scene_leaves: 0, scene_xform: 0, scene_spawn_used: 0, scene_coin_objs: 0, scene_hidden_coin_objs: 0, scene_shine_objs: 0, scene_shine_event: 0xffffu32, scene_hundred_coin_event: 0xffffu32, scene_hundred_coin_count: 0,
        red_coin_switch_count: 0u32,
        red_coin_switch_x: [0.0f32; 8usize],
        red_coin_switch_y: [0.0f32; 8usize],
        red_coin_switch_z: [0.0f32; 8usize],
        red_coin_switch_timer: [0u32; 8usize],
        red_coin_switch_pressed: [false; 8usize],
        red_coin_switch_hidden: [false; 8usize],
        red_coin_switch_activated: [false; 8usize],
        red_coin_switch_event_id: [0xffffu16; 8usize],
        event_table_count: 0u32,
        event_table_unk_c: [0u32; 32usize],
        event_table_strings: [[[0u8; 32usize]; 6usize]; 32usize],
        event_table_string_lens: [[0u8; 6usize]; 32usize],
        event_table_trailing: [[0u8; 8usize]; 32usize],
        event_table_trailing_len: [0u8; 32usize],
        event_table_table_index: [0xffffu16; 32usize],
        event_table_event_ids: [0xffffu16; 32usize],
        event_table_resolved_objects: [0xffffu16; 32usize],
        scene_enemy_objs: 0, scene_kukku_objs: 0, scene_wired: 0, scene_wired_coin: 0, scene_wired_enemy: 0, scene_wired_goal: 0,
        actor_geos: actor_geos, actor_geo_count: 0u32,
        actor_instances: actor_instances, actor_inst_count: 0u32,
        actor_loaded: 0u32, actor_err: 0u32, actor_verts: 0u32, actor_tris: 0u32,
        telesa_prm: crate::prm::telesa_defaults(),
        npc_prm: crate::prm::npc_defaults(),
        hamukuri_prm: crate::prm::hamukuri_defaults(),
        kukku_prm: crate::prm::kukku_defaults(),
        gesso_prm: crate::prm::gesso_defaults(),
        pakkun_prm: crate::prm::pakkun_defaults(),
        stay_pakkun_prm: crate::prm::pakkun_defaults(),
        pakkun_anm: empty_pakkun_timing(),
        gesso_anm: empty_gesso_timing(),
        pollution: crate::pollution::empty(),
        script: crate::script_runtime::ScriptRuntime::empty(),
    }
}


fn modoki_asset_name(index: u32) -> &'static [u8] {
    if index == 1u32 { return b"coin.bmd"; }
    if index == 2u32 { return b"coin_red.bmd"; }
    if index == 3u32 { return b"coin_blue.bmd"; }
    if index == 4u32 { return b"fruitbanana.bmd"; }
    if index == 5u32 { return b"fruitcoconut.bmd"; }
    if index == 6u32 { return b"fruitdurian.bmd"; }
    if index == 7u32 { return b"fruitpapaya.bmd"; }
    if index == 8u32 { return b"fruitpine.bmd"; }
    if index == 9u32 { return b"mushroom1up.bmd"; }
    b"modoki.bmd"
}
fn actor_asset_name(object: &crate::stage::SceneObj) -> Option<&'static [u8]> {
    let name = &object.name[0..object.name_len as usize];
    if scene_eq(name, b"MarioModokiTelesa") { return Some(modoki_asset_name(object.param1)); }
    if scene_eq(name, b"Coin") { return Some(b"coin.bmd"); }
    if scene_eq(name, b"CoinRed") { return Some(b"coin_red.bmd"); }
    if scene_eq(name, b"CoinBlue") { return Some(b"coin_blue.bmd"); }
    if scene_eq(name, b"FlowerCoin") { return Some(b"coin.bmd"); }
    if scene_eq(name, b"joint_coin") { return Some(b"coin.bmd"); }
    if scene_eq(name, b"Shine") { return Some(b"shine.bmd"); }
    if scene_eq(name, b"Football") { return Some(b"soccerball.bmd"); }
    if scene_eq(name, b"football") { return Some(b"soccerball.bmd"); }
    if scene_eq(name, b"StayPakkun") { return Some(b"pakun.bmd"); }
    if scene_eq(name, b"Pakkun") { return Some(b"pakun.bmd"); }
    if scene_eq(name, b"Telesa") { return Some(b"telesa.bmd"); }
    if scene_eq(name, b"SeeTelesa") { return Some(b"telesa.bmd"); }
    if scene_eq(name, b"LoopTelesa") { return Some(b"telesa.bmd"); }
    if scene_eq(name, b"BoxTelesa") { return Some(b"telesa.bmd"); }
    if scene_eq(name, b"NPCMonteMB") { return Some(b"momb_model.bmd"); }
    if scene_eq(name, b"NPCMonteMC") { return Some(b"momc_model.bmd"); }
    if scene_eq(name, b"Door") { return Some(b"doorhotel.bmd"); }
    None
}
fn actor_geometry_slot(rt: &StageRuntime, file: &[u8]) -> u16 {
    let mut gi: usize = 0usize;
    while gi < rt.actor_geo_count as usize {
        let entry = &rt.actor_geos[gi];
        let name = &entry.file[0..entry.file_len as usize];
        if scene_eq(name, file) { return gi as u16; }
        gi += 1usize;
    }
    0xffffu16
}
fn load_actor_geo(rt: &mut StageRuntime, arc: &[u8], file: &[u8]) -> u16 {
    let existing = actor_geometry_slot(rt, file);
    if existing != 0xffffu16 { return existing; }
    if rt.actor_geo_count >= 16u32 { return 0xffffu16; }
    let data = match crate::rarc::extract_named_anywhere(arc, file, 4194304usize) {
        Ok(v) => v,
        Err(_) => return 0xffffu16,
    };
    let parsed = load_bmd_data(&data);
    if parsed.bmd_loaded == 0u32 || parsed.bmd_tcount == 0u32 { return 0xffffu16; }
    let slot = rt.actor_geo_count as usize;
    let mut fi: usize = 0usize;
    while fi < file.len() && fi < 31usize {
        rt.actor_geos[slot].file[fi] = file[fi];
        fi += 1usize;
    }
    rt.actor_geos[slot].file_len = fi as u8;
    rt.actor_geos[slot].verts = parsed.bmd_verts;
    rt.actor_geos[slot].tris = parsed.bmd_tris;
    rt.actor_geos[slot].states = parsed.bmd_mat_states;
    rt.actor_geos[slot].gpu_frames = parsed.bmd_gpu_frames;
    rt.actor_geos[slot].gpu_filter = parsed.bmd_gpu_filter;
    rt.actor_geos[slot].gpu_wrap = parsed.bmd_gpu_wrap;
    rt.actor_geos[slot].vcount = parsed.bmd_vcount;
    rt.actor_geos[slot].tcount = parsed.bmd_tcount;
    rt.actor_geo_count = rt.actor_geo_count.saturating_add(1u32);
    slot as u16
}

pub fn stage_actor_geo_slot(rt: &crate::stage::StageRuntime, file: &[u8]) -> u16 {
    actor_geometry_slot(rt, file)
}

pub fn stage_actor_asset(object: &crate::stage::SceneObj) -> Option<&'static [u8]> {
    actor_asset_name(object)
}

fn load_actor_models(arc: &[u8], rt: &mut StageRuntime) {
    let mut oi: usize = 0usize;
    while oi < rt.scene_objects.len() && rt.actor_inst_count < 256u32 {
        let file = {
            let object = &rt.scene_objects[oi];
            actor_asset_name(object)
        };
        match file {
            None => { oi += 1usize; continue; },
            Some(value) => {
                let gi = load_actor_geo(rt, arc, value);
                if gi == 0xffffu16 {
                    rt.actor_err = 1u32.saturating_add(oi as u32);
                    oi += 1usize;
                    continue;
                }
                let (kx, ky, kz, krx, kry, krz, ksx, ksy, ksz, kk) = {
                    let object = &rt.scene_objects[oi];
                    (object.x, object.y, object.z, object.rx, object.ry, object.rz,
                     object.sx, object.sy, object.sz, object.kind)
                };
                let actor_slot = rt.actor_inst_count as u16;
                let instance = &mut rt.actor_instances[actor_slot as usize];
                instance.geo = gi;
                instance.kind = kk;
                instance.x = kx; instance.y = ky; instance.z = kz;
                instance.rx = krx; instance.ry = kry; instance.rz = krz;
                instance.sx = ksx; instance.sy = ksy; instance.sz = ksz;
                instance.alpha = 1.0f32;
                rt.actor_inst_count = rt.actor_inst_count.saturating_add(1u32);
                rt.scene_objects[oi].actor = actor_slot;
                rt.actor_verts = rt.actor_verts.saturating_add(rt.actor_geos[gi as usize].vcount);
                rt.actor_tris = rt.actor_tris.saturating_add(rt.actor_geos[gi as usize].tcount);
            },
        }
        oi += 1usize;
    }
    let mut mi: usize = 0usize;
    let mut has_modoki = false;
    while mi < rt.scene_objects.len() {
        let object = &rt.scene_objects[mi];
        let name = &object.name[0..object.name_len as usize];
        if scene_eq(name, b"MarioModokiTelesa") { has_modoki = true; }
        mi += 1usize;
    }
    if has_modoki && load_actor_geo(rt, arc, b"modoki.bmd") == 0xffffu16 {
        rt.actor_err = 3000u32;
    }
    rt.actor_loaded = 1u32;
}

fn stage_needs_telesa_prm(rt: &StageRuntime) -> bool {
    let mut index: usize = 0usize;
    while index < rt.scene_objects.len() {
        let object = &rt.scene_objects[index];
        if object.kind == 5u8 {
            let name = &object.name[0..object.name_len as usize];
            if scene_is_telesa(name) { return true; }
        }
        index += 1usize;
    }
    false
}

fn stage_needs_kukku_prm(rt: &StageRuntime) -> bool {
    let mut index: usize = 0usize;
    while index < rt.scene_objects.len() {
        let object = &rt.scene_objects[index];
        if object.kind == 5u8 && crate::stage::scene_enemy_type(
            &object.name[0..object.name_len as usize]) == 9u8
        {
            return true;
        }
        index += 1usize;
    }
    false
}

fn stage_needs_hamukuri_prm(rt: &StageRuntime) -> bool {
    let mut index: usize = 0usize;
    while index < rt.scene_objects.len() {
        let object = &rt.scene_objects[index];
        if object.kind == 5u8 && scene_enemy_type(
            &object.name[0..object.name_len as usize]) == 10u8
        {
            return true;
        }
        index += 1usize;
    }
    false
}

fn stage_needs_gesso_prm(rt: &StageRuntime) -> bool {
    let mut index: usize = 0usize;
    while index < rt.scene_objects.len() {
        let object = &rt.scene_objects[index];
        if object.kind == 5u8 && crate::stage::scene_enemy_type(
            &object.name[0..object.name_len as usize]) == 11u8
        {
            return true;
        }
        index += 1usize;
    }
    false
}

fn stage_needs_pakkun_prm(rt: &StageRuntime) -> bool {
    let mut index: usize = 0usize;
    while index < rt.scene_objects.len() {
        let object = &rt.scene_objects[index];
        if object.kind == 5u8 && crate::stage::scene_enemy_type(
            &object.name[0..object.name_len as usize]) == 12u8
        {
            return true;
        }
        index += 1usize;
    }
    false
}

fn stage_needs_npc_prm(rt: &StageRuntime) -> bool {
    let mut index: usize = 0usize;
    while index < rt.scene_objects.len() {
        let object = &rt.scene_objects[index];
        if object.kind == 5u8 {
            let name = &object.name[0..object.name_len as usize];
            let kind = scene_enemy_type(name);
            if kind == 5u8 || kind == 6u8 || kind == 7u8 { return true; }
        }
        index += 1usize;
    }
    false
}

pub fn load_stage_runtime(image: &mut crate::image::Image, table: &crate::fst::Fst, stage: u32, scenario: u32) -> std::result::Result<StageRuntime, i32> {
    let mut rt = default_runtime();
    rt.episode = scenario as u8;
    let arc = match crate::assets::load_stage_arc(image, table, stage, scenario) { Ok(v) => v, Err(_) => return Ok(rt) };
    if let Some(bf) = crate::rarc::find(&arc, b"map", b"map.bmd") {
        let bd = &arc[bf.offset..bf.offset + bf.length];
        load_bmd(bd, &mut rt);
    }
    if let Some(cf) = crate::rarc::find(&arc, b"map", b"map.col") {
        let cd = &arc[cf.offset..cf.offset + cf.length];
        load_col(cd, &mut rt);
    }
    if let Some(ymf) = crate::rarc::find(&arc, b"map", b"ymap.ymp") {
        let yd = &arc[ymf.offset..ymf.offset + ymf.length];
        let normal_names: [&[u8]; 12usize] = [
            b"pollution00.bmp", b"pollution01.bmp", b"pollution02.bmp",
            b"pollution03.bmp", b"pollution04.bmp", b"pollution05.bmp",
            b"pollution06.bmp", b"pollution07.bmp", b"pollution08.bmp",
            b"pollution09.bmp", b"pollution10.bmp", b"pollution11.bmp",
        ];
        let mare_names: [&[u8]; 9usize] = [
            b"pollution00.bmp", b"pollution01.bmp", b"pollution02.bmp",
            b"pollution03.bmp", b"pollution04.bmp", b"pollution05.bmp",
            b"pollution06.bmp", b"pollutionA.bmp", b"pollutionB.bmp",
        ];
        let names: &[&[u8]] = if stage == 9u32 && scenario != 7u32 {
            &mare_names
        } else {
            &normal_names
        };
        let mut bmps: [&[u8]; crate::pollution::POLLUTION_LAYER_CAP] =
            [&[]; crate::pollution::POLLUTION_LAYER_CAP];
        let mut found = false;
        let mut bmp_index = 0usize;
        while bmp_index < names.len() && bmp_index < bmps.len() {
            if let Some(value) = crate::rarc::find(&arc, b"pollution", names[bmp_index]) {
                bmps[bmp_index] = &arc[value.offset..value.offset + value.length];
                found = true;
            }
            bmp_index += 1usize;
        }
        if found {
            rt.pollution = crate::pollution::parse_with_bmps(yd, &bmps, stage, scenario);
        }
    }
    rt.scene_coin_objs=0; rt.scene_hidden_coin_objs=0; rt.scene_shine_objs=0; rt.scene_hundred_coin_event=0xffffu32; rt.scene_hundred_coin_count=0; rt.scene_enemy_objs=0; rt.scene_kukku_objs=0;
    reset_red_coin_switch_slots(&mut rt);
    if let Some(sf) = crate::rarc::find(&arc, b"map", b"scene.bin") {
        let sd = &arc[sf.offset..sf.offset + sf.length];
        load_scene(sd, &mut rt);
    }
    if let Some(tf) = crate::rarc::find(&arc, b"map", b"tables.bin") {
        let td = &arc[tf.offset..tf.offset + tf.length];
        load_tables(td, &mut rt);
        resolve_event_table(&mut rt);
    }
    if let Some(rf) = crate::rarc::find(&arc, b"map", b"scene.ral") {
        let rd = &arc[rf.offset..rf.offset + rf.length];
        rt.ral_graphs = parse_scene_ral(rd);
        if rt.ral_graphs.len() > 0usize { rt.ral_loaded = 1u32; }
    }
    load_actor_models(&arc, &mut rt);
    if stage_needs_telesa_prm(&rt) {
        if let Ok(prm_data) = crate::assets::load_telesa_prm(image, table, Some(&arc)) {
            rt.telesa_prm = crate::prm::telesa_params(&prm_data);
        }
    }
    if stage_needs_npc_prm(&rt) {
        if let Ok(params) = crate::assets::load_npc_params(image, table, Some(&arc)) {
            rt.npc_prm = params;
        }
    }
    if stage_needs_kukku_prm(&rt) {
        if let Ok(prm_data) = crate::assets::load_kukku_prm(image, table, Some(&arc)) {
            rt.kukku_prm = crate::prm::kukku_params(&prm_data);
        }
    }
    if stage_needs_hamukuri_prm(&rt) {
        if let Ok(prm_data) = crate::assets::load_hamukuri_prm(image, table, Some(&arc)) {
            rt.hamukuri_prm = crate::prm::hamukuri_params(&prm_data);
        }
    }
    if stage_needs_gesso_prm(&rt) {
        rt.gesso_anm = load_gesso_anm_timing(&arc);
        if let Ok(prm_data) = crate::assets::load_gesso_prm(image, table, Some(&arc)) {
            rt.gesso_prm = crate::prm::gesso_params(&prm_data);
        }
    }
    if stage_needs_pakkun_prm(&rt) {
        rt.pakkun_anm = load_pakkun_anm_timing(&arc);
        if let Ok(prm_data) = crate::assets::load_pakkun_prm(image, table, Some(&arc)) {
            rt.pakkun_prm = crate::prm::pakkun_params(&prm_data);
        }
        if let Ok(prm_data) = crate::assets::load_stay_pakkun_prm(image, table, Some(&arc)) {
            rt.stay_pakkun_prm = crate::prm::pakkun_params(&prm_data);
        }
    }
    let mut scripts = crate::script_runtime::ScriptRuntime::from_archives(image, table, &arc);
    scripts.set_registry(crate::name_registry::name_registry_from_stage(&rt));
    rt.script = scripts;
    rt.loaded = 1u32;
    Ok(rt)
}






pub fn load_runtime(image: &mut crate::image::Image, table: &crate::fst::Fst, stage: u32, scenario: u32) -> std::result::Result<StageRuntime, i32> {
    load_stage_runtime(image, table, stage, scenario)
}

pub fn load_bmd_data(data: &[u8]) -> StageRuntime {
    let mut rt = default_runtime();
    load_bmd(data, &mut rt);
    rt
}
fn col_bary(x:f32,z:f32,a:&ColVert,b:&ColVert,c:&ColVert)->Option<(f32,f32)>{
    let v0x=c.x-a.x; let v0z=c.z-a.z; let v1x=b.x-a.x; let v1z=b.z-a.z; let v2x=x-a.x; let v2z=z-a.z;
    let dot00=v0x*v0x+v0z*v0z; let dot01=v0x*v1x+v0z*v1z; let dot02=v0x*v2x+v0z*v2z;
    let dot11=v1x*v1x+v1z*v1z; let dot12=v1x*v2x+v1z*v2z;
    let denom=dot00*dot11-dot01*dot01;
    if denom.abs()<=0.00001 { return None; }
    let inv=1.0/denom; let u=(dot11*dot02-dot01*dot12)*inv; let v=(dot00*dot12-dot01*dot02)*inv;
    if u>= -0.02 && v>= -0.02 && (u+v)<=1.02 { Some((u,v)) } else { None }
}

pub fn col_floor_hit(rt: &mut StageRuntime, x: f32, y: f32, z: f32) -> Option<ColHit> {
    if rt.col_loaded == 0 { return None; }
    let mut best: Option<ColHit> = None;
    let mut i: usize = 0;
    let tn = rt.col_tris.len();
    while i < tn {
        let t = &rt.col_tris[i];
        let ai=t.a as usize; let bi=t.b as usize; let ci=t.c as usize;
        let skip_phase = bg_is_phase(t.flags);
        if !skip_phase && ai<rt.col_verts.len() && bi<rt.col_verts.len() && ci<rt.col_verts.len() {
            let a=&rt.col_verts[ai]; let b=&rt.col_verts[bi]; let c=&rt.col_verts[ci];
            if let Some((u,v)) = col_bary(x,z,a,b,c) {
                let hy=a.y+u*(c.y-a.y)+v*(b.y-a.y);
                if hy <= y + 80.0 {
                    let ux=b.x-a.x; let uy=b.y-a.y; let uz=b.z-a.z;
                    let vx=c.x-a.x; let vy=c.y-a.y; let vz=c.z-a.z;
                    let mut nx=uy*vz-uz*vy; let mut ny=uz*vx-ux*vz; let mut nz=ux*vy-uy*vx;
                    let nl=(nx*nx+ny*ny+nz*nz).sqrt();
                    if nl>0.00001 { nx/=nl; ny/=nl; nz/=nl; }
                    if ny < 0.0 { nx=-nx; ny=-ny; nz=-nz; }
                    if ny > 0.2 {
                        let better = match &best { Some(bh)=> hy>bh.y, None=>true };
                        if better { best=Some(ColHit{y:hy,nx,ny,nz,flags:t.flags,group:t.group,sound:t.sound,unk7:t.unk7}); }
                    }
                }
            }
        }
        i+=1;
    }
    if best.is_some() { rt.col_floor_hits = rt.col_floor_hits.saturating_add(1); }
    best
}

pub fn col_ceil_hit(rt: &mut StageRuntime, x: f32, y: f32, z: f32) -> Option<ColHit> {
    if rt.col_loaded == 0 { return None; }
    let mut best: Option<ColHit> = None;
    let mut i: usize = 0;
    let tn = rt.col_tris.len();
    while i < tn {
        let t = &rt.col_tris[i];
        let ai=t.a as usize; let bi=t.b as usize; let ci=t.c as usize;
        let skip_phase = bg_is_phase(t.flags);
        if !skip_phase && ai<rt.col_verts.len() && bi<rt.col_verts.len() && ci<rt.col_verts.len() {
            let a=&rt.col_verts[ai]; let b=&rt.col_verts[bi]; let c=&rt.col_verts[ci];
            if let Some((u,v)) = col_bary(x,z,a,b,c) {
                let hy=a.y+u*(c.y-a.y)+v*(b.y-a.y);
                if hy >= y - 40.0 {
                    let ux=b.x-a.x; let uy=b.y-a.y; let uz=b.z-a.z;
                    let vx=c.x-a.x; let vy=c.y-a.y; let vz=c.z-a.z;
                    let mut nx=uy*vz-uz*vy; let mut ny=uz*vx-ux*vz; let mut nz=ux*vy-uy*vx;
                    let nl=(nx*nx+ny*ny+nz*nz).sqrt();
                    if nl>0.00001 { nx/=nl; ny/=nl; nz/=nl; }
                    if ny < -0.2 {
                        let better = match &best { Some(bh)=> hy<bh.y, None=>true };
                        if better { best=Some(ColHit{y:hy,nx,ny,nz,flags:t.flags,group:t.group,sound:t.sound,unk7:t.unk7}); }
                    }
                }
            }
        }
        i+=1;
    }
    if best.is_some() { rt.col_ceil_hits = rt.col_ceil_hits.saturating_add(1); }
    best
}

pub fn col_ceil_probe(rt: &StageRuntime, x: f32, y: f32, z: f32) -> Option<ColHit> {
    if rt.col_loaded == 0 { return None; }
    let mut best: Option<ColHit> = None;
    let mut i: usize = 0;
    let tn = rt.col_tris.len();
    while i < tn {
        let t = &rt.col_tris[i];
        let ai=t.a as usize; let bi=t.b as usize; let ci=t.c as usize;
        let skip_phase = bg_is_phase(t.flags);
        if !skip_phase && ai<rt.col_verts.len() && bi<rt.col_verts.len() && ci<rt.col_verts.len() {
            let a=&rt.col_verts[ai]; let b=&rt.col_verts[bi]; let c=&rt.col_verts[ci];
            if let Some((u,v)) = col_bary(x,z,a,b,c) {
                let hy=a.y+u*(c.y-a.y)+v*(b.y-a.y);
                let ux=b.x-a.x; let uy=b.y-a.y; let uz=b.z-a.z;
                let vx=c.x-a.x; let vy=c.y-a.y; let vz=c.z-a.z;
                let mut nx=uy*vz-uz*vy; let mut ny=uz*vx-ux*vz; let mut nz=ux*vy-uy*vx;
                let nl=(nx*nx+ny*ny+nz*nz).sqrt();
                if nl>0.00001 { nx/=nl; ny/=nl; nz/=nl; }
                if ny < -0.2 && hy >= y {
                    let better = match &best { Some(bh)=> hy<bh.y, None=>true };
                    if better { best=Some(ColHit{y:hy,nx,ny,nz,flags:t.flags,group:t.group,sound:t.sound,unk7:t.unk7}); }
                }
            }
        }
        i+=1;
    }
    best
}

pub fn col_ceil_probe_any(rt: &StageRuntime, x: f32, z: f32) -> Option<ColHit> {
    if rt.col_loaded == 0 { return None; }
    let mut best: Option<ColHit> = None;
    let mut i: usize = 0;
    let tn = rt.col_tris.len();
    while i < tn {
        let t = &rt.col_tris[i];
        let ai=t.a as usize; let bi=t.b as usize; let ci=t.c as usize;
        let skip_phase = bg_is_phase(t.flags);
        if !skip_phase && ai<rt.col_verts.len() && bi<rt.col_verts.len() && ci<rt.col_verts.len() {
            let a=&rt.col_verts[ai]; let b=&rt.col_verts[bi]; let c=&rt.col_verts[ci];
            if let Some((u,v)) = col_bary(x,z,a,b,c) {
                let hy=a.y+u*(c.y-a.y)+v*(b.y-a.y);
                let ux=b.x-a.x; let uy=b.y-a.y; let uz=b.z-a.z;
                let vx=c.x-a.x; let vy=c.y-a.y; let vz=c.z-a.z;
                let mut nx=uy*vz-uz*vy; let mut ny=uz*vx-ux*vz; let mut nz=ux*vy-uy*vx;
                let nl=(nx*nx+ny*ny+nz*nz).sqrt();
                if nl>0.00001 { nx/=nl; ny/=nl; nz/=nl; }
                if ny < -0.2 {
                    let better = match &best { Some(bh)=> hy<bh.y, None=>true };
                    if better { best=Some(ColHit{y:hy,nx,ny,nz,flags:t.flags,group:t.group,sound:t.sound,unk7:t.unk7}); }
                }
            }
        }
        i+=1;
    }
    best
}

pub fn col_resolve_wall(rt: &mut StageRuntime, x: f32, z: f32, r: f32) -> (f32, f32, bool) {
    if rt.col_loaded == 0 { return (x,z,false); }
    let mut ox=x; let mut oz=z; let mut hit=false;
    let mut i: usize = 0;
    let tn = rt.col_tris.len();
    while i < tn {
        let t = &rt.col_tris[i];
        let ai=t.a as usize; let bi=t.b as usize; let ci=t.c as usize;
        let skip_phase = bg_is_phase(t.flags);
        if !skip_phase && ai<rt.col_verts.len() && bi<rt.col_verts.len() && ci<rt.col_verts.len() {
            let a=&rt.col_verts[ai]; let b=&rt.col_verts[bi]; let c=&rt.col_verts[ci];
            let ux=b.x-a.x; let uy=b.y-a.y; let uz=b.z-a.z;
            let vx=c.x-a.x; let vy=c.y-a.y; let vz=c.z-a.z;
            let mut nx=uy*vz-uz*vy; let mut ny=uz*vx-ux*vz; let mut nz=ux*vy-uy*vx;
            let nl=(nx*nx+ny*ny+nz*nz).sqrt();
            if nl>0.00001 { nx/=nl; ny/=nl; nz/=nl; }
            if ny.abs() <= 0.5 {
                let cx3=(a.x+b.x+c.x)/3.0; let cz3=(a.z+b.z+c.z)/3.0;
                let dx2=ox-cx3; let dz2=oz-cz3;
                let d = dx2*nx + dz2*nz;
                if d.abs() < r {
                    let push = if d >= 0.0 { r-d } else { -r-d };
                    ox += nx*push; oz += nz*push; hit=true;
                }
            }
        }
        i+=1;
    }
    if hit { rt.col_wall_hits = rt.col_wall_hits.saturating_add(1); }
    (ox,oz,hit)
}

pub fn col_floor_y(rt: &StageRuntime, x: f32, z: f32) -> Option<f32> {
    if rt.col_loaded == 0 { return None; }
    let mut best: Option<f32> = None;
    let mut i: usize = 0;
    let tn = rt.col_tris.len();
    while i < tn {
        let t = &rt.col_tris[i];
        let ai=t.a as usize; let bi=t.b as usize; let ci=t.c as usize;
        let skip_phase = bg_is_phase(t.flags);
        if !skip_phase && ai<rt.col_verts.len() && bi<rt.col_verts.len() && ci<rt.col_verts.len() {
            let a=&rt.col_verts[ai]; let b=&rt.col_verts[bi]; let c=&rt.col_verts[ci];
            if let Some((u,v)) = col_bary(x,z,a,b,c) {
                let hy=a.y+u*(c.y-a.y)+v*(b.y-a.y);
                let ux=b.x-a.x; let uy=b.y-a.y; let uz=b.z-a.z;
                let vx=c.x-a.x; let vy=c.y-a.y; let vz=c.z-a.z;
                let ny=(uz*vx-ux*vz);
                let nx=uy*vz-uz*vy; let nz=ux*vy-uy*vx;
                let nl=(nx*nx+ny*ny+nz*nz).sqrt();
                let nny = if nl>0.00001 { ny/nl } else { ny };
                if nny.abs() > 0.2 {
                    match best { Some(by)=>{ if hy>by { best=Some(hy); } }, None=>{ best=Some(hy); } }
                }
            }
        }
        i+=1;
    }
    best
}

pub fn load_stage(image: &mut crate::image::Image, table: &crate::fst::Fst, stage: u32, scenario: u32) -> std::result::Result<StageData, i32> {
    let mut d = StageData { episode: scenario as u8, packed_len: 0, arc_len: 0, scene_bin_len: 0, map_col_len: 0, tables_bin_len: 0, map_bmd_len: 0, sky_bmd_len: 0, sea_bmd_len: 0, bmd_count: 0, col_count: 0, bin_count: 0, prm_count: 0, jpa_count: 0, bck_count: 0, map_col_ok: 0, map_bmd_j3d2: 0, bmd_sections: 0, bmd_vtx1: 0, bmd_shp1: 0, col_n0: 0, col_n1: 0, col_n2: 0, scene_names: 0, scene_groups: 0, vtx_pos_off: 0, vtx_nrm_off: 0, col_n3: 0 };
    let arc = match crate::assets::load_stage_arc(image, table, stage, scenario) { Ok(v) => v, Err(_) => return Ok(d) };
    d.arc_len = arc.len() as u64;
    d.bmd_count = crate::rarc::count_files_with_suffix(&arc, b".bmd") as u64;
    d.col_count = crate::rarc::count_files_with_suffix(&arc, b".col") as u64;
    d.bin_count = crate::rarc::count_files_with_suffix(&arc, b".bin") as u64;
    d.prm_count = crate::rarc::count_files_with_suffix(&arc, b".prm") as u64;
    d.jpa_count = crate::rarc::count_files_with_suffix(&arc, b".jpa") as u64;
    d.bck_count = crate::rarc::count_files_with_suffix(&arc, b".bck") as u64;
    if let Some(bf) = crate::rarc::find(&arc, b"map", b"map.bmd") { d.map_bmd_len = bf.length as u64; let bd=&arc[bf.offset..bf.offset+bf.length]; if bd.len()>=4 && bd[0]==b'J'&&bd[1]==b'3'&&bd[2]==b'D'&&bd[3]==b'2'{ d.map_bmd_j3d2=1; d.bmd_sections=be32d(bd,0x0c); } }
    if let Some(bf) = crate::rarc::find(&arc, b"map", b"map.col") { d.map_col_len = bf.length as u64; d.map_col_ok=1; }
    if let Some(bf) = crate::rarc::find(&arc, b"map", b"scene.bin") { d.scene_bin_len = bf.length as u64; }
    if let Some(bf) = crate::rarc::find(&arc, b"map", b"tables.bin") { d.tables_bin_len = bf.length as u64; }
    if let Some(bf) = crate::rarc::find(&arc, b"map", b"sky.bmd") { d.sky_bmd_len = bf.length as u64; }
    if let Some(bf) = crate::rarc::find(&arc, b"map", b"sea.bmd") { d.sea_bmd_len = bf.length as u64; }
    Ok(d)
}


fn load_bmd(data: &[u8], rt: &mut StageRuntime) {
    let len = data.len() as u32;
    if len < 0x20u32 { return; }
    if b8d(data,0u32)!=b'J' || b8d(data,1u32)!=b'3' || b8d(data,2u32)!=b'D' || b8d(data,3u32)!=b'2' { return; }
    rt.bmd_loaded = 1u32;
    rt.bmd_mat_states.clear();
    rt.bmd_state_cache.clear();
    rt.state_prepare_failed = 0u32;
    let nsec = be32d(data, 0x0cu32);
    let mut off: u32 = 0x20u32;
    let mut vtx1: u32 = 0u32; let mut vtx1s: u32 = 0u32;
    let mut shp1: u32 = 0u32; let mut shp1s: u32 = 0u32;
    let mut mat3: u32 = 0u32; let mut mat3s: u32 = 0u32;
    let mut tex1: u32 = 0u32; let mut tex1s: u32 = 0u32;
    let mut inf1: u32 = 0u32; let mut inf1s: u32 = 0u32;
    let mut layout = default_vtx_layout();
    let mut i: u32 = 0u32;
    while i < nsec && off + 8u32 <= len {
        let sz = be32d(data, off + 4u32);
        let t0 = b8d(data, off); let t1 = b8d(data, off + 1u32);
        let t2 = b8d(data, off + 2u32); let t3 = b8d(data, off + 3u32);
        if t0 == b'V' && t1 == b'T' && t2 == b'X' && t3 == b'1' { vtx1 = off; vtx1s = sz; }
        if t0 == b'S' && t1 == b'H' && t2 == b'P' && t3 == b'1' { shp1 = off; shp1s = sz; }
        if t0 == b'M' && t1 == b'A' && t2 == b'T' && t3 >= b'1' { mat3 = off; mat3s = sz; }
        if t0 == b'T' && t1 == b'E' && t2 == b'X' && t3 == b'1' { tex1 = off; tex1s = sz; }
        if t0 == b'I' && t1 == b'N' && t2 == b'F' && t3 == b'1' { inf1 = off; inf1s = sz; }
        if sz == 0u32 { break; }
        off = off.saturating_add(sz);
        if (off & 31u32) != 0u32 { off = (off + 31u32) & 0xFFFFFFE0u32; }
        i = i + 1u32;
    }
    if vtx1 != 0u32 { layout = bmd_vtx1(data, vtx1, vtx1s, rt); }
    let mut shape_mats: Vec<u16> = Vec::new();
    if inf1 != 0u32 { bmd_inf1(data, inf1, inf1s, &mut shape_mats); }
    if shp1 != 0u32 { bmd_shp1(data, shp1, shp1s, rt, &shape_mats, &layout); }
    else { bmd_fan(rt); }
    rt.bmd_vcount = rt.bmd_verts.len() as u32;
    rt.bmd_tcount = rt.bmd_tris.len() as u32;
    if mat3 != 0u32 { bmd_mat_states(data, mat3, &mut rt.bmd_mat_states); }
    if mat3 != 0u32 && tex1 != 0u32 { bmd_apply_materials(data, mat3, mat3s, tex1, tex1s, rt); }
}

fn default_vtx_layout() -> VtxLayout {
    VtxLayout {
        components: [0u32; 26], typ: [0u32; 26], frac: [0u32; 26],
        off: [0u32; 26], stride: [0u32; 26],
    }
}
fn component_bytes(typ: u32) -> u32 {
    if typ == 0u32 || typ == 1u32 { return 1u32; }
    if typ == 2u32 || typ == 3u32 { return 2u32; }
    if typ == 4u32 { return 4u32; }
    0u32
}
fn color_component_bytes(typ: u32) -> u32 {
    if typ == 0u32 || typ == 2u32 { return 2u32; }
    if typ == 1u32 || typ == 3u32 { return 3u32; }
    if typ == 4u32 || typ == 5u32 { return 4u32; }
    0u32
}
fn vtx_component_count(attr: u32, raw_count: u32) -> u32 {
    if attr == 9u32 {
        if raw_count == 0u32 { return 2u32; }
        return 3u32;
    }
    if attr == 10u32 { return 3u32; }
    if attr == 25u32 { return 9u32; }
    if attr >= 13u32 && attr <= 20u32 {
        if raw_count == 0u32 { return 1u32; }
        return 2u32;
    }
    if attr == 11u32 || attr == 12u32 {
        if raw_count == 0u32 { return 3u32; }
        return 4u32;
    }
    1u32
}
fn vtx_rgb565(value: u32) -> [u8; 4] {
    let r = (value >> 11u32) & 31u32;
    let g = (value >> 5u32) & 63u32;
    let b = value & 31u32;
    [((r << 3u32) | (r >> 2u32)) as u8, ((g << 2u32) | (g >> 4u32)) as u8,
     ((b << 3u32) | (b >> 2u32)) as u8, 255u8]
}
fn vtx_rgba4(value: u32) -> [u8; 4] {
    let r = (value >> 12u32) & 15u32;
    let g = (value >> 8u32) & 15u32;
    let b = (value >> 4u32) & 15u32;
    let a = value & 15u32;
    [(r.saturating_mul(17u32)) as u8, (g.saturating_mul(17u32)) as u8,
     (b.saturating_mul(17u32)) as u8, (a.saturating_mul(17u32)) as u8]
}
fn vtx_rgba6(value: u32) -> [u8; 4] {
    let r = (value >> 18u32) & 63u32;
    let g = (value >> 12u32) & 63u32;
    let b = (value >> 6u32) & 63u32;
    let a = value & 63u32;
    [((r << 2u32) | (r >> 4u32)) as u8, ((g << 2u32) | (g >> 4u32)) as u8,
     ((b << 2u32) | (b >> 4u32)) as u8, ((a << 2u32) | (a >> 4u32)) as u8]
}
fn bmd_array_end(offsets: &[u32; 13], arr_off: u32, sect_end: u32) -> u32 {
    let mut end = sect_end;
    let mut oi: usize = 0usize;
    while oi < 13usize {
        let candidate = offsets[oi];
        if candidate > arr_off && candidate < end { end = candidate; }
        oi += 1usize;
    }
    end
}

fn bmd_fan(rt: &mut StageRuntime) {
    let vc = rt.bmd_verts.len() as u32;
    let mut ti: u32 = 1u32;
    while ti + 1u32 < vc && (rt.bmd_tris.len() as u32) < 4096u32 {
        let a: u16 = 0u16;
        let b: u16 = ti as u16;
        let c: u16 = (ti + 1u32) as u16;
        { let __push_value = BmdTri { a: a, b: b, c: c, mat: 0u16,
            tex: [0u16, 0u16, 0u16], clr: [0xffffu16, 0xffffu16, 0xffffu16],
            color: [[255u8, 255u8, 255u8, 255u8], [255u8, 255u8, 255u8, 255u8], [255u8, 255u8, 255u8, 255u8]],
            gpu_uv: [[0.0f32, 0.0f32], [0.0f32, 0.0f32], [0.0f32, 0.0f32]],
            gpu_color: [[255u8, 255u8, 255u8, 255u8], [255u8, 255u8, 255u8, 255u8], [255u8, 255u8, 255u8, 255u8]],
            tex_slot: 0xffffu16 }; let __push_at = rt.bmd_tris.len(); rt.bmd_tris.resize(__push_at + 1usize, __push_value.clone()); rt.bmd_tris[__push_at] = __push_value; };
        ti = ti + 1u32;
    }
}

fn bmd_vtx1(data: &[u8], off: u32, sz: u32, rt: &mut StageRuntime) -> VtxLayout {
    let len = data.len() as u32;
    let mut layout = default_vtx_layout();
    let sect_end = off.saturating_add(sz);
    if off.saturating_add(0x40u32) > len || off.saturating_add(0x40u32) > sect_end { return layout; }
    let fmt_off = off.saturating_add(be32d(data, off + 0x08u32));
    let mut offsets: [u32; 13] = [0u32; 13];
    let mut oi: usize = 0usize;
    while oi < 13usize {
        offsets[oi] = be32d(data, off + 0x0cu32 + (oi as u32).saturating_mul(4u32));
        oi += 1usize;
    }
    let mut ai: u32 = 0u32;
    let mut offset_cursor: usize = 0usize;
    while ai < 16u32 {
        let fe = fmt_off.saturating_add(ai.saturating_mul(16u32));
        if fe.saturating_add(16u32) > len || fe.saturating_add(16u32) > sect_end { break; }
        let attr = be32d(data, fe);
        if attr == 0xffu32 || attr > 25u32 { break; }
        let raw_count = be32d(data, fe + 4u32);
        let typ = be32d(data, fe + 8u32);
        let frac = b8d(data, fe + 12u32) as u32;
        while offset_cursor < 13usize && offsets[offset_cursor] == 0u32 { offset_cursor += 1usize; }
        if offset_cursor < 13usize {
            let comp_total = vtx_component_count(attr, raw_count);
            let unit = if attr == 11u32 || attr == 12u32 { color_component_bytes(typ) } else { component_bytes(typ) };
            let attr_stride = if attr == 11u32 || attr == 12u32 { unit } else { comp_total.saturating_mul(unit) };
            let attr_i = attr as usize;
            layout.components[attr_i] = comp_total;
            layout.typ[attr_i] = typ;
            layout.frac[attr_i] = frac;
            layout.off[attr_i] = offsets[offset_cursor];
            layout.stride[attr_i] = attr_stride;
            offset_cursor += 1usize;
        }
        ai += 1u32;
    }
    let pos_off = offsets[0];
    if pos_off != 0u32 && layout.stride[9] > 0u32 {
        let p_start = off.saturating_add(pos_off);
        let p_end = off.saturating_add(bmd_array_end(&offsets, pos_off, sect_end));
        if p_end > p_start && p_end <= len {
            let vert_total = p_end.saturating_sub(p_start) / layout.stride[9];
            let pt = layout.typ[9];
            let pc = layout.components[9];
            let frac = if layout.frac[9] > 30u32 { 0u32 } else { layout.frac[9] };
            let scale = (1u32 << frac) as f32;
            let mut vi: u32 = 0u32;
            while vi < vert_total && rt.bmd_verts.len() < 65536usize {
                let p = p_start.saturating_add(vi.saturating_mul(layout.stride[9]));
                let x = bmd_c(data, p, pt, scale);
                let y = bmd_c(data, p.saturating_add(component_bytes(pt)), pt, scale);
                let z = if pc >= 3u32 { bmd_c(data, p.saturating_add(component_bytes(pt).saturating_mul(2u32)), pt, scale) } else { 0.0f32 };
                { let __push_value = BmdVert { x: x, y: y, z: z, u: 0.0f32, v: 0.0f32,
                    color: [255u8, 255u8, 255u8, 255u8] }; let __push_at = rt.bmd_verts.len(); rt.bmd_verts.resize(__push_at + 1usize, __push_value.clone()); rt.bmd_verts[__push_at] = __push_value; };
                vi += 1u32;
            }
        }
    }
    let tex_off = layout.off[13];
    if tex_off != 0u32 && layout.stride[13] > 0u32 {
        let t_start = off.saturating_add(tex_off);
        let t_end = off.saturating_add(bmd_array_end(&offsets, tex_off, sect_end));
        if t_end > t_start && t_end <= len {
            let tex_total = t_end.saturating_sub(t_start) / layout.stride[13];
            let tt = layout.typ[13];
            let tc = layout.components[13];
            let frac = if layout.frac[13] > 30u32 { 0u32 } else { layout.frac[13] };
            let scale = (1u32 << frac) as f32;
            let unit = component_bytes(tt);
            let mut ti2: u32 = 0u32;
            while ti2 < tex_total && rt.bmd_vtx_tex.len() < 65536usize {
                let p = t_start.saturating_add(ti2.saturating_mul(layout.stride[13]));
                let u = bmd_c(data, p, tt, scale);
                let v = if tc >= 2u32 { bmd_c(data, p.saturating_add(unit), tt, scale) } else { 0.0f32 };
                { let __push_value = [u, v]; let __push_at = rt.bmd_vtx_tex.len(); rt.bmd_vtx_tex.resize(__push_at + 1usize, __push_value.clone()); rt.bmd_vtx_tex[__push_at] = __push_value; };
                ti2 += 1u32;
            }
        }
    }
    let clr_off = layout.off[11];
    if clr_off != 0u32 && layout.stride[11] > 0u32 {
        let c_start = off.saturating_add(clr_off);
        let c_end = off.saturating_add(bmd_array_end(&offsets, clr_off, sect_end));
        if c_end > c_start && c_end <= len {
            let clr_total = c_end.saturating_sub(c_start) / layout.stride[11];
            let ct = layout.typ[11];
            let mut ci: u32 = 0u32;
            while ci < clr_total && rt.bmd_vtx_color.len() < 65536usize {
                let p = c_start.saturating_add(ci.saturating_mul(layout.stride[11]));
                let px: [u8; 4] = if ct == 5u32 {
                    [b8d(data, p), b8d(data, p + 1u32), b8d(data, p + 2u32), b8d(data, p + 3u32)]
                } else if ct == 4u32 {
                    [b8d(data, p), b8d(data, p + 1u32), b8d(data, p + 2u32), 255u8]
                } else if ct == 1u32 {
                    [b8d(data, p), b8d(data, p + 1u32), b8d(data, p + 2u32), 255u8]
                } else if ct == 0u32 {
                    vtx_rgb565(be16d(data, p))
                } else if ct == 2u32 {
                    vtx_rgba4(be16d(data, p))
                } else if ct == 3u32 {
                    vtx_rgba6(((be16d(data, p) as u32) << 16u32) | (be16d(data, p + 2u32) as u32))
                } else {
                    [255u8, 255u8, 255u8, 255u8]
                };
                { let __push_value = px; let __push_at = rt.bmd_vtx_color.len(); rt.bmd_vtx_color.resize(__push_at + 1usize, __push_value.clone()); rt.bmd_vtx_color[__push_at] = __push_value; };
                ci += 1u32;
            }
        }
    }
    layout
}
fn bmd_c(d: &[u8], p: u32, t: u32, scale: f32) -> f32 {
    let l = d.len() as u32;
    if t == 4u32 {
        if p.saturating_add(4u32) > l { return 0.0f32; }
        return f32::from_bits(be32d(d, p));
    }
    if t == 3u32 {
        if p.saturating_add(2u32) > l { return 0.0f32; }
        return (i16d(d, p) as f32) / scale;
    }
    if t == 2u32 {
        if p.saturating_add(2u32) > l { return 0.0f32; }
        return (be16d(d, p) as f32) / scale;
    }
    if t == 0u32 {
        if p.saturating_add(1u32) > l { return 0.0f32; }
        return (b8d(d, p) as f32) / scale;
    }
    if t == 1u32 {
        if p.saturating_add(1u32) > l { return 0.0f32; }
        let bv = b8d(d, p) as i32;
        let v = if bv >= 128i32 { bv - 256i32 } else { bv };
        return (v as f32) / scale;
    }
    0.0f32
}


fn bmd_inf1(data: &[u8], off: u32, sz: u32, out: &mut Vec<u16>) -> u32 {
    let len = data.len() as u32;
    let mut p = off.saturating_add(0x18u32);
    let end = off.saturating_add(sz);
    let mut current: u16 = 0u16;
    let mut stack: [u16; 64] = [0u16; 64];
    let mut sp: usize = 0usize;
    while p.saturating_add(4u32) <= end && p.saturating_add(4u32) <= len && out.len() < 2048usize {
        let kind = be16d(data, p) as u16;
        let index = be16d(data, p + 2u32) as u16;
        if kind == 0u16 { break; }
        if kind == 0x11u16 { current = index; }
        if kind == 0x12u16 { { let __push_value = current; let __push_at = out.len(); out.resize(__push_at + 1usize, __push_value.clone()); out[__push_at] = __push_value; }; }
        if kind == 0x01u16 && sp < stack.len() {
            stack[sp] = current;
            sp += 1usize;
        }
        if kind == 0x02u16 && sp > 0usize {
            sp -= 1usize;
            current = stack[sp];
        }
        p = p.saturating_add(4u32);
    }
    out.len() as u32
}

fn vcd_direct_width(attr: u32, layout: &VtxLayout) -> u32 {
    let ai = attr as usize;
    let comp_total = layout.components[ai];
    if comp_total == 0u32 { return 0u32; }
    if attr == 11u32 || attr == 12u32 { return color_component_bytes(layout.typ[ai]); }
    comp_total.saturating_mul(component_bytes(layout.typ[ai]))
}
fn vcd_read_index(d: &[u8], p: u32, kind: u32, len: u32) -> u16 {
    if kind == 2u32 {
        if p >= len { return 0xffffu16; }
        let v = b8d(d, p);
        if v == 0xffu8 { return 0xffffu16; }
        return v as u16;
    }
    if kind == 3u32 {
        if p.saturating_add(2u32) > len { return 0xffffu16; }
        let v = be16d(d, p);
        if v == 0x10000u32 - 1u32 { return 0xffffu16; }
        return v as u16;
    }
    0xffffu16
}
fn bmd_tri_push(rt: &mut StageRuntime, pos: &[u16], tex: &[u16], clr: &[u16],
                k0: usize, k1: usize, k2: usize, mat: u16) {
    { let __push_value = BmdTri {
        a: pos[k0], b: pos[k1], c: pos[k2], mat: mat,
        tex: [tex[k0], tex[k1], tex[k2]], clr: [clr[k0], clr[k1], clr[k2]],
        color: [[255u8, 255u8, 255u8, 255u8], [255u8, 255u8, 255u8, 255u8], [255u8, 255u8, 255u8, 255u8]],
        gpu_uv: [[0.0f32, 0.0f32], [0.0f32, 0.0f32], [0.0f32, 0.0f32]],
        gpu_color: [[255u8, 255u8, 255u8, 255u8], [255u8, 255u8, 255u8, 255u8], [255u8, 255u8, 255u8, 255u8]],
        tex_slot: 0xffffu16,
    }; let __push_at = rt.bmd_tris.len(); rt.bmd_tris.resize(__push_at + 1usize, __push_value.clone()); rt.bmd_tris[__push_at] = __push_value; };
}

fn bmd_shp1(data: &[u8], off: u32, sz: u32, rt: &mut StageRuntime, shape_mats: &[u16], layout: &VtxLayout) {
    rt.bmd_shp1_off = off;
    rt.bmd_shp1_sz = sz;
    let len = data.len() as u32;
    if off.saturating_add(0x40u32) > len { return; }
    let batch_total = be16d(data, off + 0x08u32);
    let o0c = be32d(data, off + 0x0cu32);
    let o18 = be32d(data, off + 0x18u32);
    let o20 = be32d(data, off + 0x20u32);
    let o24 = be32d(data, off + 0x24u32);
    let o28 = be32d(data, off + 0x28u32);
    let bbase = off.saturating_add(o0c);
    rt.bmd_shp_batches = batch_total;
    let a18 = off.saturating_add(o18);
    let pkt_cnt28 = if o28 > o24 { o28.saturating_sub(o24) } else { 0u32 } / 8u32;
    rt.bmd_shp_pkts = 0u32;
    let mut si2: u32 = 0u32;
    while si2 < batch_total && si2 < 512u32 {
        let be = bbase.saturating_add(si2.saturating_mul(0x28u32));
        if be.saturating_add(0x28u32) > len { break; }
        let attr_off = be16d(data, be + 0x04u32) as u32;
        let packet_total = be16d(data, be + 0x02u32) as u32;
        let first_pkt = be16d(data, be + 0x08u32) as u32;
        let ve = a18.saturating_add(attr_off);
        let mut v_attr: [u32; 16] = [0u32; 16];
        let mut v_kind: [u32; 16] = [0u32; 16];
        let mut v_off: [u32; 16] = [0u32; 16];
        let mut v_width: [u32; 16] = [0u32; 16];
        let mut attr_total: usize = 0usize;
        let mut vcd_stride: u32 = 0u32;
        let mut attr_cursor: u32 = 0u32;
        let mut has_pos = false;
        let mut valid = true;
        let mut ai: u32 = 0u32;
        while ai < 16u32 && ve.saturating_add(ai.saturating_mul(8u32)).saturating_add(8u32) <= len {
            let e = ve.saturating_add(ai.saturating_mul(8u32));
            let at = be32d(data, e);
            let kind = be32d(data, e.saturating_add(4u32));
            if at == 0xffu32 { break; }
            if at > 25u32 || kind > 3u32 { valid = false; break; }
            let width = if at == 0u32 && kind == 1u32 { 1u32 }
                else if kind == 0u32 { 0u32 }
                else if kind == 2u32 { 1u32 }
                else if kind == 3u32 { 2u32 }
                else { vcd_direct_width(at, layout) };
            if width == 0u32 && kind == 1u32 { valid = false; break; }
            v_attr[attr_total] = at;
            v_kind[attr_total] = kind;
            v_off[attr_total] = attr_cursor;
            v_width[attr_total] = width;
            if at == 9u32 { has_pos = true; }
            attr_cursor = attr_cursor.saturating_add(width);
            attr_total += 1usize;
            ai += 1u32;
        }
        vcd_stride = attr_cursor;
        let mat = if si2 < shape_mats.len() as u32 { shape_mats[si2 as usize] } else { 0u16 };
        if valid && has_pos && vcd_stride >= 2u32 {
            let mut pk: u32 = 0u32;
            while pk < packet_total {
                let pkt_index = first_pkt.saturating_add(pk);
                if pkt_index >= pkt_cnt28 { break; }
                let pe = off.saturating_add(o28).saturating_add(pkt_index.saturating_mul(8u32));
                if pe.saturating_add(8u32) <= len {
                    let pb_sz = be32d(data, pe);
                    let pb_off = be32d(data, pe.saturating_add(4u32));
                    let pbs = off.saturating_add(o20).saturating_add(pb_off);
                    let mut pbe = pbs.saturating_add(pb_sz);
                    let pkt_end = off.saturating_add(if o24 > o20 { o24 } else { sz });
                    if pbe > pkt_end { pbe = pkt_end; }
                    let mut pp2 = pbs;
                    let mut slim: u32 = 0u32;
                    while pp2 < pbe && pp2.saturating_add(3u32) <= len && slim < 200000u32 {
                        let op = b8d(data, pp2);
                        if op == 0u8 {
                            pp2 = pp2.saturating_add(1u32);
                            slim = slim.saturating_add(1u32);
                            continue;
                        }
                        if op == 0x90u8 || op == 0x98u8 || op == 0xA0u8 {
                            let nv = be16d(data, pp2.saturating_add(1u32)) as u32;
                            let need = 3u32.saturating_add(nv.saturating_mul(vcd_stride));
                            if pp2.saturating_add(need) > pbe || nv < 3u32 {
                                pp2 = pp2.saturating_add(1u32);
                                slim = slim.saturating_add(1u32);
                                continue;
                            }
                            let _np = bmd_decode_packet(data, pp2, len, rt, &v_attr[..attr_total],
                                &v_kind[..attr_total], &v_off[..attr_total], &v_width[..attr_total], mat);
                            pp2 = pp2.saturating_add(need);
                            slim = slim.saturating_add(1u32);
                            continue;
                        }
                        pp2 = pp2.saturating_add(1u32);
                        slim = slim.saturating_add(1u32);
                    }
                }
                pk += 1u32;
            }
        }
        si2 = si2.saturating_add(1u32);
    }
}

fn bmd_decode_packet(data: &[u8], p0: u32, len: u32, rt: &mut StageRuntime,
                     v_attr: &[u32], v_kind: &[u32], v_off: &[u32], v_width: &[u32], mat: u16) -> u32 {
    let mut p = p0;
    if p >= len { return p0; }
    let op = b8d(data, p); p = p + 1u32;
    if op != 0x90u8 && op != 0x98u8 && op != 0xA0u8 { return p0; }
    if p.saturating_add(2u32) > len { return p0; }
    let nv = be16d(data, p) as u32; p = p + 2u32;
    if nv < 3u32 { return p0; }
    let mut stride2: u32 = 0u32;
    let mut wi: usize = 0usize;
    while wi < v_width.len() { stride2 = stride2.saturating_add(v_width[wi]); wi += 1usize; }
    if stride2 == 0u32 { return p0; }
    let need = nv.saturating_mul(stride2);
    if p.saturating_add(need) > len { return p0; }
    let vmax = rt.bmd_verts.len() as u32;
    let mut pos_ids: Vec<u16> = Vec::with_capacity(nv as usize);
    let mut tex_ids: Vec<u16> = Vec::with_capacity(nv as usize);
    let mut clr_ids: Vec<u16> = Vec::with_capacity(nv as usize);
    let mut vi: u32 = 0u32;
    while vi < nv {
        let mut pi: u16 = 0xffffu16;
        let mut ti: u16 = 0u16;
        let mut ci: u16 = 0xffffu16;
        let mut aj: usize = 0usize;
        while aj < v_attr.len() {
            let at = v_attr[aj];
            let ap = p.saturating_add(vi.saturating_mul(stride2)).saturating_add(v_off[aj]);
            let idx = vcd_read_index(data, ap, v_kind[aj], len);
            if at == 9u32 { pi = idx; }
            else if at == 11u32 { ci = idx; }
            else if at == 13u32 { ti = idx; }
            aj += 1usize;
        }
        if pi == 0xffffu16 || pi as u32 >= vmax { return p0; }
        { let __push_value = pi; let __push_at = pos_ids.len(); pos_ids.resize(__push_at + 1usize, __push_value.clone()); pos_ids[__push_at] = __push_value; };
        { let __push_value = ti; let __push_at = tex_ids.len(); tex_ids.resize(__push_at + 1usize, __push_value.clone()); tex_ids[__push_at] = __push_value; };
        { let __push_value = ci; let __push_at = clr_ids.len(); clr_ids.resize(__push_at + 1usize, __push_value.clone()); clr_ids[__push_at] = __push_value; };
        vi += 1u32;
    }
    rt.bmd_shp_pkts = rt.bmd_shp_pkts.saturating_add(1u32);
    if op == 0x90u8 {
        let mut tv: usize = 0usize;
        while tv + 2usize < pos_ids.len() && (rt.bmd_tris.len() as u32) < 120000u32 {
            bmd_tri_push(rt, &pos_ids, &tex_ids, &clr_ids, tv, tv + 1usize, tv + 2usize, mat);
            tv += 3usize;
        }
    } else {
        let mut s0: usize = 0usize; let mut s1: usize = 0usize; let mut s2: usize = 0usize;
        let mut sn: u32 = 0u32; let mut vi2: usize = 0usize;
        while vi2 < pos_ids.len() && (rt.bmd_tris.len() as u32) < 120000u32 {
            if sn < 3u32 {
                if sn == 0u32 { s0 = vi2; } else if sn == 1u32 { s1 = vi2; } else { s2 = vi2; }
                sn += 1u32;
            } else { s0 = s1; s1 = s2; s2 = vi2; }
            if sn == 3u32 {
                if op == 0x98u8 { bmd_tri_push(rt, &pos_ids, &tex_ids, &clr_ids, s0, s1, s2, mat); }
                else if (vi2 & 1usize) == 0usize { bmd_tri_push(rt, &pos_ids, &tex_ids, &clr_ids, s0, s1, s2, mat); }
                else { bmd_tri_push(rt, &pos_ids, &tex_ids, &clr_ids, s1, s0, s2, mat); }
            }
            vi2 += 1usize;
        }
    }
    p.saturating_add(need)
}


pub fn mat_state_equal(a: &[u32; 27usize], b: &[u32; 27usize]) -> bool {
    let mut wi: usize = 0usize;
    while wi < 27usize {
        if a[wi] != b[wi] { return false; }
        wi += 1usize;
    }
    true
}
pub fn mat_state_default_words() -> [u32; 27usize] {
    let mut words: [u32; 27usize] = [0u32; 27usize];
    words[0usize] = 2u32;
    words[3usize] = 15u32;
    words[4usize] = 0u32;
    words[5usize] = 1u32;
    words[6usize] = 3u32;
    words[12usize] = 7u32;
    words[16usize] = 7u32;
    words
}
pub fn mat_state_is_default(words: &[u32; 27usize]) -> bool {
    let defaults = mat_state_default_words();
    mat_state_equal(words, &defaults)
}
fn mat_state_apply_cull(data: &[u8], mat_off: u32, init: u32, words: &mut [u32; 27usize]) {
    let index = b8d(data, init.saturating_add(1u32)) as u32;
    if index == 0xffu32 { return; }
    let table = mat_off.saturating_add(be32d(data, mat_off.saturating_add(0x1cu32)));
    let at = table.saturating_add(index);
    if at >= data.len() as u32 { return; }
    let mode = b8d(data, at) as u32;
    if mode == 0u32 || mode == 1u32 || mode == 2u32 {
        words[1usize] = mode;
    } else {
        words[3usize] = 0u32;
        words[5usize] = 0u32;
    }
}
fn mat_state_apply_z(data: &[u8], mat_off: u32, init: u32, words: &mut [u32; 27usize]) {
    let index = b8d(data, init.saturating_add(6u32)) as u32;
    if index == 0xffu32 { return; }
    let table = mat_off.saturating_add(be32d(data, mat_off.saturating_add(0x74u32)));
    let at = table.saturating_add(index.saturating_mul(4u32));
    if at.saturating_add(4u32) > data.len() as u32 { return; }
    let compare_enable = b8d(data, at) as u32;
    let compare = b8d(data, at.saturating_add(1u32)) as u32;
    let update = b8d(data, at.saturating_add(2u32)) as u32;
    words[5usize] = if update == 0u32 { 0u32 } else { 1u32 };
    if compare_enable == 0u32 { words[6usize] = 7u32; }
    else if compare <= 7u32 { words[6usize] = compare; }
}
fn gx_blend_factor(value: u32, fallback: u32) -> u32 {
    if value == 6u32 { return 8u32; }
    if value == 7u32 { return 9u32; }
    if value <= 5u32 { return value; }
    fallback
}
fn mat_state_apply_blend(data: &[u8], mat_off: u32, init: u32, words: &mut [u32; 27usize]) {
    let index = be16d(data, init.saturating_add(0x148u32));
    if index == 0xffffu32 { return; }
    let table = mat_off.saturating_add(be32d(data, mat_off.saturating_add(0x70u32)));
    let at = table.saturating_add(index.saturating_mul(4u32));
    if at.saturating_add(4u32) > data.len() as u32 { return; }
    let mode = b8d(data, at) as u32;
    if mode != 1u32 && mode != 3u32 { return; }
    let src = b8d(data, at.saturating_add(1u32)) as u32;
    let dst = b8d(data, at.saturating_add(2u32)) as u32;
    let src_factor = gx_blend_factor(src, 4u32);
    let dst_factor = gx_blend_factor(dst, 5u32);
    let operation = if mode == 3u32 { 1u32 } else { 0u32 };
    words[20usize] = 1u32;
    words[21usize] = src_factor;
    words[22usize] = dst_factor;
    words[23usize] = operation;
    words[24usize] = src_factor;
    words[25usize] = dst_factor;
    words[26usize] = operation;
}
fn mat_state_for_material(data: &[u8], mat_off: u32, init: u32) -> MatState {
    let mut state = MatState { words: mat_state_default_words() };
    mat_state_apply_cull(data, mat_off, init, &mut state.words);
    mat_state_apply_z(data, mat_off, init, &mut state.words);
    mat_state_apply_blend(data, mat_off, init, &mut state.words);
    state
}
fn bmd_mat_states(data: &[u8], off: u32, out: &mut Vec<MatState>) {
    if off.saturating_add(0x80u32) > data.len() as u32 { return; }
    let mat_total = be16d(data, off.saturating_add(8u32)) as u32;
    if mat_total == 0u32 { return; }
    let init_at = off.saturating_add(be32d(data, off.saturating_add(0x0cu32)));
    let id_at = off.saturating_add(be32d(data, off.saturating_add(0x10u32)));
    let mut mi: u32 = 0u32;
    while mi < mat_total && out.len() < 4096usize {
        let init_id = be16d(data, id_at.saturating_add(mi.saturating_mul(2u32))) as u32;
        let init = init_at.saturating_add(init_id.saturating_mul(0x14cu32));
        { let __push_value = mat_state_for_material(data, off, init); let __push_at = out.len(); out.resize(__push_at + 1usize, __push_value.clone()); out[__push_at] = __push_value; };
        mi += 1u32;
    }
}
pub fn bmd_tex_uv_matrix(data: &[u8], mat_off: u32, init: u32) -> Option<[f32; 6]> {
    let len = data.len() as u32;
    let table_at = mat_off.saturating_add(be32d(data, mat_off + 0x40u32));
    let mut idx = 0xffffu32;
    let mut slot = 0u32;
    while slot < 8u32 && idx == 0xffffu32 {
        let candidate = be16d(data, init + 0x48u32 + slot.saturating_mul(2u32));
        if candidate != 0xffffu32 { idx = candidate; }
        slot += 1u32;
    }
    if idx == 0xffffu32 { return None; }
    let at = table_at.saturating_add(idx.saturating_mul(0x64u32));
    if at.saturating_add(0x24u32) > len || b8d(data, at + 1u32) != 0u8 { return None; }
    let cx = f32::from_bits(be32d(data, at + 0x04u32));
    let cy = f32::from_bits(be32d(data, at + 0x08u32));
    let sx = f32::from_bits(be32d(data, at + 0x10u32));
    let sy = f32::from_bits(be32d(data, at + 0x14u32));
    let rot = i16d(data, at + 0x18u32) as f32;
    let tx = f32::from_bits(be32d(data, at + 0x1cu32));
    let ty = f32::from_bits(be32d(data, at + 0x20u32));
    let angle = rot * 0.00009587379924285f32;
    let sp = f32::sin(angle);
    let cp = f32::cos(angle);
    Some([
        sx * cp, -sx * sp, (-sx * cp * cx + sx * sp * cy) + cx + tx,
        sy * sp, sy * cp, (-sy * sp * cx - sy * cp * cy) + cy + ty,
    ])
}

pub fn bmd_uv_after_matrix(uv: [f32; 2], m: Option<[f32; 6]>) -> [f32; 2] {
    match m {
        Some(t) => [t[0] * uv[0] + t[1] * uv[1] + t[2], t[3] * uv[0] + t[4] * uv[1] + t[5]],
        None => uv,
    }
}

fn bmd_mat_bindings(data: &[u8], off: u32, out: &mut Vec<MatBind>) {
    let len = data.len() as u32;
    if off + 0x50u32 > len { return; }
    let mat_total = be16d(data, off + 0x08u32) as u32;
    if mat_total == 0u32 { return; }
    let init_at = off.saturating_add(be32d(data, off + 0x0cu32));
    let id_at = off.saturating_add(be32d(data, off + 0x10u32));
    let color_table_at = off.saturating_add(be32d(data, off + 0x20u32));
    let tex_no_at = off.saturating_add(be32d(data, off + 0x48u32));
    let mut mi: u32 = 0u32;
    while mi < mat_total && out.len() < 4096usize {
        let init_id = be16d(data, id_at + mi.saturating_mul(2u32)) as u32;
        let init = init_at.saturating_add(init_id.saturating_mul(0x14cu32));
        let mut rgba: [u8; 4] = [255u8, 255u8, 255u8, 255u8];
        if init + 0x0au32 <= len {
            let color_id = be16d(data, init + 0x08u32) as u32;
            let ca = color_table_at.saturating_add(color_id.saturating_mul(4u32));
            if ca.saturating_add(4u32) <= len {
                rgba[0] = b8d(data, ca);
                rgba[1] = b8d(data, ca + 1u32);
                rgba[2] = b8d(data, ca + 2u32);
                rgba[3] = b8d(data, ca + 3u32);
            }
        }
        let mut tex_index: u16 = 0xffffu16;
        let mut slot: u32 = 0u32;
        while slot < 8u32 && tex_index == 0xffffu16 {
            let tex_no = be16d(data, init + 0x84u32 + slot.saturating_mul(2u32));
            if tex_no != 0xffffu32 {
                let ta = tex_no_at.saturating_add(tex_no.saturating_mul(2u32));
                if ta.saturating_add(2u32) <= len {
                    let candidate = be16d(data, ta) as u16;
                    if candidate != 0xffffu16 { tex_index = candidate; }
                }
            }
            slot += 1u32;
        }
        let uv_mtx = bmd_tex_uv_matrix(data, off, init);
        { let __push_value = MatBind { color: rgba, texture: tex_index, uv_mtx }; let __push_at = out.len(); out.resize(__push_at + 1usize, __push_value.clone()); out[__push_at] = __push_value; };
        mi += 1u32;
    }
}

fn bmd_tile_layout(fmt: u8) -> Option<(u32, u32, u32)> {
    if fmt == 0u8 || fmt == 8u8 || fmt == 14u8 { return Some((8u32, 8u32, 32u32)); }
    if fmt == 1u8 || fmt == 2u8 || fmt == 9u8 { return Some((8u32, 4u32, 32u32)); }
    if fmt == 3u8 || fmt == 4u8 || fmt == 5u8 || fmt == 10u8 { return Some((4u32, 4u32, 32u32)); }
    if fmt == 6u8 { return Some((4u32, 4u32, 64u32)); }
    None
}
fn bmd_level_bytes(width: u32, height: u32, tile: (u32, u32, u32)) -> u32 {
    let tiles_x = (width.saturating_add(tile.0).saturating_sub(1u32)) / tile.0;
    let tiles_y = (height.saturating_add(tile.1).saturating_sub(1u32)) / tile.1;
    tiles_x.saturating_mul(tiles_y).saturating_mul(tile.2)
}
fn bmd_texture_frame(data: &[u8], off: u32, sz: u32, index: u16) -> Option<crate::bti::Frame> {
    let len = data.len() as u32;
    let tex_count_local = be16d(data, off + 0x08u32);
    if index as u32 >= tex_count_local { return None; }
    let header_at = off.saturating_add(be32d(data, off + 0x0cu32));
    let header = header_at.saturating_add((index as u32).saturating_mul(0x20u32));
    if header.saturating_add(0x20u32) > len || header.saturating_add(0x20u32) > off.saturating_add(sz) { return None; }
    let fmt = b8d(data, header);
    let width = be16d(data, header + 0x02u32);
    let height = be16d(data, header + 0x04u32);
    if width == 0u32 || height == 0u32 { return None; }
    let tile = match bmd_tile_layout(fmt) { Some(value) => value, None => return None };
    let mip_enabled = b8d(data, header + 0x10u32) != 0u8;
    let mip_count = b8d(data, header + 0x18u32) as u32;
    let max_levels = if mip_enabled && mip_count > 1u32 {
        if mip_count < 16u32 { mip_count } else { 16u32 }
    } else { 1u32 };
    let mut mip_width = width;
    let mut level_height = height;
    let mut image_bytes = 0u32;
    let mut level: u32 = 0u32;
    while level < max_levels {
        image_bytes = image_bytes.saturating_add(bmd_level_bytes(mip_width, level_height, tile));
        if mip_width == 1u32 && level_height == 1u32 { break; }
        mip_width = if mip_width > 1u32 { mip_width >> 1 } else { 1u32 };
        level_height = if level_height > 1u32 { level_height >> 1 } else { 1u32 };
        level += 1u32;
    }
    let image_at = be32d(data, header + 0x1cu32);
    let palette_at = be32d(data, header + 0x0cu32);
    let palette_count = be16d(data, header + 0x0au32);
    let palette_bytes = palette_count.saturating_mul(2u32);
    let image_end = image_at.saturating_add(image_bytes);
    let palette_end = palette_at.saturating_add(palette_bytes);
    let mut total = image_end;
    if palette_end > total { total = palette_end; }
    if total == 0u32 || total > 0x400000u32 { return None; }
    let mut packed: Vec<u8> = Vec::new();
    packed.resize(total as usize, 0u8);
    let mut hi: u32 = 0u32;
    while hi < 0x20u32 && header + hi < len {
        packed[hi as usize] = b8d(data, header + hi);
        hi += 1u32;
    }
    let image_src = header.saturating_add(image_at);
    if image_at != 0u32 && image_src.saturating_add(image_bytes) <= len {
        let mut ii: u32 = 0u32;
        while ii < image_bytes {
            packed[(image_at + ii) as usize] = b8d(data, image_src + ii);
            ii += 1u32;
        }
    } else { return None; }
    if palette_at != 0u32 && palette_bytes != 0u32 {
        let palette_src = header.saturating_add(palette_at);
        if palette_src.saturating_add(palette_bytes) <= len {
            let mut pi: u32 = 0u32;
            while pi < palette_bytes {
                packed[(palette_at + pi) as usize] = b8d(data, palette_src + pi);
                pi += 1u32;
            }
        }
    }
    match crate::bti::decode(&packed) {
        Ok(frame) => Some(frame),
        Err(_) => None,
    }
}

fn bmd_apply_materials(data: &[u8], mat_off: u32, mat_sz: u32, tex_off: u32, tex_sz: u32, rt: &mut StageRuntime) {
    let mut bindings: Vec<MatBind> = Vec::new();
    bmd_mat_bindings(data, mat_off, &mut bindings);
    rt.bmd_mat_count = bindings.len() as u32;
    if mat_off + mat_sz > data.len() as u32 || tex_off + tex_sz > data.len() as u32 { return; }
    let tex_total = be16d(data, tex_off + 0x08u32);
    rt.bmd_tex_count = tex_total;
    let mut frames: Vec<Option<crate::bti::Frame>> = Vec::new();
    let mut frame_slot: u32 = 0u32;
    while frame_slot < tex_total {
        { let __push_value = None; let __push_at = frames.len(); frames.resize(__push_at + 1usize, __push_value.clone()); frames[__push_at] = __push_value; };
        frame_slot += 1u32;
    }
    let mut wraps: Vec<(u8, u8)> = Vec::new();
    let mut filters: Vec<(u8, u8)> = Vec::new();
    let tex_headers_at = tex_off.saturating_add(be32d(data, tex_off + 0x0cu32));
    let mut wi: u32 = 0u32;
    while wi < tex_total {
        let h = tex_headers_at.saturating_add(wi.saturating_mul(0x20u32));
        let header_ok = h.saturating_add(0x16u32) <= data.len() as u32;
        let ws = if header_ok { b8d(data, h + 0x06u32) } else { 1u8 };
        let wt = if header_ok { b8d(data, h + 0x07u32) } else { 1u8 };
        let filter_min = if header_ok { b8d(data, h + 0x14u32) } else { 0u8 };
        let filter_mag = if header_ok { b8d(data, h + 0x15u32) } else { 0u8 };
        { let __push_value = (ws, wt); let __push_at = wraps.len(); wraps.resize(__push_at + 1usize, __push_value.clone()); wraps[__push_at] = __push_value; };
        { let __push_value = (filter_min, filter_mag); let __push_at = filters.len(); filters.resize(__push_at + 1usize, __push_value.clone()); filters[__push_at] = __push_value; };
        wi += 1u32;
    }
    let mut mi: usize = 0usize;
    while mi < bindings.len() {
        if bindings[mi].texture != 0xffffu16 { rt.bmd_mat_textured += 1u32; }
        mi += 1usize;
    }
    mi = 0usize;
    while mi < bindings.len() {
        let ti = bindings[mi].texture as usize;
        if ti < frames.len() {
            if frames[ti].is_none() {
                frames[ti] = bmd_texture_frame(data, tex_off, tex_sz, ti as u16);
                if frames[ti].is_some() {
                    rt.bmd_tex_decoded += 1u32;
                    let (filter_min, filter_mag) = if ti < filters.len() { filters[ti] } else { (0u8, 0u8) };
                    if filter_min == 1u8 { rt.bmd_tex_lin_filter += 1u32; }
                    if filter_min == 5u8 { rt.bmd_tex_trilin_filter += 1u32; }
                    if filter_mag == 1u8 { rt.bmd_tex_mag_linear += 1u32; }
                }
            }
        }
        mi += 1usize;
    }
    rt.bmd_gpu_frames = frames;
    rt.bmd_gpu_texture_ids.clear();
    rt.bmd_gpu_texture_ids.resize(rt.bmd_gpu_frames.len(), 0u64);
    rt.bmd_gpu_filter.clear();
    rt.bmd_gpu_filter.resize(rt.bmd_gpu_frames.len(), 0u8);
    rt.bmd_gpu_wrap = wraps.clone();
    let mut fi2: usize = 0usize;
    while fi2 < filters.len() && fi2 < rt.bmd_gpu_filter.len() {
        let (filter_min, filter_mag) = filters[fi2];
        if filter_min == 1u8 || filter_mag == 1u8 { rt.bmd_gpu_filter[fi2] = 1u8; }
        fi2 += 1usize;
    }
    let mut tri_index: usize = 0usize;
    while tri_index < rt.bmd_tris.len() {
        let mat_index = rt.bmd_tris[tri_index].mat as usize;
        let tex_ids = rt.bmd_tris[tri_index].tex;
        let clr_ids = rt.bmd_tris[tri_index].clr;
        if mat_index < bindings.len() {
            let bind = &bindings[mat_index];
            let tex_index = bind.texture as usize;
            rt.bmd_tris[tri_index].tex_slot = bind.texture;
            let mut corner: usize = 0usize;
            while corner < 3usize {
                let mut rgba: [u8; 4] = [bind.color[0], bind.color[1], bind.color[2], bind.color[3]];
                let ci = clr_ids[corner] as usize;
                if ci < rt.bmd_vtx_color.len() {
                    let vc = rt.bmd_vtx_color[ci];
                    rgba[0] = ((rgba[0] as u32 * vc[0] as u32) / 255u32) as u8;
                    rgba[1] = ((rgba[1] as u32 * vc[1] as u32) / 255u32) as u8;
                    rgba[2] = ((rgba[2] as u32 * vc[2] as u32) / 255u32) as u8;
                    rgba[3] = ((rgba[3] as u32 * vc[3] as u32) / 255u32) as u8;
                }
                rt.bmd_tris[tri_index].gpu_color[corner] = rgba;
                let mut gu: f32 = 0.0f32;
                let mut gv: f32 = 0.0f32;
                let ti2 = tex_ids[corner] as usize;
                if ti2 < rt.bmd_vtx_tex.len() {
                    let uv = bmd_uv_after_matrix(rt.bmd_vtx_tex[ti2], bind.uv_mtx);
                    let (ws, wt) = if tex_index < wraps.len() { wraps[tex_index] } else { (1u8, 1u8) };
                    gu = bmd_wrap_unit(uv[0], ws);
                    gv = bmd_wrap_unit(uv[1], wt);
                }
                rt.bmd_tris[tri_index].gpu_uv[corner] = [gu, gv];
                if ti2 < rt.bmd_vtx_tex.len() && tex_index < rt.bmd_gpu_frames.len() {
                    let frame_ref = &rt.bmd_gpu_frames[tex_index];
                    if let Some(frame) = frame_ref.as_ref() {
                        if frame.width > 0usize && frame.height > 0usize {
                            let uv = bmd_uv_after_matrix(rt.bmd_vtx_tex[ti2], bind.uv_mtx);
                            let (ws, wt) = if tex_index < wraps.len() { wraps[tex_index] } else { (1u8, 1u8) };
                            let (filt_min, filt_mag) = if tex_index < filters.len() { filters[tex_index] } else { (0u8, 0u8) };
                            let texel = bmd_texel_sample(frame, uv[0], uv[1], ws, wt, filt_min, filt_mag);
                            rgba[0] = ((rgba[0] as u32 * texel[0] as u32) / 255u32) as u8;
                            rgba[1] = ((rgba[1] as u32 * texel[1] as u32) / 255u32) as u8;
                            rgba[2] = ((rgba[2] as u32 * texel[2] as u32) / 255u32) as u8;
                            rgba[3] = ((rgba[3] as u32 * texel[3] as u32) / 255u32) as u8;
                            rt.bmd_pixel_samples += 1u32;
                            if bmd_filter_linear(uv[0], uv[1], filt_min, filt_mag) { rt.bmd_bilinear_samples += 1u32; }
                            else { rt.bmd_nearest_samples += 1u32; }
                        }
                    }
                }
                rt.bmd_tris[tri_index].color[corner] = rgba;
                corner += 1usize;
            }
        }
        tri_index += 1usize;
    }
}
pub fn bmd_uv_pixel(value: f32, size: usize, wrap: u8) -> usize {
    if size == 0usize { return 0usize; }
    let mut unit = value;
    if wrap == 0u8 {
        if unit < 0.0f32 { unit = 0.0f32; }
        if unit > 1.0f32 { unit = 1.0f32; }
    } else if wrap == 2u8 {
        let folded = if unit < 0.0f32 { -unit } else { unit };
        let whole = folded as i32;
        unit = folded - whole as f32;
        if (whole & 1) != 0 { unit = 1.0f32 - unit; }
    } else {
        if unit < 0.0f32 || unit > 1.0f32 {
            unit = unit - (unit as i32) as f32;
            if unit < 0.0f32 { unit = unit + 1.0f32; }
        }
    }
    let mut p = (unit * size as f32) as usize;
    if p >= size { p = size - 1usize; }
    p
}

fn bmd_wrap_unit(value: f32, wrap: u8) -> f32 {
    if wrap == 0u8 {
        if value < 0.0f32 { return 0.0f32; }
        if value > 1.0f32 { return 1.0f32; }
        return value;
    }
    if wrap == 2u8 {
        let folded = if value < 0.0f32 { -value } else { value };
        let twice = folded - f32::floor(folded * 0.5f32) * 2.0f32;
        if twice >= 1.0f32 { return 2.0f32 - twice; }
        return twice;
    }
    let wrapped = value - f32::floor(value);
    if wrapped < 0.0f32 { return wrapped + 1.0f32; }
    wrapped
}

fn bmd_wrap_texel(value: f32, size: usize, wrap: u8) -> usize {
    if size == 0usize { return 0usize; }
    let center = (value + 0.5f32) / size as f32;
    let unit = bmd_wrap_unit(center, wrap);
    let mut p = (unit * size as f32) as usize;
    if p >= size { p = size - 1usize; }
    p
}

fn bmd_frame_pixel(frame: &crate::bti::Frame, x: usize, y: usize) -> [u8; 4] {
    let at = (y.saturating_mul(frame.width).saturating_add(x)).saturating_mul(4usize);
    if at.saturating_add(3usize) < frame.pixels.len() {
        [frame.pixels[at], frame.pixels[at + 1usize], frame.pixels[at + 2usize], frame.pixels[at + 3usize]]
    } else {
        [0u8, 0u8, 0u8, 0u8]
    }
}

fn bmd_u8_lerp(a: u8, b: u8, weight: f32) -> u8 {
    let mut w = weight;
    if w < 0.0f32 { w = 0.0f32; }
    if w > 1.0f32 { w = 1.0f32; }
    let value = ((a as f32) * (1.0f32 - w) + (b as f32) * w) + 0.5f32;
    if value <= 0.0f32 { return 0u8; }
    if value >= 255.0f32 { return 255u8; }
    value as u8
}

pub fn bmd_filter_linear(u: f32, v: f32, filt_min: u8, filt_mag: u8) -> bool {
    if u != u || v != v { return false; }
    if u > 1000000.0f32 || u < -1000000.0f32 { return false; }
    if v > 1000000.0f32 || v < -1000000.0f32 { return false; }
    filt_mag == 1u8 || filt_min == 1u8 || filt_min == 3u8 || filt_min == 5u8
}

pub fn bmd_texel_sample(frame: &crate::bti::Frame, u: f32, v: f32, ws: u8, wt: u8, filt_min: u8, filt_mag: u8) -> [u8; 4] {
    if frame.width == 0usize || frame.height == 0usize { return [0u8, 0u8, 0u8, 0u8]; }
    if !bmd_filter_linear(u, v, filt_min, filt_mag) {
        let sx = bmd_uv_pixel(u, frame.width, ws);
        let sy = bmd_uv_pixel(v, frame.height, wt);
        return bmd_frame_pixel(frame, sx, sy);
    }
    let sx = u * frame.width as f32 - 0.5f32;
    let sy = v * frame.height as f32 - 0.5f32;
    let x0 = f32::floor(sx);
    let y0 = f32::floor(sy);
    let fx = sx - x0;
    let fy = sy - y0;
    let xa = bmd_wrap_texel(x0, frame.width, ws);
    let xb = bmd_wrap_texel(x0 + 1.0f32, frame.width, ws);
    let ya = bmd_wrap_texel(y0, frame.height, wt);
    let yb = bmd_wrap_texel(y0 + 1.0f32, frame.height, wt);
    let p00 = bmd_frame_pixel(frame, xa, ya);
    let p10 = bmd_frame_pixel(frame, xb, ya);
    let p01 = bmd_frame_pixel(frame, xa, yb);
    let p11 = bmd_frame_pixel(frame, xb, yb);
    let r0 = bmd_u8_lerp(p00[0], p10[0], fx);
    let g0 = bmd_u8_lerp(p00[1], p10[1], fx);
    let b0 = bmd_u8_lerp(p00[2], p10[2], fx);
    let a0 = bmd_u8_lerp(p00[3], p10[3], fx);
    let r1 = bmd_u8_lerp(p01[0], p11[0], fx);
    let g1 = bmd_u8_lerp(p01[1], p11[1], fx);
    let b1 = bmd_u8_lerp(p01[2], p11[2], fx);
    let a1 = bmd_u8_lerp(p01[3], p11[3], fx);
    [bmd_u8_lerp(r0, r1, fy), bmd_u8_lerp(g0, g1, fy), bmd_u8_lerp(b0, b1, fy), bmd_u8_lerp(a0, a1, fy)]
}

fn load_col(data: &[u8], rt: &mut StageRuntime) {
    let len = data.len() as u32;
    if len < 0x40u32 { return; }
    rt.col_loaded = 1u32;
    rt.col_verts.clear();
    rt.col_tris.clear();
    rt.col_tri_flagged = 0;
    rt.col_groups = 0;
    // Canonical retail COL layout: header {vertex_count, vertex_offset,
    // group_count, group_offset}; each group is 0x18 bytes and owns a
    // contiguous run of 6-byte index triples plus optional per-triangle data.
    // The previous contiguous-triangle heuristic read padding and bounds
    // values as surface metadata, so real BGType values were never used.
    let vc=be32d(data,0);
    let vo=be32d(data,4);
    let gc=be32d(data,8);
    let go=be32d(data,12);
    let mut canonical=false;
    if vc>0u32 && vc<200000u32 && gc>0u32 && gc<4096u32 && vo+vc*12u32<=len && go+gc*24u32<=len {
        let mut i:u32=0;
        while i<vc && i<65536u32 {
            let o=vo+i*12u32;
            if o+12u32>len { break; }
            let x=f32::from_bits(be32d(data,o));
            let y=f32::from_bits(be32d(data,o+4u32));
            let z=f32::from_bits(be32d(data,o+8u32));
            if x.is_finite() && y.is_finite() && z.is_finite() { { let __push_value = ColVert{x,y,z}; let __push_at = rt.col_verts.len(); rt.col_verts.resize(__push_at + 1usize, __push_value.clone()); rt.col_verts[__push_at] = __push_value; }; }
            i+=1u32;
        }
        let mut custom_count:u32=0;
        let mut seen_bg:[u16;16]=[0u16;16];
        let mut seen_n:u32=0u32;
        let mut surface_xor:u32=0u32;
        let mut gi:u32=0u32;
        while gi<gc {
            let o=go+gi*24u32;
            if o+24u32>len { break; }
            let bg=be16d(data,o) as u16;
            let tri_count=be16d(data,o+2u32) as u32;
            let group_flags=be16d(data,o+4u32) as u16;
            let indices_off=be32d(data,o+8u32);
            let attr0_off=be32d(data,o+12u32);
            let attr1_off=be32d(data,o+16u32);
            let per_tri_off=be32d(data,o+20u32);
            let has_custom=if (group_flags&1u16)!=0u16 && per_tri_off!=0u32 { true } else { false };
            surface_xor=surface_xor^(bg as u32);
            let mut known=false;
            let mut sk:u32=0u32;
            while sk<seen_n {
                if seen_bg[sk as usize]==bg { known=true; break; }
                sk+=1u32;
            }
            if !known && seen_n<16u32 { seen_bg[seen_n as usize]=bg; seen_n+=1u32; }
            let mut ti:u32=0u32;
            while ti<tri_count && ti<65536u32 {
                let ipo=indices_off+ti*6u32;
                if ipo+6u32>len { break; }
                let a=be16d(data,ipo) as u16;
                let b=be16d(data,ipo+2u32) as u16;
                let c=be16d(data,ipo+4u32) as u16;
                let mut custom:u16=0u16;
                if has_custom {
                    let po=per_tri_off+ti*2u32;
                    if po+2u32<=len { custom=be16d(data,po) as u16; custom_count+=1u32; }
                }
                let sound=if attr0_off!=0u32 { b8d(data,attr0_off+ti) } else { 0u8 };
                let unk7=if attr1_off!=0u32 { b8d(data,attr1_off+ti) } else { 0u8 };
                if (a as u32)<vc && (b as u32)<vc && (c as u32)<vc {
                    { let __push_value = ColTri{a,b,c,flags:bg,group:custom,sound,unk7}; let __push_at = rt.col_tris.len(); rt.col_tris.resize(__push_at + 1usize, __push_value.clone()); rt.col_tris[__push_at] = __push_value; };
                }
                ti+=1u32;
            }
            gi+=1u32;
        }
        rt.col_flags=surface_xor;
        rt.col_tri_flagged=custom_count;
        rt.col_groups=seen_n;
        canonical=true;
    }
    if !canonical {
        // Older observed fallback for non-retail layouts.
        let mut vc:u32=0; let mut tc:u32=0; let mut vo:u32=0; let mut to:u32=0; let mut tstride:u32=12u32; let mut base:u32=0; let mut ok=false;
        let c0=be32d(data,0); let c1=be32d(data,4); let c2=be32d(data,8); let c3=be32d(data,12);
        let c4=be32d(data,16); let c5=be32d(data,20); let c6=be32d(data,24); let c7=be32d(data,28);
        if c0>0u32 && c0<200000u32 && c4>0u32 && c4<200000u32 && c1+c0*12u32<=len && c6<len {
            let max12=if len>c6 {(len-c6)/12u32}else{0u32};
            let max6=if len>c6 {(len-c6)/6u32}else{0u32};
            if max12>=4u32 { vc=c0; vo=c1; tc=if c4>max12{max12}else{c4}; to=c6; tstride=12u32; ok=true; }
            else if max6>=4u32 { vc=c0; vo=c1; tc=if c4>max6{max6}else{c4}; to=c6; tstride=6u32; ok=true; }
        }
        if !ok {
            let b0=be32d(data,32); let b1=be32d(data,36); let b4=be32d(data,48); let b6=be32d(data,56);
            if b0>0u32 && b0<200000u32 && b4>0u32 && b4<200000u32 && 32u32+b1+b0*12u32<=len && 32u32+b6<len {
                let max12=if len>32u32+b6 {(len-(32u32+b6))/12u32}else{0u32};
                if max12>=4u32 { base=32u32; vc=b0; vo=b1; tc=if b4>max12{max12}else{b4}; to=b6; tstride=12u32; ok=true; }
            }
        }
        if !ok { return; }
        rt.col_flags=if base==32u32 { be32d(data,40)^be32d(data,44)^be32d(data,52)^be32d(data,60) } else { c2^c3^c5^c7 };
        let mut flagged:u32=0;
        let mut gseen:[u32;8]=[0u32;8];
        let mut i:u32=0;
        while i<vc && i<65536u32 {
            let o=base+vo+i*12u32;
            if o+12u32>len { break; }
            let x=f32::from_bits(be32d(data,o));
            let y=f32::from_bits(be32d(data,o+4u32));
            let z=f32::from_bits(be32d(data,o+8u32));
            if x.is_finite() && y.is_finite() && z.is_finite() { { let __push_value = ColVert{x,y,z}; let __push_at = rt.col_verts.len(); rt.col_verts.resize(__push_at + 1usize, __push_value.clone()); rt.col_verts[__push_at] = __push_value; }; }
            i+=1u32;
        }
        let mut j:u32=0;
        while j<tc && j<65536u32 {
            let o=base+to+j*tstride;
            if o+tstride>len { break; }
            let a=be16d(data,o) as u16;
            let b=be16d(data,o+2u32) as u16;
            let c=be16d(data,o+4u32) as u16;
            let flags=if tstride>=8u32 { be16d(data,o+6u32) as u16 } else { 0u16 };
            let group=if tstride>=12u32 { be16d(data,o+10u32) as u16 } else { 0u16 };
            if (a as u32)<vc && (b as u32)<vc && (c as u32)<vc {
                if flags!=0u16 { flagged=flagged.saturating_add(1u32); }
                let gi=(group as usize)&7;
                gseen[gi]=gseen[gi].saturating_add(1u32);
                { let __push_value = ColTri{a,b,c,flags,group,sound:0u8,unk7:0u8}; let __push_at = rt.col_tris.len(); rt.col_tris.resize(__push_at + 1usize, __push_value.clone()); rt.col_tris[__push_at] = __push_value; };
            }
            j+=1u32;
        }
        let mut groups:u32=0;
        let mut gi2:usize=0;
        while gi2<8 { if gseen[gi2]>0u32 { groups=groups.saturating_add(1u32); } gi2+=1; }
        rt.col_tri_flagged=flagged;
        rt.col_groups=groups;
    }
    let mut ceil_tris:u32=0; let mut ti:usize=0; let tn2=rt.col_tris.len();
    while ti<tn2 {
        let t=&rt.col_tris[ti];
        let ai=t.a as usize; let bi=t.b as usize; let ci=t.c as usize;
        let skip_phase = bg_is_phase(t.flags);
        if !skip_phase && ai<rt.col_verts.len() && bi<rt.col_verts.len() && ci<rt.col_verts.len() {
            let a=&rt.col_verts[ai]; let b=&rt.col_verts[bi]; let c=&rt.col_verts[ci];
            let ux=b.x-a.x; let uy=b.y-a.y; let uz=b.z-a.z; let vx=c.x-a.x; let vy=c.y-a.y; let vz=c.z-a.z;
            let nx=uy*vz-uz*vy; let ny=uz*vx-ux*vz; let nz=ux*vy-uy*vx; let nl=(nx*nx+ny*ny+nz*nz).sqrt();
            let nny = if nl>0.00001 { ny/nl } else { 0.0 };
            if nny < -0.2 { ceil_tris = ceil_tris.saturating_add(1); }
        }
        ti+=1;
    }
    rt.col_ceil_tris = ceil_tris;
}

// Exact JDrama scene.bin parser. Each record carries its own u32 size, so all
// names, light maps and children are read from declared lengths, never sniffed.
struct SceneStr {
    pub next: u32,
    pub len: u8,
}

struct SceneActor {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rx: f32,
    pub ry: f32,
    pub rz: f32,
    pub sx: f32,
    pub sy: f32,
    pub sz: f32,
}

fn scene_eq(name: &[u8], s: &[u8]) -> bool {
    if name.len() != s.len() { return false; }
    let mut i: usize = 0usize;
    while i < s.len() {
        if name[i] != s[i] { return false; }
        i += 1usize;
    }
    true
}

fn scene_starts(name: &[u8], s: &[u8]) -> bool {
    if name.len() < s.len() { return false; }
    let mut i: usize = 0usize;
    while i < s.len() {
        if name[i] != s[i] { return false; }
        i += 1usize;
    }
    true
}

fn scene_f32(data: &[u8], p: u32) -> f32 {
    f32::from_bits(be32d(data, p))
}

fn scene_read_string(data: &[u8], p: u32, end: u32, out: &mut [u8; 32]) -> SceneStr {
    let mut r = SceneStr { next: end, len: 0u8 };
    if p + 2u32 > end { return r; }
    let n = be16d(data, p);
    let mut q = p + 2u32;
    let mut kept: u8 = 0u8;
    let mut i: u32 = 0u32;
    while i < n && i < 32u32 && q + i < end {
        out[i as usize] = b8d(data, q + i);
        kept += 1u8;
        i += 1u32;
    }
    q = q.saturating_add(n);
    if q > end { q = end; }
    r.next = q;
    r.len = kept;
    r
}

fn scene_skip_string(data: &[u8], p: u32, end: u32) -> u32 {
    let mut tmp = [0u8; 32];
    let s = scene_read_string(data, p, end, &mut tmp);
    s.next
}

fn scene_advance(p: u32, n: u32, end: u32) -> u32 {
    let mut q = p.saturating_add(n);
    if q > end { q = end; }
    q
}

fn scene_is_container(name: &[u8]) -> bool {
    if scene_eq(name, b"MarScene") { return true; }
    if scene_eq(name, b"SmJ3DScn") { return true; }
    if scene_eq(name, b"IdxGroup") { return true; }
    if scene_eq(name, b"GroupObj") { return true; }
    if scene_eq(name, b"NameRefGrp") { return true; }
    if scene_eq(name, b"Strategy") { return true; }
    if scene_eq(name, b"LightAry") { return true; }
    if scene_eq(name, b"AmbAry") { return true; }
    if scene_eq(name, b"EventTable") { return true; }
    if scene_eq(name, b"CameraMapToolTable") { return true; }
    if scene_eq(name, b"CubeGeneralInfoTable") { return true; }
    if scene_eq(name, b"StreamGeneralInfoTable") { return true; }
    if scene_eq(name, b"ScenarioArchiveNameTable") { return true; }
    if scene_eq(name, b"ScenarioArchiveNamesInStage") { return true; }
    if scene_eq(name, b"PositionHolder") { return true; }
    if scene_eq(name, b"StageEnemyInfoHeader") { return true; }
    false
}

fn scene_is_inert(name: &[u8]) -> bool {
    if scene_eq(name, b"AmbColor") { return true; }
    if scene_starts(name, b"Cube") { return true; }
    if scene_eq(name, b"EffectColumWaterManager") { return true; }
    if scene_eq(name, b"EffectObjManager") { return true; }
    if scene_eq(name, b"ItemManager") { return true; }
    if scene_eq(name, b"Light") { return true; }
    if scene_eq(name, b"Map") { return true; }
    if scene_eq(name, b"MapObjBaseManager") { return true; }
    if scene_eq(name, b"MapObjFlagManager") { return true; }
    if scene_eq(name, b"MapObjManager") { return true; }
    if scene_eq(name, b"MapObjPoleManager") { return true; }
    if scene_eq(name, b"MapObjSoundGroup") { return true; }
    if scene_eq(name, b"MapObjWave") { return true; }
    if scene_eq(name, b"MapWireManager") { return true; }
    if scene_eq(name, b"MirrorModelManager") { return true; }
    if scene_eq(name, b"MonteMBManager") { return true; }
    if scene_eq(name, b"MonteMCManager") { return true; }
    if scene_eq(name, b"PolarSubCamera") { return true; }
    if scene_eq(name, b"Pollution") { return true; }
    if scene_eq(name, b"PakkunManager") { return true; }
    if scene_eq(name, b"BossPakkunManager") { return true; }
    if scene_eq(name, b"PoolManager") { return true; }
    if scene_eq(name, b"SunMgr") { return true; }
    if scene_eq(name, b"TelesaManager") { return true; }
    false
}

fn scene_is_telesa(name: &[u8]) -> bool {
    if scene_eq(name, b"Telesa") { return true; }
    if scene_eq(name, b"SeeTelesa") { return true; }
    if scene_eq(name, b"LoopTelesa") { return true; }
    if scene_eq(name, b"BoxTelesa") { return true; }
    if scene_eq(name, b"MarioModokiTelesa") { return true; }
    // BossTelesa is deliberately excluded until its separate scene tail is
    // verified; it uses TBossTelesaSaveLoadParams, not telesa.prm.
    false
}

pub fn scene_graph_id(bytes: &[u8; 32], len: u8) -> u16 {
    let n = len as usize;
    if n >= 2usize {
        let a = bytes[n - 2usize];
        let b = bytes[n - 1usize];
        if a >= b'0' && a <= b'9' && b >= b'0' && b <= b'9' {
            return ((a - b'0') as u16) * 10u16 + (b - b'0') as u16;
        }
    }
    let mut value: u16 = 0u16;
    let mut i: usize = 0usize;
    while i < n {
        value = value.wrapping_mul(31u16).wrapping_add(bytes[i] as u16);
        i += 1usize;
    }
    value
}

pub fn scene_enemy_type(name: &[u8]) -> u8 {
    if scene_eq(name, b"Telesa") { return 1u8; }
    if scene_eq(name, b"LoopTelesa") { return 2u8; }
    if scene_eq(name, b"BoxTelesa") { return 3u8; }
    if scene_eq(name, b"MarioModokiTelesa") { return 4u8; }
    if scene_eq(name, b"SeeTelesa") { return 15u8; }
    if scene_eq(name, b"NPCMonteMB") { return 5u8; }
    if scene_eq(name, b"NPCMonteMC") { return 6u8; }
    if scene_starts(name, b"NPC") { return 7u8; }
    if scene_eq(name, b"Koopa") { return 8u8; }
    if scene_eq(name, b"Kukku") { return 9u8; }
    if scene_eq(name, b"HamuKuri") { return 10u8; }
    if scene_eq(name, b"Gesso") { return 11u8; }
    if scene_eq(name, b"LandGesso") { return 11u8; }
    if scene_eq(name, b"SurfGesso") { return 11u8; }
    if scene_eq(name, b"StayPakkun") { return 12u8; }
    if scene_eq(name, b"Pakkun") { return 12u8; }
    if scene_eq(name, b"BossWanwan") { return 13u8; }
    if scene_eq(name, b"BossTelesa") { return 14u8; }
    0u8
}

pub fn scene_enemy_is_stay_pakkun(name: &[u8]) -> bool {
    scene_eq(name, b"StayPakkun")
}

pub fn scene_is_football(name: &[u8]) -> bool {
    scene_eq(name, b"Football") || scene_eq(name, b"football")
}
pub fn scene_enemy_passive(kind: u8) -> bool {
    kind >= 5u8 && kind <= 7u8
}

fn scene_is_counted_enemy(name: &[u8]) -> bool {
    if scene_eq(name, b"MarioModokiTelesa") { return true; }
    if scene_eq(name, b"Telesa") { return true; }
    if scene_eq(name, b"SeeTelesa") { return true; }
    if scene_eq(name, b"LoopTelesa") { return true; }
    if scene_eq(name, b"BoxTelesa") { return true; }
    if scene_eq(name, b"Koopa") { return true; }
    if scene_eq(name, b"Kukku") { return true; }
    if scene_eq(name, b"HamuKuri") { return true; }
    if scene_eq(name, b"Gesso") { return true; }
    if scene_eq(name, b"LandGesso") { return true; }
    if scene_eq(name, b"SurfGesso") { return true; }
    if scene_eq(name, b"StayPakkun") { return true; }
    if scene_eq(name, b"Pakkun") { return true; }
    if scene_eq(name, b"BossWanwan") { return true; }
    if scene_eq(name, b"BossTelesa") { return true; }
    if scene_starts(name, b"NPC") { return true; }
    false
}

const HUNDRED_COIN_SHINE_INSTANCE: [u8; 28usize] = [
    0x83u8, 0x56u8, 0x83u8, 0x83u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x81u8, 0x69u8,
    0x82u8, 0x50u8, 0x82u8, 0x4fu8, 0x82u8, 0x4fu8, 0x96u8, 0x87u8, 0x83u8, 0x52u8,
    0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x97u8, 0x70u8, 0x81u8, 0x6au8,
];

// The required scene-instance byte sequence for "赤コイン用スイッチ". The
// retail disc encodes the same label as 90 d4 83 52 ...; accept both so the
// parser works with either the required sequence or real GMSE01 scene data.
const RED_COIN_SWITCH_INSTANCE: [u8; 18usize] = [
    0x82u8, 0x6fu8, 0x82u8, 0x4bu8, 0x83u8, 0x68u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8,
    0x8fu8, 0x6au8, 0x83u8, 0x73u8, 0x83u8, 0x53u8, 0x83u8, 0x62u8,
];
const RED_COIN_SWITCH_INSTANCE_RETAIL: [u8; 18usize] = [
    0x90u8, 0xd4u8, 0x83u8, 0x52u8, 0x83u8, 0x43u8, 0x83u8, 0x93u8, 0x97u8, 0x70u8,
    0x83u8, 0x58u8, 0x83u8, 0x43u8, 0x83u8, 0x62u8, 0x83u8, 0x60u8,
];

fn scene_is_red_coin_switch(name: &[u8], instance: &[u8]) -> bool {
    if !scene_eq(name, b"RedCoinSwitch") { return false; }
    if scene_eq(instance, &RED_COIN_SWITCH_INSTANCE) { return true; }
    scene_eq(instance, &RED_COIN_SWITCH_INSTANCE_RETAIL)
}

fn hidden_coin_kind(event_id: u32) -> u8 {
    if event_id < 50u32 { return COIN_KIND_BLUE; }
    if event_id == 100u32 { return COIN_KIND_GOLD; }
    if event_id == 200u32 { return COIN_KIND_RED; }
    0xffu8
}

fn scene_kind(name: &[u8], hidden_coin: u8) -> u8 {
    if (scene_eq(name, b"WaterHitHideObj") || scene_eq(name, b"WoodBox"))
        && hidden_coin != 0u8 { return 3u8; }
    if scene_eq(name, b"Mario") { return 2u8; }
    if scene_eq(name, b"Coin") { return 3u8; }
    if scene_eq(name, b"CoinRed") { return 3u8; }
    if scene_eq(name, b"CoinBlue") { return 3u8; }
    if scene_eq(name, b"FlowerCoin") { return 3u8; }
    if scene_eq(name, b"joint_coin") { return 3u8; }
    if scene_eq(name, b"Shine") { return 4u8; }
    if scene_is_counted_enemy(name) { return 5u8; }
    1u8
}

fn reset_red_coin_switch_slots(rt: &mut StageRuntime) {
    let mut si: usize = 0usize;
    while si < 8usize {
        rt.red_coin_switch_x[si] = 0.0f32;
        rt.red_coin_switch_y[si] = 0.0f32;
        rt.red_coin_switch_z[si] = 0.0f32;
        rt.red_coin_switch_timer[si] = 0u32;
        rt.red_coin_switch_pressed[si] = false;
        rt.red_coin_switch_hidden[si] = false;
        rt.red_coin_switch_activated[si] = false;
        rt.red_coin_switch_event_id[si] = 0xffffu16;
        si += 1usize;
    }
    rt.red_coin_switch_count = 0u32;
}

fn scene_push(rt: &mut StageRuntime, meta: &SceneMeta, x: f32, y: f32, z: f32,
              rx: f32, ry: f32, rz: f32, sx: f32, sy: f32, sz: f32) {
    let mut switch_slot = 0xffffu16;
    if meta.red_coin_switch != 0u8 && rt.red_coin_switch_count < 8u32 {
        let slot = rt.red_coin_switch_count as usize;
        rt.red_coin_switch_x[slot] = x;
        rt.red_coin_switch_y[slot] = y;
        rt.red_coin_switch_z[slot] = z;
        rt.red_coin_switch_timer[slot] = meta.red_coin_switch_timer;
        rt.red_coin_switch_pressed[slot] = false;
        rt.red_coin_switch_hidden[slot] = false;
        rt.red_coin_switch_activated[slot] = false;
        rt.red_coin_switch_event_id[slot] = 0xffffu16;
        rt.red_coin_switch_count = rt.red_coin_switch_count.saturating_add(1u32);
        switch_slot = slot as u16;
    }
    if rt.scene_objects.len() < 4096usize {
        { let __push_value = SceneObj {
            x: x, y: y, z: z, rx: rx, ry: ry, rz: rz, sx: sx, sy: sy, sz: sz,
            name: meta.type_name, name_len: meta.type_name_len,
            type_key: meta.type_key, type_name_len: meta.type_name_len,
            type_name: meta.type_name,
            instance_key: meta.instance_key, instance_name_len: meta.instance_name_len,
            instance_name: meta.instance_name,
            manager_len: meta.manager_len, manager: meta.manager,
            model_len: meta.model_len, model: meta.model,
            param_name_len: meta.param_name_len, param_name: meta.param_name,
            param0: meta.param0, param1: meta.param1,
            payload_len: meta.payload_len, kind: meta.kind,
            actor: 0xffffu16,
            coin_kind: meta.coin_kind,
            coin_event: meta.coin_event,
            hidden_coin: meta.hidden_coin,
            appear_speed: meta.appear_speed,
            appear_y_speed: meta.appear_y_speed,
            hide_timer: meta.hide_timer,
            shine_event: meta.shine_event,
            hundred_coin: meta.hundred_coin,
            red_coin_switch: meta.red_coin_switch,
            red_coin_switch_timer: meta.red_coin_switch_timer,
            red_coin_switch_slot: switch_slot,
        }; let __push_at = rt.scene_objects.len(); rt.scene_objects.resize(__push_at + 1usize, __push_value.clone()); rt.scene_objects[__push_at] = __push_value; };
    }
    rt.scene_objs = rt.scene_objects.len() as u32;
    if meta.kind == 3u8 {
        if meta.hidden_coin != 0u8 {
            rt.scene_hidden_coin_objs += 1u32;
        } else {
            rt.scene_coin_objs += 1u32;
        }
    }
    if meta.kind == 4u8 {
        rt.scene_shine_objs += 1u32;
        if meta.hundred_coin != 0u8 {
            rt.scene_hundred_coin_count += 1u32;
            rt.scene_hundred_coin_event = meta.shine_event;
        }
    }
    if meta.kind == 5u8 {
        rt.scene_enemy_objs += 1u32;
        let name = &meta.type_name[0..meta.type_name_len as usize];
        if scene_eq(name, b"Kukku") { rt.scene_kukku_objs += 1u32; }
    }
}

fn scene_parse_actor(data: &[u8], p: u32, end: u32, name: &[u8],
                     meta: &mut SceneMeta, out: &mut SceneActor) -> bool {
    if p + 38u32 > end { return false; }
    out.x = scene_f32(data, p);
    out.y = scene_f32(data, p + 4u32);
    out.z = scene_f32(data, p + 8u32);
    out.rx = scene_f32(data, p + 12u32);
    out.ry = scene_f32(data, p + 16u32);
    out.rz = scene_f32(data, p + 20u32);
    out.sx = scene_f32(data, p + 24u32);
    out.sy = scene_f32(data, p + 28u32);
    out.sz = scene_f32(data, p + 32u32);
    let mut q = p + 36u32;
    let mut model_name = [0u8; 32];
    let model_str = scene_read_string(data, q, end, &mut model_name);
    meta.model_len = model_str.len;
    meta.model = model_name;
    q = model_str.next;
    if q + 4u32 > end { return false; }
    let light_count = be32d(data, q);
    q = q + 4u32;
    if light_count > 4096u32 { return false; }
    let mut tmp = [0u8; 32];
    let mut li: u32 = 0u32;
    while li < light_count {
        if q + 6u32 > end { return false; }
        q = q + 4u32;
        let light_str = scene_read_string(data, q, end, &mut tmp);
        q = light_str.next;
        li += 1u32;
    }
    if scene_eq(name, b"Mario") {
        q = scene_advance(q, 8u32, end);
    } else if scene_eq(name, b"Coin") {
        meta.coin_kind = COIN_KIND_GOLD;
        q = scene_skip_string(data, q, end);
    } else if scene_eq(name, b"CoinRed") {
        meta.coin_kind = COIN_KIND_RED;
        q = scene_skip_string(data, q, end);
    } else if scene_eq(name, b"CoinBlue") {
        meta.coin_kind = COIN_KIND_BLUE;
        q = scene_skip_string(data, q, end);
        if q + 4u32 <= end {
            meta.coin_event = be32d(data, q) as u32;
            q = q + 4u32;
        }
    } else if scene_eq(name, b"FlowerCoin") {
        // TFlowerCoin extends TCoin and only adds mCoinUnitIndex; the retail
        // reward path is the ordinary coin path, not Kukku's loose one-up.
        meta.coin_kind = COIN_KIND_GOLD;
        q = scene_skip_string(data, q, end);
        q = scene_advance(q, 4u32, end);
    } else if scene_eq(name, b"joint_coin") {
        meta.coin_kind = COIN_KIND_GOLD;
        q = scene_skip_string(data, q, end);
    } else if scene_eq(name, b"WaterHitHideObj") || scene_eq(name, b"WoodBox") {
        // THideObjBase::load and TWoodBox share the same hidden-object tail:
        // event id, appear speed, appear Y speed, and coin timer.
        q = scene_skip_string(data, q, end);
        if q + 16u32 <= end {
            meta.coin_event = be32d(data, q) as u32;
            let raw_speed = scene_f32(data, q + 4u32);
            let raw_y_speed = scene_f32(data, q + 8u32);
            let raw_timer = be32d(data, q + 12u32);
            let coin_type = hidden_coin_kind(meta.coin_event);
            if coin_type != 0xffu8 {
                meta.coin_kind = coin_type;
                meta.hidden_coin = 1u8;
                meta.appear_speed = raw_speed * 0.06f32;
                if raw_y_speed < 0.0f32 {
                    meta.appear_y_speed = 20.0f32;
                } else {
                    meta.appear_y_speed = raw_y_speed;
                }
                if raw_timer == 0u32 {
                    meta.hide_timer = 1200u32;
                } else {
                    meta.hide_timer = raw_timer * 10u32;
                }
            }
            q = q + 16u32;
        }
    } else if scene_eq(name, b"Shine") {
        let appear_str = scene_read_string(data, q, end, &mut tmp);
        q = appear_str.next;
        let event_str = scene_read_string(data, q, end, &mut tmp);
        q = event_str.next;
        if q + 4u32 <= end {
            let raw_event = be32d(data, q) as u32;
            if raw_event == 0xffffffffu32 {
                meta.shine_event = 120u32;
            } else {
                meta.shine_event = raw_event;
            }
            q = q + 4u32;
        }
        let instance = &meta.instance_name[0..meta.instance_name_len as usize];
        if scene_eq(instance, &HUNDRED_COIN_SHINE_INSTANCE) {
            meta.hundred_coin = 1u8;
        }
        q = scene_advance(q, 4u32, end);
    } else if scene_starts(name, b"NPC") {
        let mgr_str = scene_read_string(data, q, end, &mut meta.manager);
        meta.manager_len = mgr_str.len;
        q = mgr_str.next;
        let mut graph_name = [0u8; 32];
        let graph_str = scene_read_string(data, q, end, &mut graph_name);
        meta.param_name_len = graph_str.len;
        meta.param_name = graph_name;
        q = graph_str.next;
        q = scene_advance(q, 48u32, end);
    } else if scene_is_telesa(name) {
        let mgr_str = scene_read_string(data, q, end, &mut meta.manager);
        meta.manager_len = mgr_str.len;
        q = mgr_str.next;
        let mut graph_name = [0u8; 32];
        let graph_str = scene_read_string(data, q, end, &mut graph_name);
        meta.param_name_len = graph_str.len;
        meta.param_name = graph_name;
        q = graph_str.next;
        if q + 4u32 <= end {
            meta.param0 = be32d(data, q) as u32;
            q = q + 4u32;
        }
        if scene_eq(name, b"MarioModokiTelesa") && q + 4u32 <= end {
            meta.param1 = be32d(data, q) as u32;
        }
    } else if scene_eq(name, b"LiveActor") {
        let mgr_str = scene_read_string(data, q, end, &mut meta.manager);
        meta.manager_len = mgr_str.len;
        q = mgr_str.next;
    } else if scene_eq(name, b"SpineEnemy") {
        let mgr_str = scene_read_string(data, q, end, &mut meta.manager);
        meta.manager_len = mgr_str.len;
        q = mgr_str.next;
        let mut graph_name = [0u8; 32];
        let graph_str = scene_read_string(data, q, end, &mut graph_name);
        meta.param_name_len = graph_str.len;
        meta.param_name = graph_name;
        q = graph_str.next;
    } else if scene_eq(name, b"MapObjBase") {
        q = scene_skip_string(data, q, end);
    } else if scene_eq(name, b"MapObjGeneral") {
        q = scene_skip_string(data, q, end);
    } else if scene_eq(name, b"Item") {
        q = scene_skip_string(data, q, end);
    } else if scene_eq(name, b"MapStaticObj") {
        q = scene_skip_string(data, q, end);
    } else if scene_eq(name, b"RedCoinSwitch") {
        // TMapObjBase::load() consumes the individual-name string, then
        // TRedCoinSwitch::load() reads one big-endian u32 tail scalar:
        // <=0 becomes 1200 frames, otherwise the value is multiplied by ten.
        // The eight red coins, HUD timer, and demo camera are intentionally
        // deferred: they need pooled actor reuse, font/HUD, and renderer work.
        let instance = &meta.instance_name[0..meta.instance_name_len as usize];
        if scene_is_red_coin_switch(name, instance) {
            meta.red_coin_switch = 1u8;
            q = scene_skip_string(data, q, end);
            if q + 4u32 <= end {
                let raw_timer = be32d(data, q);
                // Retail reads the tail as an int and tests <= 0, so a negative
                // bit pattern must use the default too.
                if raw_timer == 0u32 || (raw_timer & 0x80000000u32) != 0u32 {
                    meta.red_coin_switch_timer = 1200u32;
                } else {
                    meta.red_coin_switch_timer = raw_timer.saturating_mul(10u32);
                }
                q = q + 4u32;
            } else {
                meta.red_coin_switch_timer = 1200u32;
            }
        } else {
            q = scene_skip_string(data, q, end);
        }
    } else if q + 2u32 <= end {
        q = scene_skip_string(data, q, end);
    }
    let _ = q;
    true
}

const MARIO_SET_INSTANCE: [u8; 16] = [
    0x83u8, 0x7du8, 0x83u8, 0x8au8, 0x83u8, 0x49u8, 0x83u8, 0x5au8,
    0x83u8, 0x62u8, 0x83u8, 0x67u8, 0x88u8, 0xcau8, 0x92u8, 0x75u8,
];

fn scene_is_mario_position(name: &[u8], instance: &[u8]) -> bool {
    scene_eq(name, b"MarioPositionObj") && scene_eq(instance, &MARIO_SET_INSTANCE)
}

// TMarioPositionObj::load reads up to eight records, each a JSUMemoryStream
// string followed by three big-endian TVec3<f32> values. Only position and the
// second vector's Y component are consumed by retail setMario().
fn scene_parse_mario_position(data: &[u8], p: u32, end: u32, rt: &mut StageRuntime) {
    let mut cursor = p;
    let mut record_count = 0u32;
    while record_count < 8u32 && end.saturating_sub(cursor) > 36u32 {
        if cursor + 2u32 > end { break; }
        let mario_name_len = be16d(data, cursor);
        cursor = cursor + 2u32;
        if cursor + mario_name_len + 36u32 > end { break; }
        cursor = cursor + mario_name_len;
        let index = record_count as usize;
        rt.mario_pos_x[index] = scene_f32(data, cursor);
        rt.mario_pos_y[index] = scene_f32(data, cursor + 4u32);
        rt.mario_pos_z[index] = scene_f32(data, cursor + 8u32);
        rt.mario_pos_yaw[index] = scene_f32(data, cursor + 16u32);
        cursor = cursor + 36u32;
        record_count += 1u32;
    }
    rt.mario_pos_count = record_count;
}

fn scene_parse_children(data: &[u8], p: u32, end: u32, rt: &mut StageRuntime, depth: u32, child_count: u32) {
    let mut q = p;
    let mut i: u32 = 0u32;
    while i < child_count && q + 8u32 <= end {
        let sz = be32d(data, q);
        if sz < 8u32 || q.saturating_add(sz) > end { break; }
        scene_parse_node(data, q, rt, depth + 1u32);
        q = q.saturating_add(sz);
        i += 1u32;
    }
}

fn scene_parse_node(data: &[u8], off: u32, rt: &mut StageRuntime, depth: u32) {
    let data_len = data.len() as u32;
    if off + 12u32 > data_len || depth > 24u32 { return; }
    let size = be32d(data, off);
    if size < 12u32 { return; }
    let end = if off + size <= data_len { off + size } else { data_len };
    let mut type_name = [0u8; 32];
    let type_str = scene_read_string(data, off + 6u32, end, &mut type_name);
    let type_len = type_str.len as usize;
    let name = &type_name[0..type_len];
    let mut p = type_str.next;
    if p + 4u32 > end { return; }
    let instance_key = be16d(data, p) as u16;
    let mut instance_name = [0u8; 32];
    let inst_str = scene_read_string(data, p + 2u32, end, &mut instance_name);
    p = inst_str.next;
    rt.scene_nodes += 1u32;
    let mut meta = SceneMeta {
        type_key: be16d(data, off + 4u32) as u16,
        type_name_len: type_str.len,
        type_name: type_name,
        instance_key: instance_key,
        instance_name_len: inst_str.len,
        instance_name: instance_name,
        manager_len: 0u8,
        manager: [0u8; 32],
        model_len: 0u8,
        model: [0u8; 32],
        param_name_len: 0u8,
        param_name: [0u8; 32],
        param0: 0u32,
        param1: 0u32,
        payload_len: end.saturating_sub(p),
        kind: 0u8,
        coin_kind: COIN_KIND_GOLD,
        coin_event: 0u32,
        hidden_coin: 0u8,
        appear_speed: 0.0f32,
        appear_y_speed: 0.0f32,
        hide_timer: 0u32,
        shine_event: 0xffffu32,
        hundred_coin: 0u8,
        red_coin_switch: 0u8,
        red_coin_switch_timer: 0u32,
        red_coin_switch_slot: 0xffffu16,
    };
    if scene_is_mario_position(name, &instance_name[0..inst_str.len as usize]) {
        scene_parse_mario_position(data, p, end, rt);
        return;
    }
    if scene_is_container(name) {
        rt.scene_groups += 1u32;
        let child_count: u32;
        if scene_eq(name, b"MarScene") || scene_eq(name, b"SmJ3DScn") {
            if p + 4u32 > end { return; }
            let light_count = be32d(data, p);
            p = p + 4u32;
            let mut li: u32 = 0u32;
            while li < light_count && p + 6u32 <= end {
                p = scene_skip_string(data, p + 4u32, end);
                li += 1u32;
            }
            if p + 4u32 > end { return; }
            child_count = be32d(data, p);
            p = p + 4u32;
        } else if scene_eq(name, b"IdxGroup") {
            if p + 8u32 > end { return; }
            child_count = be32d(data, p + 4u32);
            p = p + 8u32;
        } else {
            if p + 4u32 > end { return; }
            child_count = be32d(data, p);
            p = p + 4u32;
        }
        scene_parse_children(data, p, end, rt, depth + 1u32, child_count);
        return;
    }
    rt.scene_leaves += 1u32;
    rt.scene_xform += 1u32;
    let mut actor = SceneActor {
        x: 0.0f32, y: 0.0f32, z: 0.0f32,
        rx: 0.0f32, ry: 0.0f32, rz: 0.0f32,
        sx: 1.0f32, sy: 1.0f32, sz: 1.0f32,
    };
    if !scene_is_inert(name) && scene_parse_actor(data, p, end, name, &mut meta, &mut actor) {
        meta.kind = scene_kind(name, meta.hidden_coin);
        scene_push(rt, &meta, actor.x, actor.y, actor.z,
                   actor.rx, actor.ry, actor.rz, actor.sx, actor.sy, actor.sz);
        if scene_eq(name, b"Mario") && rt.scene_spawn_found == 0u32 {
            rt.scene_spawn_found = 1u32;
            rt.scene_spawn_x = actor.x as i32;
            rt.scene_spawn_y = actor.y as i32;
            rt.scene_spawn_z = actor.z as i32;
            rt.spawn_x = actor.x as i32;
            rt.spawn_y = actor.y as i32;
            rt.spawn_z = actor.z as i32;
        }
    } else {
        meta.kind = 0u8;
        scene_push(rt, &meta, 0.0f32, 0.0f32, 0.0f32,
                   0.0f32, 0.0f32, 0.0f32, 1.0f32, 1.0f32, 1.0f32);
    }
}

fn scene_start_off(data: &[u8]) -> u32 {
    let len = data.len() as u32;
    let l0 = be32d(data, 0u32);
    if l0 >= 12u32 && l0 <= len { return 0u32; }
    if len >= 0x24u32 {
        let l20 = be32d(data, 0x20u32);
        if l20 >= 12u32 && l20 <= len.saturating_sub(0x20u32) { return 0x20u32; }
    }
    0u32
}

struct TableNode {
    pub end: u32,
    pub type_name: [u8; 32],
    pub type_len: u8,
    pub instance_key: u16,
    pub instance_name: [u8; 32],
    pub instance_len: u8,
    pub payload: u32,
}

const START_AFTER_CAMERA_SJIS: [u8; 12] = [
    0x8a, 0x4a, 0x8e, 0x6e, 0x8c, 0xe3, 0x83, 0x4a, 0x83, 0x81, 0x83, 0x89,
];

fn tables_read_node(data: &[u8], off: u32, limit: u32) -> Option<TableNode> {
    if off + 12u32 > limit { return None; }
    let size = be32d(data, off);
    if size < 12u32 || off + size > limit { return None; }
    let end = off + size;
    let mut type_name = [0u8; 32];
    let type_str = scene_read_string(data, off + 6u32, end, &mut type_name);
    let mut cursor = type_str.next;
    if cursor + 4u32 > end { return None; }
    let instance_key = be16d(data, cursor) as u16;
    let mut instance_name = [0u8; 32];
    let inst_str = scene_read_string(data, cursor + 2u32, end, &mut instance_name);
    Some(TableNode {
        end: end,
        type_name: type_name,
        type_len: type_str.len,
        instance_key: instance_key,
        instance_name: instance_name,
        instance_len: inst_str.len,
        payload: inst_str.next,
    })
}

// Retail TNameRefAryT<TStageEventInfo>: after the common node header a u32
// child count is followed by one StageEventInfo node per child. The child's
// zero-based index is the retail event ID. Only unk14 is used by retail to
// resolve the scene object; the other five strings and unkC are metadata.
fn parse_event_table(data: &[u8], table: &TableNode, rt: &mut StageRuntime) {
    if table.payload + 4u32 > table.end { return; }
    let child_count = be32d(data, table.payload);
    let mut cursor = table.payload + 4u32;
    let mut ci: u32 = 0u32;
    let mut record_index: u32 = 0u32;
    while ci < child_count && cursor + 12u32 <= table.end {
        let child = match tables_read_node(data, cursor, table.end) {
            Some(value) => value,
            None => return,
        };
        let type_len = child.type_len as usize;
        if type_len == 14usize && scene_eq(&child.type_name[0..type_len], b"StageEventInfo")
            && record_index < 32u32 && child.payload + 4u32 <= child.end
        {
            let slot = record_index as usize;
            rt.event_table_unk_c[slot] = be32d(data, child.payload);
            rt.event_table_table_index[slot] = record_index as u16;
            let mut q = child.payload + 4u32;
            let mut si: usize = 0usize;
            while si < 6usize {
                let field = scene_read_string(data, q, child.end, &mut rt.event_table_strings[slot][si]);
                rt.event_table_string_lens[slot][si] = field.len;
                q = field.next;
                si += 1usize;
            }
            let mut ti: usize = 0usize;
            while q < child.end && ti < 8usize {
                rt.event_table_trailing[slot][ti] = b8d(data, q);
                ti += 1usize;
                q += 1u32;
            }
            rt.event_table_trailing_len[slot] = ti as u8;
            rt.event_table_count = record_index.saturating_add(1u32);
            record_index += 1u32;
        }
        cursor = child.end;
        ci += 1u32;
    }
}

fn table_clamp(value: f32, low_bound: f32, high_bound: f32) -> f32 {
    if value < low_bound { return low_bound; }
    if value > high_bound { return high_bound; }
    value
}

fn table_wrap_radians(value: f32) -> f32 {
    let mut result = value;
    while result > 3.14159265f32 { result = result - 6.2831853f32; }
    while result <= -3.14159265f32 { result = result + 6.2831853f32; }
    result
}

fn parse_camera_map_tool_table(data: &[u8], table: &TableNode, rt: &mut StageRuntime) {
    if table.payload + 4u32 > table.end { return; }
    let child_count = be32d(data, table.payload);
    let mut cursor = table.payload + 4u32;
    let mut ci: u32 = 0u32;
    while ci < child_count && cursor + 12u32 <= table.end {
        let child = match tables_read_node(data, cursor, table.end) {
            Some(value) => value,
            None => return,
        };
        let type_len = child.type_len as usize;
        if type_len == 13usize && scene_eq(&child.type_name[0..type_len], b"CameraMapInfo") {
            let camera_name_len = child.instance_len as usize;
            let expected_key = crate::prm::keycode(&child.instance_name[0..camera_name_len]);
            let mut prefix_ok = camera_name_len == 13usize;
            let mut pi: usize = 0usize;
            while prefix_ok && pi < 12usize {
                if child.instance_name[pi] != START_AFTER_CAMERA_SJIS[pi] { prefix_ok = false; }
                pi += 1usize;
            }
            let digit = child.instance_name[12];
            if prefix_ok && camera_name_len == 13usize && digit >= 0x30u8 && digit <= 0x38u8
                && child.instance_key == expected_key && child.payload + 36u32 <= child.end
            {
                let pitch_ratio = table_clamp(scene_f32(data, child.payload + 4u32), 0.0f32, 1.0f32);
                let yaw_deg = scene_f32(data, child.payload + 16u32);
                let yaw = table_wrap_radians((yaw_deg - 180.0f32) * 0.0174532925f32);
                let slot = (digit - 0x30u8) as usize;
                rt.start_after_valid[slot] = 1u32;
                rt.start_after_pitch_ratio[slot] = pitch_ratio;
                rt.start_after_yaw[slot] = yaw;
            }
        }
        cursor = child.end;
        ci += 1u32;
    }
}

fn load_tables(data: &[u8], rt: &mut StageRuntime) {
    let start = scene_start_off(data);
    rt.event_table_count = 0u32;
    let root = match tables_read_node(data, start, data.len() as u32) {
        Some(value) => value,
        None => return,
    };
    let root_len = root.type_len as usize;
    if !scene_eq(&root.type_name[0..root_len], b"NameRefGrp") { return; }
    if root.payload + 4u32 > root.end { return; }
    let child_count = be32d(data, root.payload);
    let mut cursor = root.payload + 4u32;
    let mut ci: u32 = 0u32;
    while ci < child_count && cursor + 12u32 <= root.end {
        let child = match tables_read_node(data, cursor, root.end) {
            Some(value) => value,
            None => return,
        };
        let type_len = child.type_len as usize;
        if type_len == 18usize && scene_eq(&child.type_name[0..type_len], b"CameraMapToolTable") {
            parse_camera_map_tool_table(data, &child, rt);
        }
        if type_len == 10usize && scene_eq(&child.type_name[0..type_len], b"EventTable") {
            parse_event_table(data, &child, rt);
        }
        cursor = child.end;
        ci += 1u32;
    }
}

// Mimics the retail MarDirectorSetup2 link step after both scene.bin and
// tables.bin have been parsed. Only an exact unk14 -> instance_name byte match
// resolves a record; unresolved records keep their 0xffff event ID. This does
// not write back into scene objects, so serialized scene Shine IDs stay
// authoritative.
fn resolve_event_table(rt: &mut StageRuntime) {
    let mut ei: usize = 0usize;
    while ei < rt.event_table_count as usize && ei < 32usize {
        let target_len = rt.event_table_string_lens[ei][1] as usize;
        if target_len > 0usize {
            let mut oi: usize = 0usize;
            while oi < rt.scene_objects.len() {
                let object = &rt.scene_objects[oi];
                if object.instance_name_len as usize == target_len {
                    let mut bi: usize = 0usize;
                    let mut names_equal_local = true;
                    while bi < target_len {
                        if rt.event_table_strings[ei][1][bi] != object.instance_name[bi] {
                            names_equal_local = false;
                            break;
                        }
                        bi += 1usize;
                    }
                    if names_equal_local {
                        rt.event_table_resolved_objects[ei] = oi as u16;
                        rt.event_table_event_ids[ei] = rt.event_table_table_index[ei];
                        let switch_slot = rt.scene_objects[oi].red_coin_switch_slot as usize;
                        if rt.scene_objects[oi].red_coin_switch != 0u8 && switch_slot < 8usize {
                            rt.red_coin_switch_event_id[switch_slot] = rt.event_table_event_ids[ei];
                        }
                        break;
                    }
                }
                oi += 1usize;
            }
        }
        ei += 1usize;
    }
}

pub fn event_table_record_count(rt: &StageRuntime) -> u32 { rt.event_table_count }
pub fn event_table_event_id(rt: &StageRuntime, index: usize) -> u16 {
    if index >= 32usize || index >= rt.event_table_count as usize { return 0xffffu16; }
    rt.event_table_event_ids[index]
}
pub fn event_table_resolved_object(rt: &StageRuntime, index: usize) -> u16 {
    if index >= 32usize || index >= rt.event_table_count as usize { return 0xffffu16; }
    rt.event_table_resolved_objects[index]
}
pub fn event_table_target_bytes(rt: &StageRuntime, index: usize) -> Option<&[u8; 32usize]> {
    if index >= 32usize || index >= rt.event_table_count as usize { return None; }
    Some(&rt.event_table_strings[index][1])
}
pub fn event_table_target_len(rt: &StageRuntime, index: usize) -> u8 {
    if index >= 32usize || index >= rt.event_table_count as usize { return 0u8; }
    rt.event_table_string_lens[index][1]
}

pub fn red_coin_switch_count(rt: &StageRuntime) -> u32 { rt.red_coin_switch_count }
pub fn red_coin_switch_timer(rt: &StageRuntime, index: usize) -> u32 {
    if index >= 8usize || index >= rt.red_coin_switch_count as usize { return 0u32; }
    rt.red_coin_switch_timer[index]
}
pub fn red_coin_switch_position(rt: &StageRuntime, index: usize) -> Option<(f32, f32, f32)> {
    if index >= 8usize || index >= rt.red_coin_switch_count as usize { return None; }
    Some((rt.red_coin_switch_x[index], rt.red_coin_switch_y[index], rt.red_coin_switch_z[index]))
}
pub fn red_coin_switch_pressed(rt: &StageRuntime, index: usize) -> bool {
    if index >= 8usize || index >= rt.red_coin_switch_count as usize { return false; }
    rt.red_coin_switch_pressed[index]
}
pub fn red_coin_switch_hidden(rt: &StageRuntime, index: usize) -> bool {
    if index >= 8usize || index >= rt.red_coin_switch_count as usize { return false; }
    rt.red_coin_switch_hidden[index]
}
pub fn red_coin_switch_activated(rt: &StageRuntime, index: usize) -> bool {
    if index >= 8usize || index >= rt.red_coin_switch_count as usize { return false; }
    rt.red_coin_switch_activated[index]
}
pub fn red_coin_switch_event_id(rt: &StageRuntime, index: usize) -> u16 {
    if index >= 8usize || index >= rt.red_coin_switch_count as usize { return 0xffffu16; }
    rt.red_coin_switch_event_id[index]
}
// Mimics the observed hip-drop result: pressed/activated state plus the timer
// that the event builtin would read. The builtin itself is not executed here.
pub fn red_coin_switch_press(rt: &mut StageRuntime, index: usize) -> u32 {
    if index >= 8usize || index >= rt.red_coin_switch_count as usize { return 0u32; }
    rt.red_coin_switch_pressed[index] = true;
    rt.red_coin_switch_hidden[index] = false;
    rt.red_coin_switch_activated[index] = true;
    rt.red_coin_switch_timer[index]
}

fn load_scene(data: &[u8], rt: &mut StageRuntime) {
    let len = data.len() as u32;
    if len < 0x20u32 { return; }
    rt.scene_objects.clear();
    rt.scene_objs = 0u32;
    rt.scene_spawn_found = 0u32;
    rt.scene_spawn_x = 0i32;
    rt.scene_spawn_y = 0i32;
    rt.scene_spawn_z = 0i32;
    rt.spawn_x = 0i32;
    rt.spawn_y = 0i32;
    rt.spawn_z = 0i32;
    rt.mario_pos_count = 0u32;
    rt.scene_nodes = 0u32;
    rt.scene_groups = 0u32;
    rt.scene_leaves = 0u32;
    rt.scene_xform = 0u32;
    rt.scene_coin_objs = 0u32;
    rt.scene_hidden_coin_objs = 0u32;
    rt.scene_shine_objs = 0u32;
    rt.scene_shine_event = 0xffffu32;
    rt.scene_hundred_coin_event = 0xffffu32;
    rt.scene_hundred_coin_count = 0u32;
    rt.scene_enemy_objs = 0u32;
    reset_red_coin_switch_slots(rt);
    let start = scene_start_off(data);
    scene_parse_node(data, start, rt, 0u32);
}

pub fn load_scene_data(data: &[u8]) -> StageRuntime {
    let mut rt = default_runtime();
    load_scene(data, &mut rt);
    rt
}
