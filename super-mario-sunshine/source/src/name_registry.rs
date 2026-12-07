// Bounded name/handle registry for director-script object resolution.
//
// Retail `TNameRefGen::search()` resolves a script argument by exact instance
// name or by an integer object handle. The native port already parses every
// `scene.bin` object into `StageRuntime.scene_objects`; this module keeps a
// fixed-capacity index over those bytes so SPCB builtins can resolve names
// without host services, dynamic registries, or bundled assets.

const NAME_REGISTRY_CAP: usize = 512usize;
const NAME_REGISTRY_NAME_LEN: usize = 32usize;

pub const NAME_REGISTRY_SOURCE_NONE: u8 = 0u8;
pub const NAME_REGISTRY_SOURCE_INSTANCE: u8 = 1u8;
pub const NAME_REGISTRY_SOURCE_TYPE: u8 = 2u8;
pub const NAME_REGISTRY_SOURCE_DYNAMIC: u8 = 3u8;

// Guest-side shadows of the retail `TLiveActor::mLiveFlag` bits used by
// director scripts. These are values, not raw retail object pointers.
pub const NAME_REGISTRY_LIVE_FLAG_DEAD: u32 = 0x1u32;
pub const NAME_REGISTRY_LIVE_FLAG_HIDDEN: u32 = 0x2u32;
pub const NAME_REGISTRY_LIVE_FLAG_CLIPPED_OUT: u32 = 0x4u32;
pub const NAME_REGISTRY_LIVE_FLAG_DONT_TALK: u32 = 0x10000u32;
pub const NAME_REGISTRY_LIVE_FLAG_TALK_REQUESTED: u32 = 0x40000u32;
pub const NAME_REGISTRY_HIT_FILTER_NO_COLLISION: u32 = 0x1u32;
// Retail ACTOR_TYPE_NPC_DUMMY is HIT_CATEGORY_NPC | 0x1C, or 0x400001C.
// StageRuntime reads SceneObj.type_key as be16 at scene-node offset +4, so
// only the exact low 16 bits are guest-observable here. Full 32-bit actor
// pointer/hit-category identity remains host-blocked.
pub const NAME_REGISTRY_NPC_DUMMY_TYPE_LOW: u16 = 0x001cu16;
pub const NAME_REGISTRY_NPC_TALK_FORBID_COUNT: u16 = 120u16;

// Exact Shift-JIS retail name used by director scripts for the player actor.
pub const NAME_REGISTRY_MARIO_NAME: [u8; 6usize] = [
    0x83u8, 0x6du8, 0x83u8, 0x8au8, 0x83u8, 0x4fu8,
];
// Exact Shift-JIS name of the retail dummy NPC used by
// `__forceStartTalkExceptNpc`: ダミーＮＰＣ.
pub const NAME_REGISTRY_DUMMY_NPC_NAME: [u8; 12usize] = [
    0x83u8, 0x5fu8, 0x83u8, 0x7eu8, 0x81u8, 0x5bu8,
    0x82u8, 0x6du8, 0x82u8, 0x6fu8, 0x82u8, 0x62u8,
];

pub struct NameRegistryEntry {
    pub name: [u8; NAME_REGISTRY_NAME_LEN],
    pub name_len: u8,
    pub source: u8,
    pub handle: u32,
    pub scene_index: u16,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub actor_type: u16,
    pub live_flags: u32,
    pub hit_filter: u32,
    // Guest-side transform/state shadows. No retail pointers are stored.
    pub rotation_y: f32,
    pub talk_forbid_count: u16,
    pub dummy_connect_handle: u32,
}

impl Clone for NameRegistryEntry {
    fn clone(&self) -> NameRegistryEntry {
        NameRegistryEntry {
            name: self.name,
            name_len: self.name_len,
            source: self.source,
            handle: self.handle,
            scene_index: self.scene_index,
            x: self.x,
            y: self.y,
            z: self.z,
            actor_type: self.actor_type,
            live_flags: self.live_flags,
            hit_filter: self.hit_filter,
            rotation_y: self.rotation_y,
            talk_forbid_count: self.talk_forbid_count,
            dummy_connect_handle: self.dummy_connect_handle,
        }
    }
}

pub struct NameRegistry {
    pub count: usize,
    pub entries: Vec<NameRegistryEntry>,
}

fn name_registry_empty_entry() -> NameRegistryEntry {
    NameRegistryEntry {
        name: [0u8; NAME_REGISTRY_NAME_LEN],
        name_len: 0u8,
        source: NAME_REGISTRY_SOURCE_NONE,
        handle: 0u32,
        scene_index: 0xffffu16,
        x: 0.0f32,
        y: 0.0f32,
        z: 0.0f32,
        actor_type: 0u16,
        live_flags: 0u32,
        hit_filter: 0u32,
        rotation_y: 0.0f32,
        talk_forbid_count: 0u16,
        dummy_connect_handle: 0u32,
    }
}

pub fn name_registry_create() -> NameRegistry {
    let mut entries = Vec::with_capacity(NAME_REGISTRY_CAP);
    entries.resize(NAME_REGISTRY_CAP, name_registry_empty_entry());
    NameRegistry {
        count: 0usize,
        entries: entries,
    }
}

fn name_registry_push_name(
    registry: &mut NameRegistry,
    name: &[u8; NAME_REGISTRY_NAME_LEN],
    stored_name_len: u8,
    source: u8,
    scene_index: u16,
    x: f32,
    y: f32,
    z: f32,
    rotation_y: f32,
    actor_type: u16,
) -> bool {
    if registry.count >= NAME_REGISTRY_CAP
        || stored_name_len == 0u8
        || stored_name_len as usize > NAME_REGISTRY_NAME_LEN
    {
        return false;
    }
    let mut at = 0usize;
    while at < stored_name_len as usize {
        registry.entries[registry.count].name[at] = name[at];
        at += 1usize;
    }
    registry.entries[registry.count].name_len = stored_name_len;
    registry.entries[registry.count].source = source;
    registry.entries[registry.count].handle = (registry.count + 1usize) as u32;
    registry.entries[registry.count].scene_index = scene_index;
    registry.entries[registry.count].x = x;
    registry.entries[registry.count].y = y;
    registry.entries[registry.count].z = z;
    registry.entries[registry.count].rotation_y = rotation_y;
    registry.entries[registry.count].actor_type = actor_type;
    registry.entries[registry.count].live_flags = 0u32;
    registry.entries[registry.count].hit_filter = 0u32;
    registry.entries[registry.count].talk_forbid_count = 0u16;
    registry.entries[registry.count].dummy_connect_handle = 0u32;
    registry.count += 1usize;
    true
}

pub fn name_registry_from_stage(rt: &crate::stage::StageRuntime) -> NameRegistry {
    let mut registry = name_registry_create();
    let mut index = 0usize;
    while index < rt.scene_objects.len() && registry.count + 3usize <= NAME_REGISTRY_CAP {
        let object = &rt.scene_objects[index];
        let stored_index = if index > 0xfffeusize {
            0xfffeu16
        } else {
            index as u16
        };
        name_registry_push_name(
            &mut registry,
            &object.instance_name,
            object.instance_name_len,
            NAME_REGISTRY_SOURCE_INSTANCE,
            stored_index,
            object.x,
            object.y,
            object.z,
            object.ry,
            object.type_key,
        );
        name_registry_push_name(
            &mut registry,
            &object.type_name,
            object.type_name_len,
            NAME_REGISTRY_SOURCE_TYPE,
            stored_index,
            object.x,
            object.y,
            object.z,
            object.ry,
            object.type_key,
        );
        // Retail director scripts address Shine objects by their Japanese
        // display/model string (for example the manievent setEventID target).
        name_registry_push_name(
            &mut registry,
            &object.model,
            object.model_len,
            NAME_REGISTRY_SOURCE_DYNAMIC,
            stored_index,
            object.x,
            object.y,
            object.z,
            object.ry,
            object.type_key,
        );
        index += 1usize;
    }
    if registry.count + 1usize <= NAME_REGISTRY_CAP {
        let mut mario_name = [0u8; NAME_REGISTRY_NAME_LEN];
        let mut at = 0usize;
        while at < NAME_REGISTRY_MARIO_NAME.len() {
            mario_name[at] = NAME_REGISTRY_MARIO_NAME[at];
            at += 1usize;
        }
        name_registry_push_name(
            &mut registry,
            &mario_name,
            NAME_REGISTRY_MARIO_NAME.len() as u8,
            NAME_REGISTRY_SOURCE_DYNAMIC,
            0xffffu16,
            0.0f32,
            0.0f32,
            0.0f32,
            0.0f32,
            0u16,
        );
    }
    if registry.count + 1usize <= NAME_REGISTRY_CAP {
        let mut dummy_name = [0u8; NAME_REGISTRY_NAME_LEN];
        let mut at = 0usize;
        while at < NAME_REGISTRY_DUMMY_NPC_NAME.len() {
            dummy_name[at] = NAME_REGISTRY_DUMMY_NPC_NAME[at];
            at += 1usize;
        }
        name_registry_push_name(
            &mut registry,
            &dummy_name,
            NAME_REGISTRY_DUMMY_NPC_NAME.len() as u8,
            NAME_REGISTRY_SOURCE_DYNAMIC,
            0xffffu16,
            0.0f32,
            0.0f32,
            0.0f32,
            0.0f32,
            NAME_REGISTRY_NPC_DUMMY_TYPE_LOW,
        );
    }
    registry
}

fn name_registry_same_name(entry: &NameRegistryEntry, name: &[u8]) -> bool {
    let len = entry.name_len as usize;
    if len == 0usize || len != name.len() {
        return false;
    }
    let mut at = 0usize;
    while at < len {
        if entry.name[at] != name[at] {
            return false;
        }
        at += 1usize;
    }
    true
}

pub fn name_registry_resolve_name(registry: &NameRegistry, name: &[u8]) -> Option<usize> {
    let mut at = 0usize;
    while at < registry.count {
        if name_registry_same_name(&registry.entries[at], name) {
            return Some(at);
        }
        at += 1usize;
    }
    None
}

pub fn name_registry_resolve_handle(registry: &NameRegistry, handle: u32) -> Option<usize> {
    if handle == 0u32 {
        return None;
    }
    let mut at = 0usize;
    while at < registry.count {
        if registry.entries[at].handle == handle {
            return Some(at);
        }
        at += 1usize;
    }
    None
}

pub fn name_registry_set_handle(
    registry: &mut NameRegistry,
    index: usize,
    handle: u32,
) -> bool {
    if index >= registry.count {
        return false;
    }
    registry.entries[index].handle = handle;
    true
}

pub fn name_registry_scene_index(registry: &NameRegistry, index: usize) -> Option<u16> {
    if index >= registry.count || registry.entries[index].scene_index == 0xffffu16 {
        None
    } else {
        Some(registry.entries[index].scene_index)
    }
}

pub fn name_registry_entry_source(registry: &NameRegistry, index: usize) -> u8 {
    if index >= registry.count {
        NAME_REGISTRY_SOURCE_NONE
    } else {
        registry.entries[index].source
    }
}

pub fn name_registry_entry_name(registry: &NameRegistry, index: usize) -> &[u8] {
    if index >= registry.count {
        &[]
    } else {
        let len = registry.entries[index].name_len as usize;
        &registry.entries[index].name[0..len]
    }
}

pub fn name_registry_set_position(
    registry: &mut NameRegistry,
    index: usize,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    if index >= registry.count {
        return false;
    }
    registry.entries[index].x = x;
    registry.entries[index].y = y;
    registry.entries[index].z = z;
    true
}

pub fn name_registry_position(registry: &NameRegistry, index: usize) -> Option<(f32, f32, f32)> {
    if index >= registry.count {
        None
    } else {
        Some((registry.entries[index].x, registry.entries[index].y, registry.entries[index].z))
    }
}

pub fn name_registry_actor_type(registry: &NameRegistry, index: usize) -> u16 {
    if index >= registry.count {
        0u16
    } else {
        registry.entries[index].actor_type
    }
}

// Exact-name lookup prefers the synthetic dynamic dummy entry so a scene
// object that merely shares the name cannot shadow the resident dummy NPC.
// This is bounded name/source matching, never pointer identity.
pub fn name_registry_dummy_index(registry: &NameRegistry) -> Option<usize> {
    let mut at = 0usize;
    while at < registry.count {
        let entry = &registry.entries[at];
        if entry.source == NAME_REGISTRY_SOURCE_DYNAMIC
            && entry.scene_index == 0xffffu16
            && name_registry_same_name(entry, &NAME_REGISTRY_DUMMY_NPC_NAME[0usize..])
        {
            return Some(at);
        }
        at += 1usize;
    }
    at = 0usize;
    while at < registry.count {
        if name_registry_same_name(&registry.entries[at], &NAME_REGISTRY_DUMMY_NPC_NAME[0usize..]) {
            return Some(at);
        }
        at += 1usize;
    }
    None
}

pub fn name_registry_rotation_y(registry: &NameRegistry, index: usize) -> Option<f32> {
    if index >= registry.count {
        None
    } else {
        Some(registry.entries[index].rotation_y)
    }
}

pub fn name_registry_set_rotation_y(
    registry: &mut NameRegistry,
    index: usize,
    rotation_y: f32,
) -> bool {
    if index >= registry.count {
        return false;
    }
    registry.entries[index].rotation_y = rotation_y;
    true
}

pub fn name_registry_talk_forbid_count(registry: &NameRegistry, index: usize) -> u16 {
    if index >= registry.count {
        0u16
    } else {
        registry.entries[index].talk_forbid_count
    }
}

pub fn name_registry_set_talk_forbid_count(
    registry: &mut NameRegistry,
    index: usize,
    talk_forbid_count: u16,
) -> bool {
    if index >= registry.count {
        return false;
    }
    registry.entries[index].talk_forbid_count = talk_forbid_count;
    true
}

pub fn name_registry_dummy_connect_handle(registry: &NameRegistry, index: usize) -> u32 {
    if index >= registry.count {
        0u32
    } else {
        registry.entries[index].dummy_connect_handle
    }
}

pub fn name_registry_set_dummy_connect_handle(
    registry: &mut NameRegistry,
    index: usize,
    handle: u32,
) -> bool {
    if index >= registry.count {
        return false;
    }
    registry.entries[index].dummy_connect_handle = handle;
    true
}

pub fn name_registry_live_flags(registry: &NameRegistry, index: usize) -> u32 {
    if index >= registry.count {
        0u32
    } else {
        registry.entries[index].live_flags
    }
}

pub fn name_registry_hit_filter(registry: &NameRegistry, index: usize) -> u32 {
    if index >= registry.count {
        0u32
    } else {
        registry.entries[index].hit_filter
    }
}

pub fn name_registry_set_live_flag(
    registry: &mut NameRegistry,
    index: usize,
    mask: u32,
    enabled: bool,
) -> bool {
    if index >= registry.count {
        return false;
    }
    if enabled {
        registry.entries[index].live_flags |= mask;
    } else {
        registry.entries[index].live_flags &= !mask;
    }
    true
}

pub fn name_registry_set_hit_filter(
    registry: &mut NameRegistry,
    index: usize,
    enabled: bool,
) -> bool {
    if index >= registry.count {
        return false;
    }
    if enabled {
        registry.entries[index].hit_filter |= NAME_REGISTRY_HIT_FILTER_NO_COLLISION;
    } else {
        registry.entries[index].hit_filter &= !NAME_REGISTRY_HIT_FILTER_NO_COLLISION;
    }
    true
}
