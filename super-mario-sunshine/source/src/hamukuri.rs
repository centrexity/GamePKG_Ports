pub const HAMU_SERIAL_SLOTS: usize = 64usize;
pub const HAMU_SEARCH_SLOTS: usize = 64usize;

pub struct HamuKuriManagerState {
    pub serial_timer: i32,
    pub wall_die: [bool; HAMU_SERIAL_SLOTS],
    pub crash_ready: [bool; HAMU_SERIAL_SLOTS],
    pub jitabata: [bool; HAMU_SERIAL_SLOTS],
    pub x: [f32; HAMU_SERIAL_SLOTS],
    pub y: [f32; HAMU_SERIAL_SLOTS],
    pub z: [f32; HAMU_SERIAL_SLOTS],
    pub search_timer: [i32; HAMU_SERIAL_SLOTS],
    pub search_target: [u16; HAMU_SERIAL_SLOTS],
    pub search_goal_x: [f32; HAMU_SERIAL_SLOTS],
    pub search_goal_y: [f32; HAMU_SERIAL_SLOTS],
    pub search_goal_z: [f32; HAMU_SERIAL_SLOTS],
    pub candidates: HamuSearchTargetList,
}

impl Clone for HamuKuriManagerState {
    fn clone(&self) -> HamuKuriManagerState {
        HamuKuriManagerState {
            serial_timer: self.serial_timer,
            wall_die: self.wall_die,
            crash_ready: self.crash_ready,
            jitabata: self.jitabata,
            x: self.x,
            y: self.y,
            z: self.z,
            search_timer: self.search_timer,
            search_target: self.search_target,
            search_goal_x: self.search_goal_x,
            search_goal_y: self.search_goal_y,
            search_goal_z: self.search_goal_z,
            candidates: self.candidates,
        }
    }
}
impl Copy for HamuKuriManagerState {}

pub struct HamuSerialSpawn {
    pub spawn: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Clone for HamuSerialSpawn {
    fn clone(&self) -> HamuSerialSpawn {
        HamuSerialSpawn {
            spawn: self.spawn,
            x: self.x,
            y: self.y,
            z: self.z,
        }
    }
}
impl Copy for HamuSerialSpawn {}

pub struct HamuSerialKill {
    pub spawn: u32,
    pub killed_count: u32,
    pub killed: [bool; HAMU_SERIAL_SLOTS],
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Clone for HamuSerialKill {
    fn clone(&self) -> HamuSerialKill {
        HamuSerialKill {
            spawn: self.spawn,
            killed_count: self.killed_count,
            killed: self.killed,
            x: self.x,
            y: self.y,
            z: self.z,
        }
    }
}
impl Copy for HamuSerialKill {}

pub struct HamuSearchTarget {
    pub active: bool,
    pub grounded: bool,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Clone for HamuSearchTarget {
    fn clone(&self) -> HamuSearchTarget {
        HamuSearchTarget {
            active: self.active,
            grounded: self.grounded,
            x: self.x,
            y: self.y,
            z: self.z,
        }
    }
}
impl Copy for HamuSearchTarget {}

pub struct HamuSearchTargetList {
    pub count: usize,
    pub targets: [HamuSearchTarget; HAMU_SEARCH_SLOTS],
}

impl Clone for HamuSearchTargetList {
    fn clone(&self) -> HamuSearchTargetList {
        HamuSearchTargetList {
            count: self.count,
            targets: self.targets,
        }
    }
}
impl Copy for HamuSearchTargetList {}

pub struct HamuSearchResult {
    pub acquired: u32,
    pub target: u16,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Clone for HamuSearchResult {
    fn clone(&self) -> HamuSearchResult {
        HamuSearchResult {
            acquired: self.acquired,
            target: self.target,
            x: self.x,
            y: self.y,
            z: self.z,
        }
    }
}
impl Copy for HamuSearchResult {}

pub fn hamu_search_target_list_create() -> HamuSearchTargetList {
    let blank_target = HamuSearchTarget {
        active: false,
        grounded: false,
        x: 0.0f32,
        y: 0.0f32,
        z: 0.0f32,
    };
    HamuSearchTargetList {
        count: 0usize,
        targets: [blank_target; HAMU_SEARCH_SLOTS],
    }
}

pub fn hamu_search_result_empty() -> HamuSearchResult {
    HamuSearchResult {
        acquired: 0u32,
        target: 0xffffu16,
        x: 0.0f32,
        y: 0.0f32,
        z: 0.0f32,
    }
}

pub fn hamu_search_target_add(
    list: &mut HamuSearchTargetList,
    active: bool,
    grounded: bool,
    x: f32,
    y: f32,
    z: f32,
) {
    if list.count >= HAMU_SEARCH_SLOTS {
        return;
    }
    let slot = list.count;
    list.targets[slot] = HamuSearchTarget {
        active: active,
        grounded: grounded,
        x: x,
        y: y,
        z: z,
    };
    list.count = list.count.saturating_add(1usize);
}

pub fn hamu_serial_state_create() -> HamuKuriManagerState {
    HamuKuriManagerState {
        serial_timer: 0i32,
        wall_die: [false; HAMU_SERIAL_SLOTS],
        crash_ready: [false; HAMU_SERIAL_SLOTS],
        jitabata: [false; HAMU_SERIAL_SLOTS],
        x: [0.0f32; HAMU_SERIAL_SLOTS],
        y: [0.0f32; HAMU_SERIAL_SLOTS],
        z: [0.0f32; HAMU_SERIAL_SLOTS],
        search_timer: [0i32; HAMU_SERIAL_SLOTS],
        search_target: [0xffffu16; HAMU_SERIAL_SLOTS],
        search_goal_x: [0.0f32; HAMU_SERIAL_SLOTS],
        search_goal_y: [0.0f32; HAMU_SERIAL_SLOTS],
        search_goal_z: [0.0f32; HAMU_SERIAL_SLOTS],
        candidates: hamu_search_target_list_create(),
    }
}

pub fn hamu_serial_kill_empty() -> HamuSerialKill {
    HamuSerialKill {
        spawn: 0u32,
        killed_count: 0u32,
        killed: [false; HAMU_SERIAL_SLOTS],
        x: 0.0f32,
        y: 0.0f32,
        z: 0.0f32,
    }
}

pub fn hamu_serial_enter_wall_die(
    state: &mut HamuKuriManagerState,
    index: usize,
    crash_ready: bool,
    x: f32,
    y: f32,
    z: f32,
) {
    if index >= HAMU_SERIAL_SLOTS {
        return;
    }
    state.wall_die[index] = true;
    state.crash_ready[index] = crash_ready;
    state.x[index] = x;
    state.y[index] = y;
    state.z[index] = z;
    if crash_ready && state.serial_timer == 0i32 {
        state.serial_timer = 1i32;
    }
}

pub fn hamu_serial_exit_wall_die(state: &mut HamuKuriManagerState, index: usize) {
    if index >= HAMU_SERIAL_SLOTS {
        return;
    }
    state.wall_die[index] = false;
    state.crash_ready[index] = false;
    state.x[index] = 0.0f32;
    state.y[index] = 0.0f32;
    state.z[index] = 0.0f32;
}

pub fn hamu_serial_enter_jitabata(state: &mut HamuKuriManagerState, index: usize) {
    if index >= HAMU_SERIAL_SLOTS {
        return;
    }
    state.jitabata[index] = true;
}

pub fn hamu_serial_exit_jitabata(state: &mut HamuKuriManagerState, index: usize) {
    if index >= HAMU_SERIAL_SLOTS {
        return;
    }
    state.jitabata[index] = false;
}

pub fn hamu_serial_is_jitabata(state: &HamuKuriManagerState, index: usize) -> bool {
    if index >= HAMU_SERIAL_SLOTS {
        return false;
    }
    state.jitabata[index]
}

pub fn hamu_request_serial_kill(
    state: &mut HamuKuriManagerState,
    params: crate::prm::HamuKuriParams,
    requester: usize,
    x: f32,
    y: f32,
    z: f32,
) -> HamuSerialKill {
    let mut output = hamu_serial_kill_empty();
    if requester >= HAMU_SERIAL_SLOTS || !state.jitabata[requester] {
        return output;
    }
    state.jitabata[requester] = false;
    let mut trampled = 1i32;
    let mut index = 0usize;
    while index < HAMU_SERIAL_SLOTS {
        if index != requester && state.jitabata[index] {
            output.killed[index] = true;
            output.killed_count = output.killed_count.saturating_add(1u32);
            trampled += 1i32;
            state.jitabata[index] = false;
        }
        index += 1usize;
    }
    if trampled >= params.trample_bonus_num {
        output.spawn = 1u32;
        output.x = x;
        output.y = y;
        output.z = z;
    }
    output
}

pub fn hamu_serial_tick(
    state: &mut HamuKuriManagerState,
    params: crate::prm::HamuKuriParams,
) -> HamuSerialSpawn {
    let mut output = HamuSerialSpawn {
        spawn: 0u32,
        x: 0.0f32,
        y: 0.0f32,
        z: 0.0f32,
    };
    if state.serial_timer == 0i32 {
        return output;
    }
    let mut next_timer = state.serial_timer + 1i32;
    if params.serial_crash_frame <= 0i32 || next_timer > params.serial_crash_frame {
        next_timer = 0i32;
    }
    state.serial_timer = next_timer;
    let mut qualifying: i32 = 0i32;
    let mut last: usize = HAMU_SERIAL_SLOTS;
    let mut index: usize = 0usize;
    while index < HAMU_SERIAL_SLOTS {
        if state.wall_die[index] && state.crash_ready[index] {
            qualifying += 1i32;
            last = index;
        }
        index += 1usize;
    }
    if last < HAMU_SERIAL_SLOTS && qualifying >= params.crash_bonus_num {
        output.spawn = 1u32;
        output.x = state.x[last];
        output.y = state.y[last];
        output.z = state.z[last];
    }
    output
}

pub fn hamu_search_tick(
    state: &mut HamuKuriManagerState,
    params: crate::prm::HamuKuriParams,
    index: usize,
    x: f32,
    y: f32,
    z: f32,
) -> HamuSearchResult {
    let mut output = hamu_search_result_empty();
    if index >= HAMU_SERIAL_SLOTS {
        return output;
    }
    state.search_timer[index] = state.search_timer[index].saturating_add(1i32);
    if params.search_actor_timer > 0i32 && state.search_timer[index] < params.search_actor_timer {
        return output;
    }
    let mut limit = params.can_search_dist;
    if limit < 0.0f32 {
        limit = 0.0f32;
    }
    let mut best_distance = limit * limit;
    let mut best: u16 = 0xffffu16;
    let mut candidate_index: usize = 0usize;
    while candidate_index < state.candidates.count && candidate_index < HAMU_SEARCH_SLOTS {
        let candidate = state.candidates.targets[candidate_index];
        if candidate.active && candidate.grounded {
            let dx = x - candidate.x;
            let dy = y - candidate.y;
            let dz = z - candidate.z;
            let distance = dx * dx + dy * dy + dz * dz;
            if distance < best_distance {
                best_distance = distance;
                best = candidate_index as u16;
            }
        }
        candidate_index += 1usize;
    }
    if best == 0xffffu16 {
        return output;
    }
    let selected = state.candidates.targets[best as usize];
    state.search_timer[index] = 0i32;
    state.search_target[index] = best;
    state.search_goal_x[index] = selected.x;
    state.search_goal_y[index] = selected.y;
    state.search_goal_z[index] = selected.z;
    output.acquired = 1u32;
    output.target = best;
    output.x = selected.x;
    output.y = selected.y;
    output.z = selected.z;
    output
}
