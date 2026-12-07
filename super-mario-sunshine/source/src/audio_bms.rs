// Scanner-compatible standalone replacement for the package BMS collector.
// The collector follows JAudio v1 track, register, port and call semantics.
// Rendering remains the package's simple deterministic envelope/voice path.

pub struct NoteEvent {
    pub at_sample: u64,
    pub kind: u8,
    pub track: u8,
    pub voice: u8,
    pub note: u8,
    pub velocity: u8,
    pub bank: u8,
    pub program: u8,
    pub gate_frames: u32,
    pub volume: f32,
    pub expression: f32,
    pub pitch: f32,
    pub pan: f32,
    pub fxmix: f32,
    pub dolby: f32,
}
impl Clone for NoteEvent {
    fn clone(&self) -> NoteEvent {
        NoteEvent { at_sample: self.at_sample.clone(), kind: self.kind.clone(), track: self.track.clone(), voice: self.voice.clone(), note: self.note.clone(), velocity: self.velocity.clone(), bank: self.bank.clone(), program: self.program.clone(), gate_frames: self.gate_frames.clone(), volume: self.volume.clone(), expression: self.expression.clone(), pitch: self.pitch.clone(), pan: self.pan.clone(), fxmix: self.fxmix.clone(), dolby: self.dolby.clone() }
    }
}


// A 0x90 write records both endpoints so the renderer can interpolate the
// move over the frame span without embedding a second parser state machine.
pub struct ParamEvent {
    pub at_sample: u64,
    pub track: u8,
    pub target: u8,
    pub from: f32,
    pub value: f32,
    pub frames: u32,
}
impl Clone for ParamEvent {
    fn clone(&self) -> ParamEvent {
        ParamEvent { at_sample: self.at_sample.clone(), track: self.track.clone(), target: self.target.clone(), from: self.from.clone(), value: self.value.clone(), frames: self.frames.clone() }
    }
}


pub struct SequenceInfo {
    pub tempo: u32,
    pub pulse_rate: u32,
    pub events: Vec<NoteEvent>,
    pub params: Vec<ParamEvent>,
    pub byte_count: u32,
    pub track_count: u32,
    pub sample_rate: u32,
}

struct PendingPortWrite {
    target: u8,
    target_slot: usize,
    port: usize,
    value: u16,
}
impl Clone for PendingPortWrite {
    fn clone(&self) -> PendingPortWrite {
        PendingPortWrite { target: self.target.clone(), target_slot: self.target_slot.clone(), port: self.port.clone(), value: self.value.clone() }
    }
}


struct PendingChild {
    offset: usize,
    slot: usize,
    mode: u8,
    relation: u8,
    parent_index: usize,
    initial_ports: Vec<(usize, u16)>,
}
impl Clone for PendingChild {
    fn clone(&self) -> PendingChild {
        PendingChild { offset: self.offset.clone(), slot: self.slot.clone(), mode: self.mode.clone(), relation: self.relation.clone(), parent_index: self.parent_index.clone(), initial_ports: self.initial_ports.clone() }
    }
}


struct TrackState {
    active: u8,
    finished: u8,
    pc: usize,
    wait: u32,
    wait_for_note_end: u8,
    stack: [usize; 32],
    depth: usize,
    loop_offsets: [usize; 8],
    loop_remaining: [u16; 8],
    loop_depth: usize,
    regs: [u16; 64],
    regs32: [u32; 4],
    random_state: u32,
    last_note: u8,
    connect: u8,
    before_tie: u8,
    time_relate: u8,
    registration: u32,
    local_transpose: i16,
    effective_transpose: i16,
    tempo: u16,
    timebase: u16,
    local_tempo: u8,
    tick_fraction: f64,
    parent: usize,
    child_slot: usize,
    children: [usize; 16],
    port_values: [u16; 16],
    import_flags: u16,
    export_flags: u16,
    slots: [u32; 8],
    voice_remaining: [u32; 8],
    voice_infinite: [u8; 8],
    timed_active: [u8; 18],
    timed_amount: [f32; 18],
    timed_remaining: [u32; 18],
    volume: f32,
    expression: f32,
    pitch: f32,
    pan: f32,
    fxmix: f32,
    dolby: f32,
    interrupt_offsets: [usize; 8],
    interrupt_pc: [usize; 8],
    interrupt_wait: [u32; 8],
    interrupt_depth: usize,
    pending_interrupts: u16,
    interrupts_enabled: u8,
    interrupt_repeats: u8,
    interrupt_interval: u32,
    interrupt_remaining: u32,
    pending_closes: Vec<usize>,
    pending_writes: Vec<PendingPortWrite>,
}
impl Clone for TrackState {
    fn clone(&self) -> TrackState {
        TrackState { active: self.active.clone(), finished: self.finished.clone(), pc: self.pc.clone(), wait: self.wait.clone(), wait_for_note_end: self.wait_for_note_end.clone(), stack: self.stack.clone(), depth: self.depth.clone(), loop_offsets: self.loop_offsets.clone(), loop_remaining: self.loop_remaining.clone(), loop_depth: self.loop_depth.clone(), regs: self.regs.clone(), regs32: self.regs32.clone(), random_state: self.random_state.clone(), last_note: self.last_note.clone(), connect: self.connect.clone(), before_tie: self.before_tie.clone(), time_relate: self.time_relate.clone(), registration: self.registration.clone(), local_transpose: self.local_transpose.clone(), effective_transpose: self.effective_transpose.clone(), tempo: self.tempo.clone(), timebase: self.timebase.clone(), local_tempo: self.local_tempo.clone(), tick_fraction: self.tick_fraction.clone(), parent: self.parent.clone(), child_slot: self.child_slot.clone(), children: self.children.clone(), port_values: self.port_values.clone(), import_flags: self.import_flags.clone(), export_flags: self.export_flags.clone(), slots: self.slots.clone(), voice_remaining: self.voice_remaining.clone(), voice_infinite: self.voice_infinite.clone(), timed_active: self.timed_active.clone(), timed_amount: self.timed_amount.clone(), timed_remaining: self.timed_remaining.clone(), volume: self.volume.clone(), expression: self.expression.clone(), pitch: self.pitch.clone(), pan: self.pan.clone(), fxmix: self.fxmix.clone(), dolby: self.dolby.clone(), interrupt_offsets: self.interrupt_offsets.clone(), interrupt_pc: self.interrupt_pc.clone(), interrupt_wait: self.interrupt_wait.clone(), interrupt_depth: self.interrupt_depth.clone(), pending_interrupts: self.pending_interrupts.clone(), interrupts_enabled: self.interrupts_enabled.clone(), interrupt_repeats: self.interrupt_repeats.clone(), interrupt_interval: self.interrupt_interval.clone(), interrupt_remaining: self.interrupt_remaining.clone(), pending_closes: self.pending_closes.clone(), pending_writes: self.pending_writes.clone() }
    }
}


const NO_TRACK: usize = 255usize;

fn empty_port_write() -> PendingPortWrite {
    PendingPortWrite {
        target: 0u8,
        target_slot: 0usize,
        port: 0usize,
        value: 0u16,
    }
}

fn empty_child() -> PendingChild {
    PendingChild {
        offset: 0usize,
        slot: 0usize,
        mode: 0u8,
        relation: 0u8,
        parent_index: 0usize,
        initial_ports: Vec::new(),
    }
}

fn empty_track() -> TrackState {
    let mut slot = 0usize;
    while slot < 16usize {
        slot += 1usize;
    }
    TrackState {
        active: 0u8,
        finished: 0u8,
        pc: 0usize,
        wait: 0u32,
        wait_for_note_end: 0u8,
        stack: [0usize; 32],
        depth: 0usize,
        loop_offsets: [0usize; 8],
        loop_remaining: [0u16; 8],
        loop_depth: 0usize,
        regs: initial_registers(),
        regs32: [0u32; 4],
        random_state: 0x4d5a_5a53u32,
        last_note: 60u8,
        connect: 0u8,
        before_tie: 0u8,
        time_relate: 0u8,
        registration: 0u32,
        local_transpose: 0i16,
        effective_transpose: 0i16,
        tempo: 120u16,
        timebase: 48u16,
        local_tempo: 0u8,
        tick_fraction: 0f64,
        parent: NO_TRACK,
        child_slot: 0usize,
        children: [NO_TRACK; 16],
        port_values: [0u16; 16],
        import_flags: 0u16,
        export_flags: 0u16,
        slots: [0u32; 8],
        voice_remaining: [0u32; 8],
        voice_infinite: [0u8; 8],
        timed_active: [0u8; 18],
        timed_amount: [0f32; 18],
        timed_remaining: [0u32; 18],
        volume: 1f32,
        expression: 1f32,
        pitch: 0f32,
        pan: 0.5f32,
        fxmix: 0f32,
        dolby: 0f32,
        interrupt_offsets: [NO_TRACK; 8],
        interrupt_pc: [0usize; 8],
        interrupt_wait: [0u32; 8],
        interrupt_depth: 0usize,
        pending_interrupts: 0u16,
        interrupts_enabled: 1u8,
        interrupt_repeats: 0u8,
        interrupt_interval: 0u32,
        interrupt_remaining: 0u32,
        pending_closes: Vec::new(),
        pending_writes: Vec::new(),
    }
}

fn initial_registers() -> [u16; 64] {
    let mut values = [0u16; 64];
    values[6usize] = 0x00f0u16;
    values[14usize] = 12u16;
    values
}

fn u8_at(data: &[u8], at: usize) -> u32 {
    if at < data.len() {
        data[at] as u32
    } else {
        0u32
    }
}

fn u16_at(data: &[u8], at: usize) -> u32 {
    (u8_at(data, at) << 8) | u8_at(data, at + 1usize)
}

fn u24_at(data: &[u8], at: usize) -> u32 {
    (u8_at(data, at) << 16) | (u8_at(data, at + 1usize) << 8) | u8_at(data, at + 2usize)
}

fn read_be32_at(data: &[u8], at: usize) -> u32 {
    (u8_at(data, at) << 24)
        | (u8_at(data, at + 1usize) << 16)
        | (u8_at(data, at + 2usize) << 8)
        | u8_at(data, at + 3usize)
}

fn sign_extend_byte(value: u16) -> u16 {
    let byte = value & 0x00ffu16;
    if (byte & 0x0080u16) != 0u16 {
        byte | 0xff00u16
    } else {
        byte
    }
}

fn address_slot(index: usize) -> Option<usize> {
    if index >= 0x28usize && index <= 0x2busize {
        Some(index - 0x28usize)
    } else {
        None
    }
}

fn read_register(track: &TrackState, index: usize) -> u16 {
    if index == 0x20usize {
        track.regs[6usize] >> 8
    } else if index == 0x21usize {
        track.regs[6usize] & 0x00ffu16
    } else if index == 0x22usize {
        (sign_extend_byte(track.regs[0usize]) << 8) | sign_extend_byte(track.regs[1usize])
    } else if index == 0x2cusize {
        let mut mask = 0u16;
        let mut slot = 0usize;
        while slot < 16usize {
            if track.children[slot] != NO_TRACK {
                mask |= 1u16 << slot;
            }
            slot += 1usize;
        }
        mask
    } else {
        match address_slot(index) {
            Some(slot) => track.regs32[slot] as u16,
            None => {
                if index < track.regs.len() {
                    track.regs[index]
                } else {
                    0u16
                }
            }
        }
    }
}

fn read_reg32(track: &TrackState, index: usize) -> u32 {
    match address_slot(index) {
        Some(slot) => track.regs32[slot],
        None => u32::from(read_register(track, index)),
    }
}

fn write_register(track: &mut TrackState, index: usize, value: u16) {
    if index <= 2usize {
        track.regs[index] = sign_extend_byte(value);
    } else if index == 0x20usize {
        track.regs[6usize] = value << 8 | track.regs[6usize] & 0x00ffu16;
    } else if index == 0x21usize {
        track.regs[6usize] = (track.regs[6usize] & 0xff00u16) | (value & 0x00ffu16);
    } else if index == 0x22usize {
        track.regs[0usize] = sign_extend_byte(value >> 8);
        track.regs[1usize] = sign_extend_byte(value);
    } else if index < track.regs.len() {
        track.regs[index] = value;
    }
    match address_slot(index) {
        Some(slot) => track.regs32[slot] = u32::from(value),
        None => {}
    }
    track.regs[3usize] = value;
}

fn next_random(track: &mut TrackState) -> u32 {
    track.random_state = track
        .random_state
        .wrapping_mul(1664525u32)
        .wrapping_add(1013904223u32);
    track.random_state
}

fn load_table(data: &[u8], base: u32, index: u32, mode: u8) -> u32 {
    if mode == 4u8 {
        u8_at(data, base as usize + index as usize)
    } else if mode == 5u8 {
        u16_at(data, base as usize + index as usize * 2usize)
    } else if mode == 6u8 {
        u24_at(data, base as usize + index as usize * 3usize)
    } else if mode == 7u8 {
        read_be32_at(data, base as usize + index as usize * 4usize)
    } else if mode == 8u8 {
        read_be32_at(data, base as usize + index as usize)
    } else {
        0u32
    }
}

fn push_return(track: &mut TrackState, address: usize) {
    if track.depth < track.stack.len() {
        track.stack[track.depth] = address;
        track.depth += 1usize;
    }
}

fn pop_return(track: &mut TrackState) -> Option<usize> {
    if track.depth == 0usize {
        return None;
    }
    track.depth -= 1usize;
    Some(track.stack[track.depth])
}

fn write_import_port(track: &mut TrackState, port: usize, value: u16) {
    if port >= 16usize {
        return;
    }
    track.port_values[port] = value;
    track.import_flags |= 1u16 << port;
    if port == 0usize {
        track.pending_interrupts |= 1u16 << 3u16;
    } else if port == 1usize {
        track.pending_interrupts |= 1u16 << 4u16;
    }
}

fn write_import_port_direct(track: &mut TrackState, port: usize, value: u16) {
    if port >= 16usize {
        return;
    }
    track.port_values[port] = value;
    track.import_flags |= 1u16 << port;
}

fn read_import_port(track: &mut TrackState, port: usize) -> u16 {
    if port >= 16usize {
        return 0u16;
    }
    track.import_flags &= !(1u16 << port);
    track.port_values[port]
}

fn write_export_port(track: &mut TrackState, port: usize, value: u16) {
    if port >= 16usize {
        return;
    }
    track.port_values[port] = value;
    track.export_flags |= 1u16 << port;
}

fn condition_holds(value: u16, condition: u8) -> bool {
    let flags = condition & 0x0fu8;
    if flags == 0u8 {
        return true;
    }
    if flags == 1u8 {
        return value == 0u16;
    }
    if flags == 2u8 {
        return value != 0u16;
    }
    if flags == 3u8 {
        return value == 1u16;
    }
    if flags == 4u8 {
        return value >= 0x8000u16;
    }
    if flags == 5u8 {
        return value < 0x8000u16;
    }
    false
}

fn emit_note_event(
    collected_info: &mut SequenceInfo,
    cursor: u64,
    kind: u8,
    track_index: usize,
    track: &TrackState,
    voice: usize,
    note: u32,
    velocity: u32,
    gate_frames: u32,
) {
    if collected_info.events.len() >= 100000usize {
        return;
    }
    let bank = (track.regs[6usize] >> 8) as u8;
    let program = track.regs[6usize] as u8;
    { let __push_value = NoteEvent {
        at_sample: cursor as u64,
        kind,
        track: track_index as u8,
        voice: voice as u8,
        note: note as u8,
        velocity: velocity as u8,
        bank,
        program,
        gate_frames,
        volume: track.volume,
        expression: track.expression,
        pitch: track.pitch,
        pan: track.pan,
        fxmix: track.fxmix,
        dolby: track.dolby,
    }; let __push_at = collected_info.events.len(); collected_info.events.resize(__push_at + 1usize, __push_value.clone()); collected_info.events[__push_at] = __push_value; };
}

fn decode_argument(data: &[u8], track: &mut TrackState, kinds: u16) -> u32 {
    let kind = kinds & 3u16;
    if kind == 0u16 {
        let value = u8_at(data, track.pc);
        track.pc += 1usize;
        value
    } else if kind == 1u16 {
        let value = u16_at(data, track.pc);
        track.pc += 2usize;
        value
    } else if kind == 2u16 {
        let value = u24_at(data, track.pc);
        track.pc += 3usize;
        value
    } else {
        let register = u8_at(data, track.pc) as usize;
        track.pc += 1usize;
        u32::from(read_register(track, register))
    }
}

fn command_shape(index: usize) -> (usize, u16) {
    const SHAPES: [(u16, u16); 64] = [
        (0u16, 0u16),
        (2u16, 0x0008u16),
        (2u16, 0x0008u16),
        (1u16, 0x0002u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (1u16, 0u16),
        (1u16, 0x0002u16),
        (0u16, 0u16),
        (1u16, 0x0001u16),
        (0u16, 0u16),
        (2u16, 0u16),
        (2u16, 0x000cu16),
        (1u16, 0u16),
        (1u16, 0u16),
        (1u16, 0x0003u16),
        (2u16, 0x0005u16),
        (2u16, 0x000cu16),
        (2u16, 0x000cu16),
        (0u16, 0u16),
        (1u16, 0u16),
        (1u16, 0u16),
        (1u16, 0u16),
        (2u16, 0x0008u16),
        (5u16, 0x0155u16),
        (1u16, 0u16),
        (1u16, 0u16),
        (1u16, 0u16),
        (1u16, 0x0001u16),
        (2u16, 0x0004u16),
        (1u16, 0u16),
        (2u16, 0x0008u16),
        (1u16, 0u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (2u16, 0x0004u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (1u16, 0x0001u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (1u16, 0x0002u16),
        (5u16, 0u16),
        (4u16, 0x0055u16),
        (1u16, 0x0002u16),
        (1u16, 0x0002u16),
        (3u16, 0u16),
        (1u16, 0u16),
        (1u16, 0u16),
        (3u16, 0x0028u16),
        (1u16, 0u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (1u16, 0x0001u16),
        (0u16, 0u16),
        (0u16, 0u16),
        (1u16, 0x0001u16),
        (1u16, 0x0001u16),
        (0u16, 0u16),
    ];
    if index >= SHAPES.len() {
        return (0usize, 0u16);
    }
    (SHAPES[index].0 as usize, SHAPES[index].1)
}

fn refresh_effective_transpose(tracks: &mut [TrackState], track_index: usize) {
    let parent_transpose = if tracks[track_index].parent == NO_TRACK {
        0i16
    } else {
        tracks[tracks[track_index].parent].effective_transpose
    };
    tracks[track_index].effective_transpose = tracks[track_index]
        .local_transpose
        .wrapping_add(parent_transpose);
}

fn close_track_tree(tracks: &mut [TrackState], track_index: usize) {
    if track_index >= tracks.len() || tracks[track_index].finished != 0u8 {
        return;
    }
    let mut children = [NO_TRACK; 16];
    let mut slot = 0usize;
    while slot < 16usize {
        children[slot] = tracks[track_index].children[slot];
        slot += 1usize;
    }
    tracks[track_index].finished = 1u8;
    slot = 0usize;
    while slot < 8usize {
        tracks[track_index].slots[slot] = 0u32;
        tracks[track_index].voice_remaining[slot] = 0u32;
        tracks[track_index].voice_infinite[slot] = 0u8;
        slot += 1usize;
    }
    slot = 0usize;
    while slot < 16usize {
        if children[slot] != NO_TRACK {
            close_track_tree(tracks, children[slot]);
        }
        slot += 1usize;
    }
}

fn new_child_track(
    tracks: &mut [TrackState],
    parent_index: usize,
    offset: usize,
    slot: usize,
    mode: u8,
) -> TrackState {
    let mut child = empty_track();
    child.active = 1u8;
    child.pc = offset;
    child.parent = parent_index;
    child.child_slot = slot;
    child.tempo = tracks[parent_index].tempo;
    child.timebase = tracks[parent_index].timebase;
    child.effective_transpose = tracks[parent_index].effective_transpose;
    if (mode & 2u8) == 0u8 {
        child.regs = tracks[parent_index].regs;
        child.regs32 = tracks[parent_index].regs32;
        child.random_state = tracks[parent_index].random_state;
        child.last_note = tracks[parent_index].last_note;
        child.connect = tracks[parent_index].connect;
        child.before_tie = tracks[parent_index].before_tie;
        child.time_relate = tracks[parent_index].time_relate;
        child.registration = tracks[parent_index].registration;
    }
    child
}

fn open_pending_children(tracks: &mut Vec<TrackState>, pending: &[PendingChild]) {
    let mut item = 0usize;
    while item < pending.len() {
        let request = &pending[item];
        let parent_index = if request.relation == 1u8 {
            tracks[request.parent_index].parent
        } else {
            request.parent_index
        };
        if parent_index == NO_TRACK || parent_index >= tracks.len() {
            item += 1usize;
            continue;
        }
        let previous = tracks[parent_index].children[request.slot];
        if previous != NO_TRACK {
            close_track_tree(tracks, previous);
        }
        let mut child = new_child_track(
            tracks,
            parent_index,
            request.offset,
            request.slot,
            request.mode,
        );
        let mut port_item = 0usize;
        while port_item < request.initial_ports.len() {
            let port = request.initial_ports[port_item].0;
            let value = request.initial_ports[port_item].1;
            write_import_port_direct(&mut child, port, value);
            port_item += 1usize;
        }
        let mut child_slot = previous;
        if child_slot == NO_TRACK {
            let mut candidate = 1usize;
            while candidate < tracks.len() {
                if tracks[candidate].finished != 0u8 {
                    child_slot = candidate;
                    break;
                }
                candidate += 1usize;
            }
            if child_slot == NO_TRACK && tracks.len() < 64usize {
                { let __push_value = empty_track(); let __push_at = tracks.len(); tracks.resize(__push_at + 1usize, __push_value.clone()); tracks[__push_at] = __push_value; };
                child_slot = tracks.len() - 1usize;
            }
        }
        if child_slot != NO_TRACK {
            tracks[child_slot] = child;
            tracks[parent_index].children[request.slot] = child_slot;
        }
        item += 1usize;
    }
}

fn apply_pending_writes(tracks: &mut [TrackState], track_index: usize) {
    let mut writes = Vec::new();
    let mut item = 0usize;
    while item < tracks[track_index].pending_writes.len() {
        let mut entry = empty_port_write();
        let source = &tracks[track_index].pending_writes[item];
        entry.target = source.target;
        entry.target_slot = source.target_slot;
        entry.port = source.port;
        entry.value = source.value;
        { let __push_value = entry; let __push_at = writes.len(); writes.resize(__push_at + 1usize, __push_value.clone()); writes[__push_at] = __push_value; };
        item += 1usize;
    }
    tracks[track_index].pending_writes.clear();
    item = 0usize;
    while item < writes.len() {
        let target_index = if writes[item].target == 0u8 {
            tracks[track_index].parent
        } else {
            tracks[track_index].children[writes[item].target_slot]
        };
        if target_index != NO_TRACK && target_index < tracks.len() {
            write_import_port_direct(
                &mut tracks[target_index],
                writes[item].port,
                writes[item].value,
            );
        }
        item += 1usize;
    }
}

fn child_position(children: &[usize; 16], target: usize) -> usize {
    let mut slot = 0usize;
    while slot < 16usize {
        if children[slot] == target {
            return slot;
        }
        slot += 1usize;
    }
    NO_TRACK
}

fn dispatcher_global_index(tracks: &[TrackState], track_index: usize) -> usize {
    let parent_index = tracks[track_index].parent;
    if parent_index == NO_TRACK || parent_index >= tracks.len() {
        return usize::MAX;
    }
    if tracks[parent_index].parent != 0usize || tracks.len() == 0usize {
        return usize::MAX;
    }
    let parent_slot = child_position(&tracks[0usize].children, parent_index);
    let child_slot = child_position(&tracks[parent_index].children, track_index);
    if parent_slot == NO_TRACK || child_slot == NO_TRACK {
        return usize::MAX;
    }
    parent_slot * 16usize + child_slot
}

fn find_dispatcher_track(tracks: &[TrackState], category: u16) -> usize {
    let mut best_index = NO_TRACK;
    let mut best_route = usize::MAX;
    let mut index = 1usize;
    while index < tracks.len() {
        let published_category = tracks[index].export_flags & (1u16 << 9) != 0u16
            && tracks[index].port_values[9usize] == category;
        let published_status = tracks[index].export_flags & 1u16 != 0u16;
        if published_category && published_status {
            let route = dispatcher_global_index(tracks, index);
            if route < best_route || (route == best_route && index < best_index) {
                best_route = route;
                best_index = index;
            }
        }
        index += 1usize;
    }
    best_index
}

fn clear_voice_slot(track: &mut TrackState, slot: usize) {
    if slot < 8usize {
        track.slots[slot] = 0u32;
        track.voice_remaining[slot] = 0u32;
        track.voice_infinite[slot] = 0u8;
    }
}

fn advance_interrupts(track: &mut TrackState) {
    if track.interrupt_offsets[7usize] != NO_TRACK {
        track.pending_interrupts |= 1u16 << 7u16;
    }
    if track.interrupt_remaining == 0u32 {
        return;
    }
    track.interrupt_remaining -= 1u32;
    if track.interrupt_remaining != 0u32 {
        return;
    }
    if track.interrupt_offsets[6usize] != NO_TRACK {
        track.pending_interrupts |= 1u16 << 6u16;
    }
    if track.interrupt_repeats == 0u8 {
        track.interrupt_remaining = track.interrupt_interval;
    } else {
        track.interrupt_repeats -= 1u8;
        if track.interrupt_repeats != 0u8 {
            track.interrupt_remaining = track.interrupt_interval;
        }
    }
}

fn begin_pending_interrupt(track: &mut TrackState) -> bool {
    if track.interrupts_enabled == 0u8 || track.interrupt_depth != 0usize {
        return false;
    }
    let mut kind = 0usize;
    while kind < 8usize {
        if track.pending_interrupts & (1u16 << kind) != 0u16 {
            track.pending_interrupts &= !(1u16 << kind);
            if track.interrupt_offsets[kind] != NO_TRACK {
                if track.interrupt_depth < track.interrupt_pc.len() {
                    track.interrupt_pc[track.interrupt_depth] = track.pc;
                    track.interrupt_wait[track.interrupt_depth] = track.wait;
                    track.interrupt_depth += 1usize;
                }
                track.wait = 0u32;
                track.pc = track.interrupt_offsets[kind];
                return true;
            }
        }
        kind += 1usize;
    }
    false
}

fn track_tick_due(tracks: &mut [TrackState], index: usize, advanced: &[u8]) -> bool {
    let parent_track = tracks[index].parent;
    if parent_track == NO_TRACK {
        return true;
    }
    if advanced[parent_track] == 0u8 {
        return false;
    }
    if tracks[index].local_tempo == 0u8 {
        return true;
    }
    let parent_tempo = tracks[parent_track].tempo.max(1u16) as f64;
    let ratio = (tracks[index].tempo.max(1u16) as f64 / parent_tempo).min(1f64);
    tracks[index].tick_fraction += ratio;
    if tracks[index].tick_fraction < 1f64 {
        return false;
    }
    tracks[index].tick_fraction -= 1f64;
    true
}

fn timed_parameter(track: &TrackState, target: usize) -> f32 {
    if target == 0usize {
        track.volume
    } else if target == 1usize {
        track.pitch
    } else if target == 2usize {
        track.fxmix
    } else if target == 3usize {
        track.pan
    } else if target == 4usize {
        track.dolby
    } else if target == 16usize {
        track.expression
    } else {
        0f32
    }
}

fn set_timed_parameter(track: &mut TrackState, target: usize, value: f32) {
    if target == 0usize {
        track.volume = value;
    } else if target == 1usize {
        track.pitch = value;
    } else if target == 2usize {
        track.fxmix = value;
    } else if target == 3usize {
        track.pan = value;
    } else if target == 4usize {
        track.dolby = value;
    } else if target == 16usize {
        track.expression = value;
    }
}

fn advance_timed_parameters(track: &mut TrackState) {
    let mut target = 0usize;
    while target < track.timed_active.len() {
        if track.timed_active[target] != 0u8 && track.timed_remaining[target] > 0u32 {
            let value = timed_parameter(track, target) + track.timed_amount[target];
            set_timed_parameter(track, target, value);
            track.timed_remaining[target] -= 1u32;
            if track.timed_remaining[target] == 0u32 {
                track.timed_active[target] = 0u8;
            }
        }
        target += 1usize;
    }
}

fn param_event_index(target: u8) -> usize {
    if target == 16u8 {
        5usize
    } else if target < 5u8 {
        target as usize
    } else {
        6usize
    }
}

fn parse_time_param(
    data: &[u8],
    track: &mut TrackState,
    track_index: usize,
    mode: u8,
    cursor: u64,
    frames_per_tick: f64,
    collected_info: &mut SequenceInfo,
) {
    let target = u8_at(data, track.pc) as usize;
    track.pc += 1usize;
    let raw = mode & 0x0cu8;
    let value = if raw == 0u8 {
        let register = u8_at(data, track.pc) as usize;
        track.pc += 1usize;
        i32::from(read_register(track, register) as i16)
    } else if raw == 4u8 {
        let byte = u8_at(data, track.pc);
        track.pc += 1usize;
        byte as i32
    } else if raw == 8u8 {
        let byte = u8_at(data, track.pc);
        track.pc += 1usize;
        if (byte & 0x80u32) != 0u32 {
            ((byte << 8) as i16) as i32
        } else {
            ((byte << 8) | (byte << 1)) as i16 as i32
        }
    } else {
        let word = u16_at(data, track.pc);
        track.pc += 2usize;
        i32::from(word as u16 as i16)
    };
    let duration_mode = mode & 3u8;
    let duration = if duration_mode == 1u8 {
        let register = u8_at(data, track.pc) as usize;
        track.pc += 1usize;
        i32::from(u32::from(read_register(track, register)) as u16)
    } else if duration_mode == 2u8 {
        let byte = u8_at(data, track.pc);
        track.pc += 1usize;
        byte as i32
    } else if duration_mode == 3u8 {
        let word = u16_at(data, track.pc);
        track.pc += 2usize;
        i32::from(word as u16)
    } else {
        -1i32
    };
    if target >= track.timed_active.len() {
        return;
    }
    let destination = value as f32 / 32768f32;
    let current = timed_parameter(track, target);
    let frames = if duration > 1i32 {
        track.timed_active[target] = 1u8;
        track.timed_amount[target] = (destination - current) / duration as f32;
        track.timed_remaining[target] = duration as u32;
        (duration as f64 * frames_per_tick).round().max(1f64) as u32
    } else {
        track.timed_active[target] = 0u8;
        track.timed_amount[target] = 0f32;
        track.timed_remaining[target] = 0u32;
        set_timed_parameter(track, target, destination);
        0u32
    };
    if param_event_index(target as u8) < 6usize
        && collected_info.params.len() < 100000usize
    {
        { let __push_value = ParamEvent {
            at_sample: cursor,
            track: track_index as u8,
            target: target as u8,
            from: current,
            value: destination,
            frames,
        }; let __push_at = collected_info.params.len(); collected_info.params.resize(__push_at + 1usize, __push_value.clone()); collected_info.params[__push_at] = __push_value; };
    }
}

fn register_source(
    data: &[u8],
    track: &mut TrackState,
    source_kind: u8,
    operation: u8,
) -> i32 {
    let mut source = if source_kind == 0u8 {
        let register = u8_at(data, track.pc) as usize;
        track.pc += 1usize;
        i32::from(read_register(track, register) as i16)
    } else if source_kind == 4u8 {
        let byte = u8_at(data, track.pc);
        track.pc += 1usize;
        byte as i32
    } else if source_kind == 8u8 {
        let byte = u8_at(data, track.pc);
        track.pc += 1usize;
        if (byte & 0x80u32) != 0u32 {
            ((byte << 8) as i16) as i32
        } else {
            ((byte << 8) | (byte << 1)) as i16 as i32
        }
    } else {
        let word = u16_at(data, track.pc);
        track.pc += 2usize;
        i32::from(word as u16 as i16)
    };
    if source_kind == 4u8
        && (operation == 1u8 || operation == 0x10u8 || operation == 0x20u8)
    {
        source = i32::from((source as u8) as i8);
    }
    source
}

fn parse_register_param(data: &[u8], track: &mut TrackState, mode: u8) {
    let mut operation = mode & 3u8;
    let mut source_kind = mode & 0x0cu8;
    if mode == 0x0bu8 {
        operation = 0x0bu8;
        source_kind = 0u8;
    }
    if mode == 0x09u8 {
        let extended = u8_at(data, track.pc) as u8;
        track.pc += 1usize;
        source_kind = extended & 0x0cu8;
        operation = extended & 0xf0u8;
    }
    if mode == 0x0au8 {
        // JASTrack::writeRegParam reads the encoding, destination register and
        // 32-bit table-base register before the table index source.
        let encoding = u8_at(data, track.pc) as u8;
        track.pc += 1usize;
        let table_mode = ((encoding >> 4usize) & 0x0fu8) + 4u8;
        let destination = u8_at(data, track.pc) as usize;
        track.pc += 1usize;
        let base_register = u8_at(data, track.pc) as usize;
        track.pc += 1usize;
        let base = read_reg32(track, base_register);
        let index = register_source(data, track, encoding & 0x0cu8, 0u8);
        let loaded = load_table(data, base, index as u32, table_mode);
        if let Some(slot) = address_slot(destination) {
            // Retail stores the base address in the address register and uses
            // the loaded value only to update the flag register.
            track.regs32[slot] = base;
            track.regs[3usize] = loaded as u16;
            return;
        }
        write_register(track, destination, loaded as u16);
        return;
    }
    let destination = u8_at(data, track.pc) as usize;
    track.pc += 1usize;
    let source = if mode == 0x09u8 && source_kind == 8u8 {
        -1i32
    } else {
        register_source(data, track, source_kind, operation)
    };
    let current = i32::from(read_register(track, destination) as i16);
    if operation == 2u8 {
        let product = current.wrapping_mul(source) as u32;
        write_register(track, 4usize, (product >> 16) as u16);
        write_register(track, 5usize, product as u16);
        return;
    }
    if operation == 3u8 {
        track.regs[3usize] = current.wrapping_sub(source) as u16;
        return;
    }
    if operation == 0x90u8 {
        let modulus = if source <= 0i32 { 1u32 } else { source as u32 };
        let result = next_random(track) % modulus;
        write_register(track, destination, result as u16);
        return;
    }
    let result = if operation == 0u8 {
        source
    } else if operation == 1u8 {
        current.wrapping_add(source)
    } else if operation == 0x0bu8 {
        current.wrapping_sub(source)
    } else if operation == 0x10u8 {
        if source < 0i32 {
            (i32::from(current as u16) >> (-source).min(15i32)) as i32
        } else {
            (i32::from(current as u16) << source.min(15i32)) as i32
        }
    } else if operation == 0x20u8 {
        if source < 0i32 {
            current >> (-source).min(15i32)
        } else {
            current << source.min(15i32)
        }
    } else if operation == 0x30u8 {
        current & source
    } else if operation == 0x40u8 {
        current | source
    } else if operation == 0x50u8 {
        current ^ source
    } else if operation == 0x60u8 {
        -current
    } else {
        source
    };
    write_register(track, destination, result as u16);
}

fn note_gate_ticks(duration: u32, gate: u32) -> u32 {
    if duration == 0u32 {
        return 0u32;
    }
    let ticks = ((duration as u64) * (gate as u64) / 100u64).max(1u64);
    ticks as u32
}

fn handle_note_on(
    data: &[u8],
    tracks: &mut [TrackState],
    track_index: usize,
    start: usize,
    flag: u8,
    collected_info: &mut SequenceInfo,
    cursor: u64,
    frames_per_tick: f64,
    voice_counter: &mut u32,
) -> bool {
    let options = u8_at(data, start + 1usize) as u8;
    let mut note = u32::from(flag as u16);
    if (options & 0x80u8) != 0u8 {
        note = u32::from(read_register(&tracks[track_index], flag as usize));
    }
    note = note.wrapping_add(tracks[track_index].effective_transpose as u32 as u16 as u32);
    let velocity_raw = u8_at(data, start + 2usize);
    let velocity = if velocity_raw >= 0x80u32 {
        u32::from(read_register(
            &tracks[track_index],
            (velocity_raw - 0x80u32) as usize,
        ))
    } else {
        velocity_raw
    };
    let voice_field = (options >> 5usize) & 7u8;
    let width = ((options >> 3usize) & 3u8) as usize;
    let connect = (options >> 1usize) & 3u8;
    let mut sweep_target = None;
    if (connect & 2u8) != 0u8 {
        sweep_target = Some(note);
        note = u32::from(tracks[track_index].last_note);
    }
    let mut voice = 0usize;
    let mut duration = 0u32;
    let mut gate = 100u32;
    if voice_field != 0u8 {
        voice = voice_field as usize;
        if width != 0usize {
            voice = read_register(&tracks[track_index], voice_field as usize - 1usize) as usize;
        }
        duration = 0xffff_ffffu32;
        tracks[track_index].pc = start + 3usize;
    } else {
        let gate_raw = u8_at(data, start + 3usize);
        gate = if gate_raw >= 0x80u32 {
            u32::from(read_register(
                &tracks[track_index],
                (gate_raw - 0x80u32) as usize,
            ))
        } else {
            gate_raw
        };
        let mut part = 0usize;
        while part < width {
            duration = (duration << 8) | u8_at(data, start + 4usize + part);
            part += 1usize;
        }
        if width == 1usize && duration >= 0x80u32 {
            duration = u32::from(read_register(
                &tracks[track_index],
                (duration as u8 - 0x80u8) as usize,
            ));
        }
        tracks[track_index].pc = start + 4usize + width;
    }
    // A tie note stays gated until an explicit note-off, even on the first
    // note of a tie chain; the before-tie flag only selects gateOn vs noteOn.
    let tie = (connect & 1u8) != 0u8;
    let infinite = duration == 0xffff_ffffu32 || tie;
    let scheduled_ticks = if duration == 0xffff_ffffu32 {
        0u32
    } else {
        note_gate_ticks(duration, gate)
    };
    let gate_ticks = if infinite { 0u32 } else { scheduled_ticks };
    let gate_frames = if gate_ticks == 0u32 {
        0u32
    } else {
        (gate_ticks as f64 * frames_per_tick).round().max(1f64) as u32
    };
    let sweep_frames = if scheduled_ticks == 0u32 {
        0u32
    } else {
        (scheduled_ticks as f64 * frames_per_tick).round().max(1f64) as u32
    };
    emit_note_event(
        collected_info,
        cursor,
        1u8,
        track_index,
        &tracks[track_index],
        voice.min(7usize),
        note,
        velocity,
        gate_frames,
    );
    if let Some(target) = sweep_target {
        if collected_info.params.len() < 100000usize {
            let semitones = (target as i32 - note as i32) as f32 / 12f32;
            { let __push_value = ParamEvent {
                at_sample: cursor,
                track: track_index as u8,
                target: 1u8,
                from: tracks[track_index].pitch,
                value: semitones,
                frames: sweep_frames,
            }; let __push_at = collected_info.params.len(); collected_info.params.resize(__push_at + 1usize, __push_value.clone()); collected_info.params[__push_at] = __push_value; };
        }
        tracks[track_index].last_note = target as u8;
    } else {
        tracks[track_index].last_note = note as u8;
    }
    tracks[track_index].connect = connect;
    tracks[track_index].before_tie = connect & 1u8;
    *voice_counter = voice_counter.wrapping_add(1u32);
    let slot = voice.min(7usize);
    tracks[track_index].slots[slot] = *voice_counter;
    if infinite {
        tracks[track_index].voice_remaining[slot] = 0u32;
        tracks[track_index].voice_infinite[slot] = 1u8;
        tracks[track_index].wait_for_note_end = 1u8;
        tracks[track_index].wait = 0u32;
    } else {
        tracks[track_index].voice_remaining[slot] = gate_ticks;
        tracks[track_index].voice_infinite[slot] = 0u8;
        tracks[track_index].wait = duration;
    }
    true
}

fn note_off_release_ticks(value: u32) -> u32 {
    if value > 100u32 {
        (value - 98u32) * 20u32
    } else {
        value
    }
}

fn handle_note_off(
    data: &[u8],
    tracks: &mut [TrackState],
    track_index: usize,
    start: usize,
    flag: u8,
    collected_info: &mut SequenceInfo,
    cursor: u64,
    frames_per_tick: f64,
) {
    let slot: usize;
    let mut release_ticks_local = 0u32;
    if flag == 0xf9u8 {
        let encoded = u8_at(data, start + 1usize) as u8;
        let value = read_register(&tracks[track_index], (encoded & 0x07u8) as usize) as u8;
        tracks[track_index].regs[3usize] = u16::from(value);
        if value == 0u8 || value > 0x07u8 {
            tracks[track_index].pc = if (encoded & 0x80u8) != 0u8 {
                start + 3usize
            } else {
                start + 2usize
            };
            return;
        }
        slot = value as usize;
        tracks[track_index].pc = start + 2usize;
        if (encoded & 0x80u8) != 0u8 {
            release_ticks_local = note_off_release_ticks(u8_at(data, start + 2usize));
            tracks[track_index].pc = start + 3usize;
        }
    } else if (flag & 0x08u8) != 0u8 {
        slot = (flag & 0x07u8) as usize;
        release_ticks_local = note_off_release_ticks(u8_at(data, start + 1usize));
        tracks[track_index].pc = start + 2usize;
    } else {
        slot = (flag & 0x07u8) as usize;
        tracks[track_index].pc = start + 1usize;
    }
    let voice = slot.min(7usize);
    let release_frames =
        (release_ticks_local as f64 * frames_per_tick).round().max(1f64) as u32;
    emit_note_event(
        collected_info,
        cursor,
        2u8,
        track_index,
        &tracks[track_index],
        voice,
        0u32,
        0u32,
        release_frames,
    );
    clear_voice_slot(&mut tracks[track_index], voice);
}

fn skip_printf(data: &[u8], track: &mut TrackState) {
    let mut substitutions = 0usize;
    loop {
        let byte = u8_at(data, track.pc) as u8;
        track.pc += 1usize;
        if byte == 0u8 {
            break;
        }
        if byte == b'\\' {
            track.pc += 1usize;
        }
        if byte == b'%' {
            track.pc += 1usize;
            substitutions += 1usize;
        }
    }
    let mut item = 0usize;
    while item < substitutions {
        track.pc += 1usize;
        item += 1usize;
    }
}

fn branch_target(data: &[u8], track: &mut TrackState, condition: u8) -> usize {
    if (condition & 0x80u8) == 0u8 {
        let target = u24_at(data, track.pc) as usize;
        track.pc += 3usize;
        return target;
    }
    let target_register = u8_at(data, track.pc) as usize;
    track.pc += 1usize;
    let mut target = if address_slot(target_register).is_some() {
        read_reg32(track, target_register) as usize
    } else {
        u32::from(read_register(track, target_register)) as usize
    };
    if (condition & 0x40u8) != 0u8 {
        let table = if (condition & 0x20u8) != 0u8 {
            let base_register = u8_at(data, track.pc) as usize;
            track.pc += 1usize;
            read_reg32(track, base_register) as usize
        } else {
            let base = u24_at(data, track.pc) as usize;
            track.pc += 3usize;
            base
        };
        target = u24_at(data, table.saturating_add(target.saturating_mul(3usize))) as usize;
    }
    target
}

fn handle_branch(
    data: &[u8],
    track: &mut TrackState,
    start: usize,
    command: u8,
) {
    let condition = u8_at(data, start + 1usize) as u8;
    track.pc = start + 2usize;
    let target = branch_target(data, track, condition);
    if condition_holds(track.regs[3usize], condition) {
        if command == 0xc4u8 {
            push_return(track, track.pc);
        }
        track.pc = target;
    }
}

fn add_pending_port_write(
    tracks: &mut [TrackState],
    track_index: usize,
    pending: &mut Vec<PendingChild>,
    target: u8,
    slot: usize,
    port: usize,
    value: u16,
) {
    if target == 1u8 {
        let mut item = 0usize;
        while item < pending.len() {
            if pending[item].relation == 0u8
                && pending[item].slot == slot
                && pending[item].parent_index == track_index
            {
                { let __push_value = (port, value); let __push_at = pending[item].initial_ports.len(); pending[item].initial_ports.resize(__push_at + 1usize, __push_value.clone()); pending[item].initial_ports[__push_at] = __push_value; };
                return;
            }
            item += 1usize;
        }
    }
    let mut entry = empty_port_write();
    entry.target = target;
    entry.target_slot = slot;
    entry.port = port;
    entry.value = value;
    { let __push_value = entry; let __push_at = tracks[track_index].pending_writes.len(); tracks[track_index].pending_writes.resize(__push_at + 1usize, __push_value.clone()); tracks[track_index].pending_writes[__push_at] = __push_value; };
}

fn handle_command(
    data: &[u8],
    tracks: &mut [TrackState],
    tracks_original_len: usize,
    track_index: usize,
    command: u8,
    override_types: u16,
    pending_children: &mut Vec<PendingChild>,
) -> bool {
    if command == 0xc4u8 || command == 0xc8u8 {
        let branch_start = tracks[track_index].pc - 1usize;
        handle_branch(data, &mut tracks[track_index], branch_start, command);
        return false;
    }
    let index = command as usize - 0xc0usize;
    let shape = command_shape(index);
    let mut types = shape.1 | override_types;
    let mut args = [0u32; 8];
    let mut item = 0usize;
    while item < shape.0 {
        args[item] = decode_argument(data, &mut tracks[track_index], types);
        types >>= 2;
        item += 1usize;
    }
    handle_command_args(
        data,
        tracks,
        tracks_original_len,
        track_index,
        command,
        &args,
        pending_children,
    )
}

fn handle_command_args(
    data: &[u8],
    tracks: &mut [TrackState],
    tracks_original_len: usize,
    track_index: usize,
    command: u8,
    args: &[u32; 8],
    pending_children: &mut Vec<PendingChild>,
) -> bool {
    let track = &mut tracks[track_index];
    if command == 0xc1u8 || command == 0xc2u8 {
        let encoded = args[0usize] as u8;
        let mode = if (encoded & 0x20u8) != 0u8 {
            4u8
        } else {
            (encoded >> 6) & 3u8
        };
        let mut child = empty_child();
        child.offset = args[1usize] as usize;
        child.slot = (encoded & 0x0fu8) as usize;
        child.mode = mode;
        child.relation = if command == 0xc1u8 { 0u8 } else { 1u8 };
        child.parent_index = track_index;
        { let __push_value = child; let __push_at = pending_children.len(); pending_children.resize(__push_at + 1usize, __push_value.clone()); pending_children[__push_at] = __push_value; };
        return false;
    }
    if command == 0xc5u8 {
        // Retail opcode 0xc5 has no handler; only 0xc6 performs a conditional
        // return. Consume-only commands still rely on the generic arg decoder.
        return false;
    }
    if command == 0xc6u8 {
        if condition_holds(track.regs[3usize], args[0usize] as u8) {
            match pop_return(track) {
                Some(address) => track.pc = address,
                None => track.finished = 1u8,
            }
        }
        return track.finished != 0u8;
    }
    if command == 0xc9u8 {
        if track.loop_depth < track.loop_offsets.len() {
            track.loop_offsets[track.loop_depth] = track.pc;
            track.loop_remaining[track.loop_depth] = args[0usize] as u16;
            track.loop_depth += 1usize;
        }
        return false;
    }
    if command == 0xcau8 {
        if track.loop_depth > 0usize {
            let top = track.loop_depth - 1usize;
            let remaining = track.loop_remaining[top];
            if remaining == 0u16 || remaining > 1u16 {
                if remaining > 1u16 {
                    track.loop_remaining[top] -= 1u16;
                }
                track.pc = track.loop_offsets[top];
            } else {
                track.loop_depth -= 1usize;
            }
        }
        return false;
    }
    if command == 0xcbu8 {
        let port = (args[0usize] & 0x0fu32) as usize;
        let value = read_import_port(track, port);
        write_register(track, args[1usize] as usize, value);
        return false;
    }
    if command == 0xccu8 {
        let port = (args[0usize] & 0x0fu32) as usize;
        write_export_port(track, port, args[1usize] as u16);
        return false;
    }
    if command == 0xcdu8 {
        let port = (args[0usize] & 0x0fu32) as usize;
        let flag = if (track.import_flags & (1u16 << port)) != 0u16 {
            1u16
        } else {
            0u16
        };
        write_register(track, 3usize, flag);
        return false;
    }
    if command == 0xceu8 {
        let port = (args[0usize] & 0x0fu32) as usize;
        let flag = if (track.export_flags & (1u16 << port)) != 0u16 {
            1u16
        } else {
            0u16
        };
        write_register(track, 3usize, flag);
        return false;
    }
    if command == 0xcfu8 || command == 0xeau8 {
        track.wait = args[0usize];
        return track.wait > 0u32;
    }
    let _ = tracks_original_len;
    handle_command_tail(data, tracks, track_index, command, args, pending_children)
}

fn handle_command_tail(
    data: &[u8],
    tracks: &mut [TrackState],
    track_index: usize,
    command: u8,
    args: &[u32; 8],
    pending_children: &mut Vec<PendingChild>,
) -> bool {
    if command == 0xd1u8 {
        add_pending_port_write(
            tracks,
            track_index,
            pending_children,
            0u8,
            0usize,
            (args[0usize] & 0x0fu32) as usize,
            args[1usize] as u16,
        );
        return false;
    }
    if command == 0xd2u8 {
        let slot = (args[0usize] >> 4) as usize;
        let port = (args[0usize] & 0x0fu32) as usize;
        let mut item = pending_children.len();
        while item > 0usize {
            item -= 1usize;
            if pending_children[item].relation == 0u8 && pending_children[item].slot == slot {
                { let __push_value = (port, args[1usize] as u16); let __push_at = pending_children[item]
                    .initial_ports.len(); pending_children[item]
                    .initial_ports.resize(__push_at + 1usize, __push_value.clone()); pending_children[item]
                    .initial_ports[__push_at] = __push_value; };
                return false;
            }
        }
        add_pending_port_write(
            tracks,
            track_index,
            pending_children,
            1u8,
            slot,
            port,
            args[1usize] as u16,
        );
        return false;
    }
    if command == 0xd0u8 {
        tracks[track_index].registration = (args[0usize] << 16) | (args[1usize] & 0xffffu32);
    }
    if command == 0xd4u8 {
        let note = args[0usize]
            .wrapping_add(tracks[track_index].effective_transpose as u32 as u16 as u32);
        tracks[track_index].last_note = note as u8;
    }
    if command == 0xd5u8 {
        tracks[track_index].time_relate = if args[0usize] != 0u32 { 1u8 } else { 0u8 };
    }
    if command == 0xd9u8 {
        tracks[track_index].local_transpose = (args[0usize] as u8) as i8 as i16;
    }
    if command == 0xdau8 {
        let slot = (args[0usize] & 0x0fu32) as usize;
        let child = tracks[track_index].children[slot];
        if child != NO_TRACK {
            { let __push_value = child; let __push_at = tracks[track_index].pending_closes.len(); tracks[track_index].pending_closes.resize(__push_at + 1usize, __push_value.clone()); tracks[track_index].pending_closes[__push_at] = __push_value; };
            tracks[track_index].children[slot] = NO_TRACK;
        }
    }
    if command == 0xdfu8 {
        let kind = args[0usize] as usize;
        if kind < tracks[track_index].interrupt_offsets.len() {
            tracks[track_index].interrupt_offsets[kind] = args[1usize] as usize;
        }
    }
    if command == 0xe0u8 {
        let kind = args[0usize] as usize;
        if kind < tracks[track_index].interrupt_offsets.len() {
            tracks[track_index].interrupt_offsets[kind] = NO_TRACK;
        }
    }
    if command == 0xe1u8 {
        tracks[track_index].interrupts_enabled = 1u8;
    }
    if command == 0xe2u8 {
        tracks[track_index].interrupts_enabled = 0u8;
    }
    if command == 0xe3u8 {
        tracks[track_index].interrupts_enabled = 1u8;
        if tracks[track_index].interrupt_depth > 0usize {
            tracks[track_index].interrupt_depth -= 1usize;
            tracks[track_index].pc = tracks[track_index].interrupt_pc[tracks[track_index].interrupt_depth];
            tracks[track_index].wait = tracks[track_index].interrupt_wait[tracks[track_index].interrupt_depth];
        }
        return true;
    }
    if command == 0xe4u8 {
        tracks[track_index].interrupt_repeats = args[0usize] as u8;
        tracks[track_index].interrupt_interval = args[1usize];
        tracks[track_index].interrupt_remaining = args[1usize];
    }
    if command == 0xe7u8 {
        write_register(&mut tracks[track_index], 3usize, 0u16);
    }
    if command == 0xe8u8 {
        let mut slot = 0usize;
        while slot < 8usize {
            clear_voice_slot(&mut tracks[track_index], slot);
            slot += 1usize;
        }
    }
    if command == 0xf0u8 {
        let _ = args[0usize];
    }
    if command == 0xfbu8 {
        skip_printf(data, &mut tracks[track_index]);
    }
    if command == 0xfdu8 {
        let tempo = args[0usize].max(1u32) as u16;
        tracks[track_index].tempo = tempo;
        if tracks[track_index].parent != NO_TRACK {
            tracks[track_index].local_tempo = 1u8;
        }
    }
    if command == 0xfeu8 {
        tracks[track_index].timebase = args[0usize].max(1u32) as u16;
    }
    if command == 0xffu8 {
        tracks[track_index].finished = 1u8;
        return true;
    }
    false
}

fn handle_registered_command(
    data: &[u8],
    tracks: &mut [TrackState],
    tracks_original_len: usize,
    track_index: usize,
    flag: u8,
    pending_children: &mut Vec<PendingChild>,
) -> bool {
    let low = flag & 0x0fu8;
    let use_register = (low & 8u8) != 0u8;
    let command_count = (low & 7u8) as usize + 1usize;
    let command_byte = u8_at(data, tracks[track_index].pc) as u8;
    tracks[track_index].pc += 1usize;
    let command = if use_register {
        read_register(&tracks[track_index], command_byte as usize) as u8
    } else {
        command_byte
    };
    let mut override_types = 0u16;
    if !use_register || command_count != 1usize {
        let mask = u8_at(data, tracks[track_index].pc) as u8;
        tracks[track_index].pc += 1usize;
        let mut item = 0usize;
        while item < command_count {
            if ((mask as u32) & (0x80u32 >> item)) != 0u32 {
                override_types |= 3u16 << (item * 2usize);
            }
            item += 1usize;
        }
    }
    handle_command(
        data,
        tracks,
        tracks_original_len,
        track_index,
        command,
        override_types,
        pending_children,
    )
}

fn process_track_tick(
    data: &[u8],
    tracks: &mut [TrackState],
    tracks_original_len: usize,
    track_index: usize,
    collected_info: &mut SequenceInfo,
    cursor: u64,
    frames_per_tick: f64,
    pending_children: &mut Vec<PendingChild>,
    voice_counter: &mut u32,
) {
    let mut ops = 0usize;
    while ops < 50000usize {
        ops += 1usize;
        let start = tracks[track_index].pc;
        let flag = u8_at(data, start) as u8;
        tracks[track_index].pc = start + 1usize;
        if flag < 0x80u8 {
            let yielded = handle_note_on(
                data,
                tracks,
                track_index,
                start,
                flag,
                collected_info,
                cursor,
                frames_per_tick,
                voice_counter,
            );
            if yielded {
                return;
            }
            continue;
        }
        if (flag & 0xf0u8) == 0x80u8 && (flag & 7u8) == 0u8 {
            if flag == 0x80u8 {
                tracks[track_index].wait = u8_at(data, start + 1usize);
                tracks[track_index].pc = start + 2usize;
            } else {
                tracks[track_index].wait = u16_at(data, start + 1usize);
                tracks[track_index].pc = start + 3usize;
            }
            if tracks[track_index].wait > 0u32 {
                return;
            }
            continue;
        }
        if (flag & 0xf0u8) == 0x80u8 || flag == 0xf9u8 {
            handle_note_off(
                data,
                tracks,
                track_index,
                start,
                flag,
                collected_info,
                cursor,
                frames_per_tick,
            );
            continue;
        }
        if (flag & 0xf0u8) == 0x90u8 {
            parse_time_param(
                data,
                &mut tracks[track_index],
                track_index,
                flag & 0x0fu8,
                cursor,
                frames_per_tick,
                collected_info,
            );
            continue;
        }
        if (flag & 0xf0u8) == 0xa0u8 {
            parse_register_param(data, &mut tracks[track_index], flag & 0x0fu8);
            continue;
        }
        let yielded = if (flag & 0xf0u8) == 0xb0u8 {
            handle_registered_command(
                data,
                tracks,
                tracks_original_len,
                track_index,
                flag,
                pending_children,
            )
        } else {
            handle_command(
                data,
                tracks,
                tracks_original_len,
                track_index,
                flag,
                0u16,
                pending_children,
            )
        };
        if yielded || tracks[track_index].finished != 0u8 {
            return;
        }
    }
}

fn advance_tracks(
    data: &[u8],
    tracks: &mut Vec<TrackState>,
    collected_info: &mut SequenceInfo,
    cursor: u64,
    frames_per_tick: f64,
    voice_counter: &mut u32,
) {
    let tracks_original_len = tracks.len();
    let mut advanced: Vec<u8> = Vec::new();
    advanced.resize(tracks.len(), 0u8);
    let mut index = 0usize;
    while index < tracks.len() {
        if advanced.len() < tracks.len() {
            advanced.resize(tracks.len(), 0u8);
        }
        if tracks[index].finished != 0u8 || tracks[index].active == 0u8 {
            index += 1usize;
            continue;
        }
        if !track_tick_due(tracks, index, &advanced) {
            index += 1usize;
            continue;
        }
        advanced[index] = 1u8;
        advance_timed_parameters(&mut tracks[index]);
        advance_interrupts(&mut tracks[index]);
        let interrupted = begin_pending_interrupt(&mut tracks[index]);
        refresh_effective_transpose(tracks, index);
        let mut ready = true;
        if !interrupted {
            if tracks[index].wait_for_note_end != 0u8 {
                if tracks[index].slots[0usize] != 0u32 {
                    index += 1usize;
                    continue;
                }
                tracks[index].wait_for_note_end = 0u8;
            }
            if tracks[index].wait > 0u32 {
                tracks[index].wait -= 1u32;
            }
            ready = tracks[index].wait == 0u32;
        }
        if !ready {
            index += 1usize;
            continue;
        }
        let mut pending_children = Vec::new();
        process_track_tick(
            data,
            tracks,
            tracks_original_len,
            index,
            collected_info,
            cursor,
            frames_per_tick,
            &mut pending_children,
            voice_counter,
        );
        apply_pending_writes(tracks, index);
        let mut closes = Vec::new();
        index_closes(&mut closes, &mut tracks[index].pending_closes);
        let mut close_item = 0usize;
        while close_item < closes.len() {
            close_track_tree(tracks, closes[close_item]);
            close_item += 1usize;
        }
        open_pending_children(tracks, &pending_children);
        index += 1usize;
    }
    index = 0usize;
    while index < tracks.len() {
        let mut slot = 0usize;
        while slot < 8usize {
            if tracks[index].slots[slot] != 0u32 && tracks[index].voice_infinite[slot] == 0u8 {
                if tracks[index].voice_remaining[slot] > 0u32 {
                    tracks[index].voice_remaining[slot] -= 1u32;
                }
                if tracks[index].voice_remaining[slot] == 0u32 {
                    clear_voice_slot(&mut tracks[index], slot);
                }
            }
            slot += 1usize;
        }
        index += 1usize;
    }
}

fn index_closes(closes: &mut Vec<usize>, source: &mut Vec<usize>) {
    let mut item = 0usize;
    while item < source.len() {
        { let __push_value = source[item]; let __push_at = closes.len(); closes.resize(__push_at + 1usize, __push_value.clone()); closes[__push_at] = __push_value; };
        item += 1usize;
    }
    source.clear();
}

fn any_track_active(tracks: &[TrackState]) -> bool {
    let mut index = 0usize;
    while index < tracks.len() {
        if tracks[index].active != 0u8 && tracks[index].finished == 0u8 {
            return true;
        }
        index += 1usize;
    }
    false
}

pub fn resolve_sound_id(sound_id: u32, sound_table: &[u8]) -> u32 {
    if (sound_id & 0xc000_0000u32) != 0u32 {
        return sound_id;
    }
    let category = ((sound_id >> 12) & 0xffu32) as usize;
    if category >= 16usize || sound_table.len() < 0x50usize {
        return sound_id;
    }
    let table_count = u16_at(sound_table, 6usize + category * 4usize) as usize;
    let first = u16_at(sound_table, 8usize + category * 4usize) as usize;
    let index = (sound_id & 0x03ffu32) as usize;
    if index >= table_count {
        return sound_id;
    }
    let record = 0x50usize + (first + index) * 0x10usize;
    if record + 0x10usize > sound_table.len() {
        return sound_id;
    }
    if (sound_table[0usize] & 1u8) == 0u8 {
        return sound_id;
    }
    let alias = u16_at(sound_table, record + 6usize);
    (sound_id & !0x03ffu32) | alias
}

pub fn collect(data: &[u8], sound_id: u32, sample_rate: u32, max_ticks: u32) -> SequenceInfo {
    let mut collected_info = SequenceInfo {
        tempo: 120u32,
        pulse_rate: 48u32,
        events: Vec::with_capacity(100000usize),
        params: Vec::new(),
        byte_count: data.len() as u32,
        track_count: 1u32,
        sample_rate: sample_rate.max(1u32),
    };
    let mut tracks = Vec::with_capacity(64usize);
    { let __push_value = empty_track(); let __push_at = tracks.len(); tracks.resize(__push_at + 1usize, __push_value.clone()); tracks[__push_at] = __push_value; };
    tracks[0usize].active = 1u8;
    tracks[0usize].pc = 0usize;
    let category = ((sound_id >> 12) & 0x0fu32) as u16;
    let low_id = (sound_id & 0x03ffu32) as u16;
    let mut cursor = 0u64;
    let mut sequence_frame_clock = 0f64;
    let mut tick_no = 0u32;
    let mut triggered = 0u8;
    let mut voice_counter = 0u32;
    while tick_no < max_ticks {
        collected_info.tempo = tracks[0usize].tempo as u32;
        collected_info.pulse_rate = tracks[0usize].timebase as u32;
        let frames_per_tick = (collected_info.sample_rate as f64) * 60f64
            / (collected_info.tempo.max(1u32) as f64)
            / (collected_info.pulse_rate.max(1u32) as f64);
        advance_tracks(
            data,
            &mut tracks,
            &mut collected_info,
            cursor,
            frames_per_tick,
            &mut voice_counter,
        );
        if triggered == 0u8 {
            let dispatcher = find_dispatcher_track(&tracks, category);
            if dispatcher != NO_TRACK {
                write_import_port(&mut tracks[dispatcher], 3usize, 0u16);
                write_import_port(&mut tracks[dispatcher], 6usize, 0u16);
                write_import_port(&mut tracks[dispatcher], 4usize, low_id);
                write_import_port(&mut tracks[dispatcher], 0usize, 1u16);
                triggered = 1u8;
            }
        }
        collected_info.tempo = tracks[0usize].tempo as u32;
        collected_info.pulse_rate = tracks[0usize].timebase as u32;
        let frames_per_tick = (sample_rate.max(1u32) as f64) * 60f64
            / (collected_info.tempo.max(1u32) as f64)
            / (collected_info.pulse_rate.max(1u32) as f64);
        sequence_frame_clock += frames_per_tick;
        cursor = sequence_frame_clock.round().max(1f64) as u64;
        tick_no += 1u32;
        if !any_track_active(&tracks) {
            break;
        }
    }
    collected_info.track_count = tracks.len() as u32;
    collected_info
}

pub struct RenderStats {
    pub event_count: u32,
    pub note_on_count: u32,
    pub wave_count: u32,
    pub fallback_count: u32,
    pub aw_count: u32,
}

struct Voice {
    active: u8,
    track: u8,
    samples: Vec<i16>,
    position: f64,
    step: f64,
    base_step: f64,
    gain: f64,
    age: u32,
    release: u8,
    release_age: u32,
    release_frames: u32,
    gate_frames: u32,
    volume: f32,
    expression: f32,
    pitch: f32,
    pan: f32,
    fxmix: f32,
    dolby: f32,
    looped: u8,
    loop_start: u32,
    loop_end: u32,
    osc_target: u8,
    osc_depth: f32,
    osc_rate: f32,
    osc_bias: f32,
    osc_phase: f64,
    loop_history1: i16,
    loop_history2: i16,
}
impl Clone for Voice {
    fn clone(&self) -> Voice {
        Voice { active: self.active.clone(), track: self.track.clone(), samples: self.samples.clone(), position: self.position.clone(), step: self.step.clone(), base_step: self.base_step.clone(), gain: self.gain.clone(), age: self.age.clone(), release: self.release.clone(), release_age: self.release_age.clone(), release_frames: self.release_frames.clone(), gate_frames: self.gate_frames.clone(), volume: self.volume.clone(), expression: self.expression.clone(), pitch: self.pitch.clone(), pan: self.pan.clone(), fxmix: self.fxmix.clone(), dolby: self.dolby.clone(), looped: self.looped.clone(), loop_start: self.loop_start.clone(), loop_end: self.loop_end.clone(), osc_target: self.osc_target.clone(), osc_depth: self.osc_depth.clone(), osc_rate: self.osc_rate.clone(), osc_bias: self.osc_bias.clone(), osc_phase: self.osc_phase.clone(), loop_history1: self.loop_history1.clone(), loop_history2: self.loop_history2.clone() }
    }
}


fn empty_voice() -> Voice {
    Voice {
        active: 0u8,
        track: 0u8,
        samples: Vec::new(),
        position: 0f64,
        step: 1f64,
        base_step: 1f64,
        gain: 0f64,
        age: 0u32,
        release: 0u8,
        release_age: 0u32,
        release_frames: 4096u32,
        gate_frames: 0u32,
        volume: 1f32,
        expression: 1f32,
        pitch: 0f32,
        pan: 0.5f32,
        fxmix: 0f32,
        dolby: 0f32,
        looped: 0u8,
        loop_start: 0u32,
        loop_end: 0u32,
        osc_target: 0u8,
        osc_depth: 0f32,
        osc_rate: 0f32,
        osc_bias: 0f32,
        osc_phase: 0f64,
        loop_history1: 0i16,
        loop_history2: 0i16,
    }
}

fn voice_slot(track: u8, voice: u8) -> usize {
    track as usize * 8usize + (voice as usize & 7usize)
}

fn assign_voice_param(voice: &mut Voice, index: usize, value: f32) {
    if index == 0usize {
        voice.volume = value;
    } else if index == 1usize {
        voice.pitch = value;
    } else if index == 2usize {
        voice.fxmix = value;
    } else if index == 3usize {
        voice.pan = value;
    } else if index == 4usize {
        voice.dolby = value;
    } else if index == 5usize {
        voice.expression = value;
    }
}

fn set_track_voice_param(voices: &mut [Voice], track: u8, index: usize, value: f32) {
    let mut i = 0usize;
    while i < voices.len() {
        if voices[i].active != 0u8 && voices[i].track == track {
            assign_voice_param(&mut voices[i], index, value);
        }
        i += 1usize;
    }
}

fn bank_release_frames(params: &crate::audio_bank::InstParams, sample_rate: u32) -> u32 {
    let encoded = if params.release != 0u16 {
        params.release as u32
    } else {
        params.rel
    };
    let frames = (encoded as u64 * sample_rate as u64 / 32000u64).max(1u64);
    let limit = sample_rate as u64 * 4u64;
    if frames > limit {
        limit as u32
    } else {
        frames as u32
    }
}

fn note_ratio(note: u8, key: u8) -> f64 {
    let delta = (note as i32 - key as i32) as f64 / 12f64;
    2f64.powf(delta)
}

fn bank_param(value: f32, minimum: f32, maximum: f32, fallback: f32) -> f32 {
    if !value.is_finite() {
        return fallback;
    }
    if value < minimum {
        minimum
    } else if value > maximum {
        maximum
    } else {
        value
    }
}

fn start_voice(
    voices: &mut [Voice],
    set: &crate::audio_bank::BankSet,
    cache: &mut Vec<crate::audio_bank::AwCache>,
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    event: &NoteEvent,
    sample_rate: u32,
    decode_cap: usize,
    stats: &mut RenderStats,
) {
    let slot = voice_slot(event.track, event.voice);
    if slot >= voices.len() {
        return;
    }
    let voice = &mut voices[slot];
    voice.samples = Vec::new();
    voice.active = 1u8;
    voice.track = event.track;
    voice.position = 0f64;
    // JAudio's velocity curve is perceived loudness, so the software path uses
    // velocity squared rather than the old linear approximation.
    let velocity_norm = event.velocity as f64 / 127f64;
    voice.gain = 1000f64 * velocity_norm * velocity_norm;
    voice.age = 0u32;
    voice.release = 0u8;
    voice.release_age = 0u32;
    voice.release_frames = 4096u32;
    voice.gate_frames = event.gate_frames;
    voice.volume = event.volume;
    voice.expression = event.expression;
    voice.pitch = event.pitch;
    voice.pan = event.pan;
    voice.fxmix = event.fxmix;
    voice.dolby = event.dolby;
    voice.looped = 0u8;
    stats.note_on_count += 1;
    let target = match crate::audio_bank::lookup_inst(
        set,
        event.bank as u32,
        event.program as u32,
        event.note,
        event.velocity,
    ) {
        Some(value) => value,
        None => {
            stats.fallback_count += 1;
            voice.active = 0u8;
            return;
        }
    };
    voice.gain *= bank_param(target.2.volume, 0f32, 4f32, 1f32) as f64;
    voice.gain *= bank_param(target.2.effect_volume, 0f32, 4f32, 1f32) as f64;
    voice.release_frames = bank_release_frames(&target.2, sample_rate);
    voice.osc_target = target.2.osc_target;
    voice.osc_depth = bank_param(target.2.osc_depth, -2f32, 2f32, 0f32);
    voice.osc_rate = bank_param(target.2.osc_rate, 0f32, 64f32, 0f32);
    voice.osc_bias = bank_param(target.2.osc_bias, -2f32, 2f32, 0f32);
    voice.osc_phase = 0f64;
    let reference = match crate::audio_bank::wave_ref(set, target.0, target.1) {
        Some(value) => value,
        None => {
            stats.fallback_count += 1;
            voice.active = 0u8;
            return;
        }
    };
    let aw_index = match crate::audio_bank::load_aw(img, table, cache, &reference.aw_name) {
        Ok(value) => value,
        Err(_) => {
            stats.fallback_count += 1;
            voice.active = 0u8;
            return;
        }
    };
    if aw_index >= cache.len() {
        stats.fallback_count += 1;
        voice.active = 0u8;
        return;
    }
    let decoded = crate::audio_bank::decode_wave(&cache[aw_index], &reference, decode_cap);
    if decoded.is_empty() {
        stats.fallback_count += 1;
        voice.active = 0u8;
        return;
    }
    let ratio = if target.2.fixed_pitch != 0u8 {
        1f64
    } else {
        note_ratio(event.note, reference.key)
    };
    let bank_pitch = bank_param(target.2.pitch, 0.125f32, 8f32, 1f32) as f64;
    let effect_pitch = bank_param(target.2.effect_pitch, 0.125f32, 8f32, 1f32) as f64;
    let decoded_len = decoded.len();
    voice.step = ratio
        * bank_pitch
        * effect_pitch
        * (reference.sample_rate as f64)
        / (sample_rate as f64);
    voice.base_step = voice.step;
    let instrument_pan = bank_param(target.2.pan, 0f32, 1f32, 0.5f32);
    let effect_pan = bank_param(target.2.effect_pan, 0f32, 1f32, 0.5f32);
    voice.pan = bank_param(
        (event.pan + instrument_pan + effect_pan) / 3f32,
        0f32,
        1f32,
        0.5f32,
    );
    voice.fxmix = bank_param(
        (event.fxmix + bank_param(target.2.effect_fxmix, 0f32, 1f32, 0f32)) * 0.5f32,
        0f32,
        1f32,
        0f32,
    );
    voice.dolby = bank_param(
        (event.dolby + bank_param(target.2.effect_dolby, 0f32, 1f32, 0f32)) * 0.5f32,
        0f32,
        1f32,
        0f32,
    );
    voice.samples = decoded;
    voice.looped = if reference.looped { 1u8 } else { 0u8 };
    voice.loop_start = reference.loop_start;
    voice.loop_end = reference.loop_end;
    voice.loop_history1 = reference.loop_history1;
    voice.loop_history2 = reference.loop_history2;
    if voice.loop_end as usize > decoded_len {
        voice.loop_end = decoded_len as u32;
    }
    if voice.loop_start >= voice.loop_end {
        voice.loop_start = 0u32;
    }
    stats.wave_count += 1;
    stats.aw_count = cache.len() as u32;
}

pub fn render(
    sequence_info: &SequenceInfo,
    set: &crate::audio_bank::BankSet,
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    sample_rate: u32,
    seconds: u32,
    stats: &mut RenderStats,
    cache: &mut Vec<crate::audio_bank::AwCache>,
) -> Vec<i16> {
    let track_slots = if sequence_info.track_count == 0u32 {
        1usize
    } else if sequence_info.track_count > 64u32 {
        64usize
    } else {
        sequence_info.track_count as usize
    };
    let voice_count = track_slots * 8usize;
    let mut voices: Vec<Voice> = Vec::with_capacity(voice_count);
    let mut i = 0usize;
    while i < voice_count {
        { let __push_value = empty_voice(); let __push_at = voices.len(); voices.resize(__push_at + 1usize, __push_value.clone()); voices[__push_at] = __push_value; };
        i += 1;
    }
    let param_slots = track_slots;
    let mut move_from: Vec<[f32; 6usize]> = Vec::new();
    let mut move_to: Vec<[f32; 6usize]> = Vec::new();
    let mut move_started: Vec<[u32; 6usize]> = Vec::new();
    let mut move_frames: Vec<[u32; 6usize]> = Vec::new();
    i = 0usize;
    while i < param_slots {
        { let __push_value = [0f32; 6usize]; let __push_at = move_from.len(); move_from.resize(__push_at + 1usize, __push_value.clone()); move_from[__push_at] = __push_value; };
        { let __push_value = [0f32; 6usize]; let __push_at = move_to.len(); move_to.resize(__push_at + 1usize, __push_value.clone()); move_to[__push_at] = __push_value; };
        { let __push_value = [0u32; 6usize]; let __push_at = move_started.len(); move_started.resize(__push_at + 1usize, __push_value.clone()); move_started[__push_at] = __push_value; };
        { let __push_value = [0u32; 6usize]; let __push_at = move_frames.len(); move_frames.resize(__push_at + 1usize, __push_value.clone()); move_frames[__push_at] = __push_value; };
        i += 1usize;
    }
    let mut active_moves: Vec<(usize, usize)> = Vec::new();
    let mut last_sample = 0u64;
    i = 0usize;
    while i < sequence_info.events.len() {
        if sequence_info.events[i].at_sample > last_sample {
            last_sample = sequence_info.events[i].at_sample;
        }
        i += 1;
    }
    let cap_frames = (sample_rate * seconds) as usize;
    let decode_seconds = if seconds > 16u32 { 16u32 } else { seconds.max(1u32) };
    let decode_cap = (sample_rate * decode_seconds) as usize;
    let tail_frames = (sample_rate * 2u32) as usize;
    let event_end = last_sample as usize;
    let total_frames = if event_end + tail_frames < cap_frames {
        event_end + tail_frames
    } else {
        cap_frames
    };
    if total_frames < sample_rate as usize {
        return Vec::new();
    }
    let mut out: Vec<i16> = Vec::new();
    out.resize(total_frames.saturating_mul(2usize), 0i16);
    let mut event_index = 0usize;
    let mut param_index = 0usize;
    let mut frame = 0usize;
    while frame < total_frames {
        while event_index < sequence_info.events.len() && sequence_info.events[event_index].at_sample as usize <= frame {
            let event = &sequence_info.events[event_index];
            stats.event_count += 1;
            if event.kind == 1u8 {
                start_voice(
                    &mut voices,
                    set,
                    cache,
                    img,
                    table,
                    event,
                    sample_rate,
                    decode_cap,
                    stats,
                );
            } else {
                let slot = voice_slot(event.track, event.voice);
                if slot < voices.len() {
                    voices[slot].release = 1u8;
                    voices[slot].release_age = 0u32;
                    if event.gate_frames > 0u32 {
                        voices[slot].release_frames = event.gate_frames.max(1u32);
                    }
                }
            }
            event_index += 1;
        }
        while param_index < sequence_info.params.len()
            && sequence_info.params[param_index].at_sample as usize <= frame
        {
            let change = &sequence_info.params[param_index];
            let index = param_event_index(change.target);
            let track = change.track as usize;
            if index < 6usize && track < param_slots {
                move_from[track][index] = change.from;
                move_to[track][index] = change.value;
                move_started[track][index] = frame as u32;
                move_frames[track][index] = change.frames;
                if change.frames == 0u32 {
                    set_track_voice_param(&mut voices, change.track, index, change.value);
                } else {
                    set_track_voice_param(&mut voices, change.track, index, change.from);
                    { let __push_value = (track, index); let __push_at = active_moves.len(); active_moves.resize(__push_at + 1usize, __push_value.clone()); active_moves[__push_at] = __push_value; };
                }
            }
            param_index += 1;
        }
        let mut move_item = 0usize;
        while move_item < active_moves.len() {
            let track = active_moves[move_item].0;
            let index = active_moves[move_item].1;
            let length = move_frames[track][index];
            let elapsed = (frame as u32).saturating_sub(move_started[track][index]);
            let fraction = if elapsed >= length {
                1f32
            } else if length == 0u32 {
                0f32
            } else {
                elapsed as f32 / length as f32
            };
            let value = move_from[track][index]
                + (move_to[track][index] - move_from[track][index]) * fraction;
            set_track_voice_param(&mut voices, track as u8, index, value);
            if elapsed >= length || length == 0u32 {
                move_frames[track][index] = 0u32;
                let last = active_moves.len() - 1usize;
                active_moves[move_item] = active_moves[last];
                active_moves.pop();
            } else {
                move_item += 1usize;
            }
        }
        let mut mixed_left = 0f64;
        let mut mixed_right = 0f64;
        let mut vi = 0usize;
        while vi < voices.len() {
            if voices[vi].active != 0 {
                if voices[vi].gate_frames != 0u32
                    && voices[vi].release == 0u8
                    && voices[vi].age >= voices[vi].gate_frames
                {
                    voices[vi].release = 1u8;
                    voices[vi].release_age = 0u32;
                }
                let mut envelope = 1f64;
                if voices[vi].age < 512u32 {
                    envelope = voices[vi].age as f64 / 512f64;
                }
                let release_length = voices[vi].release_frames.max(1u32);
                if voices[vi].release != 0 {
                    if voices[vi].release_age >= release_length {
                        voices[vi].active = 0u8;
                        voices[vi].samples = Vec::new();
                        envelope = 0f64;
                    } else {
                        envelope = envelope
                            * (1f64 - voices[vi].release_age as f64 / release_length as f64);
                    }
                }
                if voices[vi].age > (sample_rate * 3u32) {
                    voices[vi].active = 0u8;
                    voices[vi].samples = Vec::new();
                    envelope = 0f64;
                }
                let at = voices[vi].position as usize;
                let mut sample_value_local = 0f64;
                if at < voices[vi].samples.len() {
                    sample_value_local = voices[vi].samples[at] as f64 / 32768f64;
                }
                if voices[vi].looped != 0u8 {
                    let history = if at == voices[vi].loop_start as usize {
                        voices[vi].loop_history1
                    } else if at == voices[vi].loop_start as usize + 1usize {
                        voices[vi].loop_history2
                    } else {
                        0i16
                    };
                    if history != 0i16 {
                        sample_value_local = sample_value_local * 0.75f64 + history as f64 / 32768f64 * 0.25f64;
                    }
                }
                let mut volume = bank_param(voices[vi].volume, 0f32, 2f32, 1f32) as f64;
                let expression = bank_param(voices[vi].expression, 0f32, 2f32, 1f32) as f64;
                let mut pitch = bank_param(voices[vi].pitch, -8f32, 8f32, 0f32) as f64;
                let mut pan = bank_param(voices[vi].pan, 0f32, 1f32, 0.5f32) as f64;
                let mut fxmix = bank_param(voices[vi].fxmix, 0f32, 1f32, 0f32) as f64;
                let mut dolby = bank_param(voices[vi].dolby, 0f32, 1f32, 0f32) as f64;
                if voices[vi].osc_depth != 0f32 && voices[vi].osc_rate > 0f32 {
                    voices[vi].osc_phase += 6.283185307179586f64
                        * (voices[vi].osc_rate as f64 * 0.25f64)
                        / (sample_rate.max(1u32) as f64);
                    let wave = voices[vi].osc_phase.sin() * voices[vi].osc_depth as f64
                        + voices[vi].osc_bias as f64;
                    let target = voices[vi].osc_target;
                    if target == 0u8 {
                        volume *= 1f64 + wave;
                    } else if target == 1u8 {
                        pitch += wave;
                    } else if target == 2u8 {
                        pan += wave * 0.25f64;
                    } else if target == 3u8 {
                        fxmix += wave * 0.25f64;
                    } else if target == 4u8 {
                        dolby += wave * 0.25f64;
                    }
                }
                voices[vi].step = voices[vi].base_step * 2f64.powf(pitch * 4f64);
                let value = sample_value_local * envelope * voices[vi].gain * volume * expression;
                let pan = bank_param(pan as f32, 0f32, 1f32, 0.5f32) as f64;
                let fxmix = bank_param(fxmix as f32, 0f32, 1f32, 0f32) as f64;
                let dolby = bank_param(dolby as f32, 0f32, 1f32, 0f32) as f64;
                let left_gain = 2f64 * (1f64 - pan);
                let right_gain = 2f64 * pan;
                let mut left = value * left_gain + value * right_gain * fxmix * 0.25f64;
                let mut right = value * right_gain + value * left_gain * fxmix * 0.25f64;
                left *= 1f64 - dolby * 0.25f64;
                right *= 1f64 - dolby * 0.25f64;
                mixed_left += left;
                mixed_right += right;
                voices[vi].position += voices[vi].step;
                if voices[vi].looped != 0
                    && voices[vi].loop_end > voices[vi].loop_start
                    && voices[vi].position >= voices[vi].loop_end as f64
                {
                    voices[vi].position = voices[vi].loop_start as f64;
                }
                voices[vi].age += 1u32;
                if voices[vi].release != 0 {
                    voices[vi].release_age += 1u32;
                }
            }
            vi += 1;
        }
        let left = if mixed_left > 32767f64 {
            32767i16
        } else if mixed_left < -32768f64 {
            -32768i16
        } else {
            mixed_left as i16
        };
        let right = if mixed_right > 32767f64 {
            32767i16
        } else if mixed_right < -32768f64 {
            -32768i16
        } else {
            mixed_right as i16
        };
        out[frame * 2usize] = left;
        out[frame * 2usize + 1usize] = right;
        frame += 1;
    }
    out
}
