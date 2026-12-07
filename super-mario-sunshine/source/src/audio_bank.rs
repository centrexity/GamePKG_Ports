// Disc-backed instrument/wave lookup. IBNK programs select key/velocity
// regions and a virtual wave id; WSYS C-DF records map that id to the AW
// archive entry that owns the sample. No Nintendo tables are embedded here.

pub struct BankSet {
    pub banks: Vec<Vec<u8>>,
    pub bank_wsys: Vec<usize>,
    pub systems: Vec<Vec<u8>>,
}

pub struct WaveRef {
    pub aw_name: Vec<u8>,
    pub wave_offset: usize,
    pub wave_size: usize,
    pub sample_rate: u32,
    pub key: u8,
    pub kind: u8,
    pub looped: bool,
    pub loop_start: u32,
    pub loop_end: u32,
    pub sample_count: u32,
    pub loop_history1: i16,
    pub loop_history2: i16,
    pub load_flag: u32,
}

pub struct AwCache {
    pub name: Vec<u8>,
    pub data: Vec<u8>,
}
impl Clone for AwCache {
    fn clone(&self) -> AwCache {
        AwCache { name: self.name.clone(), data: self.data.clone() }
    }
}


// Region parameters that the retail bank reader passes to the channel at
// note-on. Volume and pitch are instrument/region products; percussion is
// fixed-pitch and carries its own pan and direct release.
pub struct InstParams {
    pub volume: f32,
    pub pitch: f32,
    pub pan: f32,
    pub release: u16,
    pub fixed_pitch: u8,
    pub ads: u32,
    pub rel: u32,
    pub effect_volume: f32,
    pub effect_pitch: f32,
    pub effect_pan: f32,
    pub effect_fxmix: f32,
    pub effect_dolby: f32,
    pub osc_target: u8,
    pub osc_depth: f32,
    pub osc_rate: f32,
    pub osc_bias: f32,
}

fn get_u8(data: &[u8], at: usize) -> u32 {
    if at < data.len() {
        data[at] as u32
    } else {
        0u32
    }
}

fn be16(data: &[u8], at: usize) -> u32 {
    (get_u8(data, at) << 8) | get_u8(data, at + 1)
}

fn be32(data: &[u8], at: usize) -> u32 {
    (get_u8(data, at) << 24)
        | (get_u8(data, at + 1) << 16)
        | (get_u8(data, at + 2) << 8)
        | get_u8(data, at + 3)
}

fn f32_at(data: &[u8], at: usize) -> f32 {
    crate::aaf::f32_from_bits(be32(data, at))
}

fn copy_bytes(data: &[u8], at: usize, length: usize) -> Vec<u8> {
    let mut copy_size = length;
    if at >= data.len() {
        copy_size = 0usize;
    } else if copy_size > data.len() - at {
        copy_size = data.len() - at;
    }
    let mut out: Vec<u8> = Vec::new();
    out.resize(copy_size, 0u8);
    let mut i = 0usize;
    while i < copy_size {
        out[i] = data[at + i];
        i += 1;
    }
    out
}

fn has_magic(data: &[u8], at: usize, a: u8, b: u8, c: u8, d: u8) -> bool {
    if at > data.len() || data.len() - at < 4 {
        return false;
    }
    data[at] == a && data[at + 1] == b && data[at + 2] == c && data[at + 3] == d
}

pub fn build(aaf: &crate::aaf::Aaf) -> BankSet {
    let mut set = BankSet {
        banks: Vec::new(),
        bank_wsys: Vec::new(),
        systems: Vec::new(),
    };
    set.banks.resize(aaf.banks.len(), Vec::new());
    set.bank_wsys.resize(aaf.banks.len(), 0usize);
    set.systems.resize(aaf.wave_systems.len(), Vec::new());
    let mut i = 0usize;
    while i < aaf.banks.len() {
        let reference = &aaf.banks[i];
        if reference.size == 0 {
            set.banks[i] = Vec::new();
        } else {
            let start = reference.offset;
            let end = start + reference.size;
            if end <= aaf.raw.len() {
                set.banks[i] = copy_bytes(&aaf.raw, start, reference.size);
            } else {
                set.banks[i] = Vec::new();
            }
        }
        set.bank_wsys[i] = reference.wsys_index;
        i += 1;
    }
    i = 0usize;
    while i < aaf.wave_systems.len() {
        let reference = &aaf.wave_systems[i];
        let end = reference.offset + reference.size;
        if end <= aaf.raw.len() {
            set.systems[i] = copy_bytes(&aaf.raw, reference.offset, reference.size);
        } else {
            set.systems[i] = Vec::new();
        }
        i += 1;
    }
    set
}

fn bank_slot(bank: &[u8], program: usize) -> Option<usize> {
    if bank.len() < 0x3b8
        || !has_magic(bank, 0x20usize, b'B', b'A', b'N', b'K')
        || program >= 0x80usize
    {
        return None;
    }
    let at = 0x24usize + program * 4usize;
    if at + 4usize > bank.len() {
        return None;
    }
    Some(at)
}

fn percussion_slot(bank: &[u8], program: usize) -> Option<usize> {
    if bank.len() < 0x3b8usize
        || !has_magic(bank, 0x20usize, b'B', b'A', b'N', b'K')
        || program < 0xe4usize
        || program > 0xefusize
    {
        return None;
    }
    Some(0x3b4usize + (program - 0xe4usize) * 4usize)
}

fn instrument_for(bank: &[u8], program: usize) -> Option<usize> {
    let pointer_slot = if program < 0x80usize {
        match bank_slot(bank, program) {
            Some(value) => value,
            None => return None,
        }
    } else {
        match percussion_slot(bank, program) {
            Some(value) => value,
            None => return None,
        }
    };
    if pointer_slot + 4usize > bank.len() {
        return None;
    }
    let at = be32(bank, pointer_slot) as usize;
    if at > bank.len() || bank.len() - at < 0x2cusize {
        return None;
    }
    let ok = if program < 0x80usize {
        has_magic(bank, at, b'I', b'N', b'S', b'T')
    } else {
        has_magic(bank, at, b'P', b'E', b'R', b'2')
    };
    if ok {
        Some(at)
    } else {
        None
    }
}

fn choose_region(bank: &[u8], table: usize, region_count: usize, value: u8) -> Option<usize> {
    if region_count == 0usize
        || region_count > 256usize
        || table > bank.len()
        || region_count > (bank.len() - table) / 4usize
    {
        return None;
    }
    let mut pick = None;
    let mut i = 0usize;
    while i < region_count {
        let entry = table + i * 4usize;
        let region = be32(bank, entry) as usize;
        if region < bank.len() {
            pick = Some(region);
            if value <= bank[region] {
                return Some(region);
            }
        }
        i += 1;
    }
    pick
}

fn select_key_region(bank: &[u8], instrument: usize, note: u8) -> Option<usize> {
    if instrument > bank.len() || bank.len() - instrument < 0x2cusize {
        return None;
    }
    let key_count = be32(bank, instrument + 0x28usize) as usize;
    let picked = match choose_region(bank, instrument + 0x2cusize, key_count, note) {
        Some(value) => value,
        None => return None,
    };
    if picked > bank.len() || bank.len() - picked < 0x08usize {
        return None;
    }
    Some(picked)
}

fn select_velocity_region(bank: &[u8], key_region: usize, velocity: u8) -> Option<usize> {
    if key_region > bank.len() || bank.len() - key_region < 0x08usize {
        return None;
    }
    let velocity_count = be32(bank, key_region + 4usize) as usize;
    let picked = match choose_region(bank, key_region + 8usize, velocity_count, velocity) {
        Some(value) => value,
        None => return None,
    };
    if picked > bank.len() || bank.len() - picked < 0x08usize {
        return None;
    }
    Some(picked)
}

fn select_percussion_region(
    bank: &[u8],
    instrument: usize,
    note: u8,
    velocity: u8,
) -> Option<usize> {
    if instrument > bank.len() || bank.len() - instrument < 0x88usize {
        return None;
    }
    let key_at = instrument + 0x88usize + note as usize * 4usize;
    if key_at > bank.len() || bank.len() - key_at < 4usize {
        return None;
    }
    let key_region = be32(bank, key_at) as usize;
    if key_region > bank.len() || bank.len() - key_region < 0x18usize {
        return None;
    }
    let velocity_count = be32(bank, key_region + 0x10usize) as usize;
    let picked = match choose_region(bank, key_region + 0x14usize, velocity_count, velocity) {
        Some(value) => value,
        None => return None,
    };
    if picked > bank.len() || bank.len() - picked < 0x08usize {
        return None;
    }
    Some(picked)
}

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        fallback
    }
}

fn bounded_effect(value: f32) -> f32 {
    let v = finite_or(value, 1f32);
    if v < 0f32 {
        0f32
    } else if v > 2f32 {
        2f32
    } else {
        v
    }
}

// TRand is random in retail. The software renderer is deterministic, so use
// the midpoint of the serialized base/width range rather than pretending to
// reproduce the console PRNG seed.
fn rand_effect_y(bank: &[u8], at: usize) -> Option<(u8, f32)> {
    if at == 0usize || at > bank.len() || bank.len() - at < 0x10usize {
        return None;
    }
    let base = finite_or(f32_at(bank, at + 4usize), 1f32);
    let width = finite_or(f32_at(bank, at + 8usize), 0f32);
    Some((bank[at], bounded_effect(base + width * 0.5f32)))
}

// TSense::getY from JASInstSense.cpp, with key/velocity as the two sources.
fn sense_effect_y(bank: &[u8], at: usize, note: u8, velocity: u8) -> Option<(u8, f32)> {
    if at == 0usize || at > bank.len() || bank.len() - at < 0x0cusize {
        return None;
    }
    let source = bank[at + 1usize];
    let center = bank[at + 2usize];
    let x = if source == 1u8 {
        velocity as i32
    } else if source == 2u8 {
        note as i32
    } else {
        0i32
    };
    let low = finite_or(f32_at(bank, at + 4usize), 1f32);
    let high = finite_or(f32_at(bank, at + 8usize), 1f32);
    let value = if center == 0u8 || center == 127u8 {
        low + x as f32 * (high - low) / 127f32
    } else if x < center as i32 {
        low + (1f32 - low) * (x as f32 / center as f32)
    } else {
        (high - 1f32) * ((x - center as i32) as f32 / (127usize - center as usize) as f32) + 1f32
    };
    Some((bank[at], bounded_effect(value)))
}

fn apply_effect(params: &mut InstParams, target: u8, value: f32) {
    let bounded = bounded_effect(value);
    if target == 0u8 {
        params.effect_volume *= bounded;
    } else if target == 1u8 {
        params.effect_pitch *= bounded;
    } else if target == 2u8 {
        params.effect_pan = bounded.min(1f32);
    } else if target == 3u8 {
        params.effect_fxmix = bounded.min(1f32);
    } else if target == 4u8 {
        params.effect_dolby = bounded.min(1f32);
    }
}

fn oscillator_params(bank: &[u8], at: usize) -> (u8, f32, f32, f32) {
    if at == 0usize || at > bank.len() || bank.len() - at < 0x18usize {
        return (0u8, 0f32, 0f32, 0f32);
    }
    let target = bank[at];
    let rate = finite_or(f32_at(bank, at + 4usize), 0f32);
    let depth = finite_or(f32_at(bank, at + 0x10usize), 0f32);
    let bias = finite_or(f32_at(bank, at + 0x14usize), 0f32);
    (target, depth, rate, bias)
}

fn inst_params(
    bank: &[u8],
    program: usize,
    instrument: usize,
    vmap: usize,
    note: u8,
    velocity: u8,
) -> InstParams {
    let region_volume = finite_or(f32_at(bank, vmap + 8usize), 1f32);
    let region_pitch = finite_or(f32_at(bank, vmap + 0x0cusize), 1f32);
    let mut params = InstParams {
        volume: region_volume,
        pitch: region_pitch,
        pan: 0.5f32,
        release: 1000u16,
        fixed_pitch: 0u8,
        ads: 0u32,
        rel: 0u32,
        effect_volume: 1f32,
        effect_pitch: 1f32,
        effect_pan: 0.5f32,
        effect_fxmix: 0f32,
        effect_dolby: 0f32,
        osc_target: 0u8,
        osc_depth: 0f32,
        osc_rate: 0f32,
        osc_bias: 0f32,
    };
    if program < 0x80usize {
        let base_volume = finite_or(f32_at(bank, instrument + 8usize), 1f32);
        let base_pitch = finite_or(f32_at(bank, instrument + 0x0cusize), 1f32);
        let oscillator = be32(bank, instrument + 0x10usize) as usize;
        let has_oscillator = oscillator != 0usize && oscillator <= bank.len()
            && bank.len() - oscillator >= 0x10usize;
        params.volume = base_volume * region_volume;
        params.pitch = base_pitch * region_pitch;
        params.release = 0u16;
        if has_oscillator {
            params.ads = be32(bank, oscillator + 8usize);
            params.rel = be32(bank, oscillator + 0x0cusize);
            let osc = oscillator_params(bank, oscillator);
            params.osc_target = osc.0;
            params.osc_depth = osc.1;
            params.osc_rate = osc.2;
            params.osc_bias = osc.3;
        }
        let rand0 = be32(bank, instrument + 0x18usize) as usize;
        let rand1 = be32(bank, instrument + 0x1cusize) as usize;
        let sense0 = be32(bank, instrument + 0x20usize) as usize;
        let sense1 = be32(bank, instrument + 0x24usize) as usize;
        if let Some((target, value)) = rand_effect_y(bank, rand0) {
            apply_effect(&mut params, target, value);
        }
        if let Some((target, value)) = rand_effect_y(bank, rand1) {
            apply_effect(&mut params, target, value);
        }
        if let Some((target, value)) = sense_effect_y(bank, sense0, note, velocity) {
            apply_effect(&mut params, target, value);
        }
        if let Some((target, value)) = sense_effect_y(bank, sense1, note, velocity) {
            apply_effect(&mut params, target, value);
        }
    } else {
        let key_at = instrument + 0x88usize + note as usize * 4usize;
        let pmap = if key_at + 4usize <= bank.len() {
            be32(bank, key_at) as usize
        } else {
            0usize
        };
        if pmap <= bank.len() && bank.len() - pmap >= 0x18usize {
            let base_volume = finite_or(f32_at(bank, pmap), 1f32);
            let base_pitch = finite_or(f32_at(bank, pmap + 4usize), 1f32);
            let pan_at = instrument + 0x288usize + note as usize;
            let release_at = instrument + 0x308usize + note as usize * 2usize;
            params.volume = base_volume * region_volume;
            params.pitch = base_pitch * region_pitch;
            params.pan = if pan_at < bank.len() {
                bank[pan_at] as f32 / 127f32
            } else {
                0.5f32
            };
            params.release = if release_at + 2usize <= bank.len() {
                be16(bank, release_at) as u16
            } else {
                1000u16
            };
            params.fixed_pitch = 1u8;
            let rand0 = be32(bank, pmap + 8usize) as usize;
            let rand1 = be32(bank, pmap + 0x0cusize) as usize;
            if let Some((target, value)) = rand_effect_y(bank, rand0) {
                apply_effect(&mut params, target, value);
            }
            if let Some((target, value)) = rand_effect_y(bank, rand1) {
                apply_effect(&mut params, target, value);
            }
        } else {
            params.fixed_pitch = 1u8;
        }
    }
    params
}

fn lookup_inst_data(
    set: &BankSet,
    bank_id: u32,
    program: u32,
    note: u8,
    velocity: u8,
) -> Option<(usize, u16, InstParams)> {
    if program >= 0x100u32 || set.bank_wsys.is_empty() {
        return None;
    }
    let mut bank_index = 0usize;
    let mut found_bank = false;
    while bank_index < set.banks.len() {
        let bank = &set.banks[bank_index];
        if bank.len() >= 0x24usize
            && has_magic(bank, 0x20usize, b'B', b'A', b'N', b'K')
            && be32(bank, 8usize) == bank_id
        {
            found_bank = true;
            break;
        }
        bank_index += 1;
    }
    if !found_bank || bank_index >= set.bank_wsys.len() {
        return None;
    }
    let bank = &set.banks[bank_index];
    let instrument = match instrument_for(bank, program as usize) {
        Some(value) => value,
        None => return None,
    };
    let vmap = if program < 0x80u32 {
        let key_region = match select_key_region(bank, instrument, note) {
            Some(value) => value,
            None => return None,
        };
        match select_velocity_region(bank, key_region, velocity) {
            Some(value) => value,
            None => return None,
        }
    } else {
        match select_percussion_region(bank, instrument, note, velocity) {
            Some(value) => value,
            None => return None,
        }
    };
    let wave = be16(bank, vmap + 6usize) as u16;
    let params = inst_params(bank, program as usize, instrument, vmap, note, velocity);
    Some((set.bank_wsys[bank_index], wave, params))
}

pub fn lookup_inst(
    set: &BankSet,
    bank_id: u32,
    program: u32,
    note: u8,
    velocity: u8,
) -> Option<(usize, u16, InstParams)> {
    lookup_inst_data(set, bank_id, program, note, velocity)
}

pub fn lookup_wave(
    set: &BankSet,
    bank_id: u32,
    program: u32,
    note: u8,
    velocity: u8,
) -> Option<(usize, u16)> {
    match lookup_inst_data(set, bank_id, program, note, velocity) {
        Some((system, wave, _)) => Some((system, wave)),
        None => None,
    }
}

fn aw_record(system: &[u8], wave_id: u16) -> Option<(usize, usize)> {
    if system.len() < 0x18usize
        || !has_magic(system, 0usize, b'W', b'S', b'Y', b'S')
    {
        return None;
    }
    let winf = be32(system, 0x10usize) as usize;
    let wbct = be32(system, 0x14usize) as usize;
    if winf > system.len()
        || system.len() - winf < 0x08usize
        || wbct > system.len()
        || system.len() - wbct < 0x10usize
    {
        return None;
    }
    let mut groups = be32(system, winf + 4usize) as usize;
    if groups > 64usize {
        groups = 64usize;
    }
    let scene_groups = be32(system, wbct + 8usize) as usize;
    if scene_groups < groups {
        groups = scene_groups;
    }
    if groups == 0usize || winf + 8usize + groups * 4usize > system.len() {
        return None;
    }
    let mut group = 0usize;
    while group < groups {
        let archive = be32(system, winf + 8usize + group * 4usize) as usize;
        let scene = be32(system, wbct + 0x0cusize + group * 4usize) as usize;
        if archive <= system.len()
            && system.len() - archive >= 0x78usize
            && scene <= system.len()
            && system.len() - scene >= 0x10usize
        {
            let control = be32(system, scene + 0x0cusize) as usize;
            if control <= system.len() && system.len() - control >= 0x08usize {
                let record_count = be32(system, control + 4usize) as usize;
                let table = control + 8usize;
                if record_count <= 4096usize
                    && table <= system.len()
                    && record_count <= (system.len() - table) / 4usize
                {
                    let archive_waves = be32(system, archive + 0x70usize) as usize;
                    let mut i = 0usize;
                    while i < record_count {
                        let entry = be32(system, table + i * 4usize) as usize;
                        if entry <= system.len() && system.len() - entry >= 4usize {
                            let mapped = be32(system, entry);
                            let virtual_id = mapped as u16;
                            if virtual_id == wave_id && i < archive_waves && i < 4096usize {
                                let record_slot = archive + 0x74usize + i * 4usize;
                                if record_slot + 4usize <= system.len() {
                                    let record = be32(system, record_slot) as usize;
                                    if record <= system.len()
                                        && system.len() - record >= 0x2cusize
                                    {
                                        return Some((archive, record));
                                    }
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
        }
        group += 1;
    }
    None
}

pub fn wave_ref(set: &BankSet, system_index: usize, wave_index: u16) -> Option<WaveRef> {
    if system_index >= set.systems.len() {
        return None;
    }
    let system = &set.systems[system_index];
    let pair = match aw_record(system, wave_index) {
        Some(value) => value,
        None => return None,
    };
    let archive = pair.0;
    let wave_at = pair.1;
    let rate_value = f32_at(system, wave_at + 4usize);
    if !(rate_value >= 4000.0f32 && rate_value <= 96000.0f32) {
        return None;
    }
    let mut name: Vec<u8> = Vec::new();
    let mut name_length = 0usize;
    while name_length < 0x74usize && archive + name_length < system.len() {
        let ch = system[archive + name_length];
        if ch == 0 {
            break;
        }
        name_length += 1;
    }
    name.resize(name_length, 0u8);
    let mut i = 0usize;
    while i < name_length {
        name[i] = system[archive + i];
        i += 1;
    }
    let wave_offset = be32(system, wave_at + 8usize) as usize;
    let wave_size = be32(system, wave_at + 0x0cusize) as usize;
    if wave_size == 0usize || wave_size > 4usize * 1024usize * 1024usize {
        return None;
    }
    Some(WaveRef {
        aw_name: name,
        wave_offset,
        wave_size,
        sample_rate: rate_value as u32,
        key: get_u8(system, wave_at + 2usize) as u8,
        kind: get_u8(system, wave_at + 1usize) as u8,
        looped: be32(system, wave_at + 0x10usize) != 0u32,
        loop_start: be32(system, wave_at + 0x14usize),
        loop_end: be32(system, wave_at + 0x18usize),
        sample_count: be32(system, wave_at + 0x1cusize),
        loop_history1: (be16(system, wave_at + 0x20usize) as u16) as i16,
        loop_history2: (be16(system, wave_at + 0x22usize) as u16) as i16,
        load_flag: be32(system, wave_at + 0x24usize),
    })
}

fn aw_path(name: &[u8]) -> Vec<u8> {
    let prefix = b"/AudioRes/Banks/";
    let mut limit = name.len();
    if limit > 0x74usize {
        limit = 0x74usize;
    }
    let mut path: Vec<u8> = Vec::new();
    path.resize(prefix.len() + limit, 0u8);
    let mut i = 0usize;
    while i < prefix.len() {
        path[i] = prefix[i];
        i += 1;
    }
    i = 0usize;
    while i < limit {
        path[prefix.len() + i] = name[i];
        i += 1;
    }
    path
}

pub fn load_aw(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    cache: &mut Vec<AwCache>,
    name: &[u8],
) -> std::result::Result<usize, i32> {
    let mut i = 0usize;
    while i < cache.len() {
        let mut identical = cache[i].name.len() == name.len();
        let mut j = 0usize;
        while identical && j < name.len() {
            if cache[i].name[j] != name[j] {
                identical = false;
            }
            j += 1;
        }
        if identical {
            return Ok(i);
        }
        i += 1;
    }
    if cache.len() >= 24usize {
        return Err(-5);
    }
    let path = aw_path(name);
    let index = match crate::fst::find(table, &path) {
        Some(value) => value,
        None => return Err(-5),
    };
    let length = crate::fst::file_length(table, index);
    if length == 0u64 || length > 32u64 * 1024u64 * 1024u64 {
        return Err(-5);
    }
    let mut data: Vec<u8> = Vec::new();
    data.resize(length as usize, 0u8);
    let mut offset = 0u64;
    while offset < length {
        let mut chunk = [0u8; 65536];
        let mut want = length - offset;
        if want > 65536u64 {
            want = 65536u64;
        }
        let got = crate::fst::read_file(img, table, index, offset, &mut chunk[..want as usize])?;
        if got == 0usize || got > want as usize {
            return Err(-3);
        }
        let mut at = 0usize;
        while at < got {
            data[offset as usize + at] = chunk[at];
            at += 1;
        }
        offset += got as u64;
    }
    let mut stored_name: Vec<u8> = Vec::new();
    stored_name.resize(name.len(), 0u8);
    i = 0usize;
    while i < name.len() {
        stored_name[i] = name[i];
        i += 1;
    }
    { let __push_value = AwCache {
        name: stored_name,
        data,
    }; let __push_at = cache.len(); cache.resize(__push_at + 1usize, __push_value.clone()); cache[__push_at] = __push_value; };
    Ok(cache.len() - 1usize)
}

pub fn decode_wave(aw: &AwCache, wave: &WaveRef, cap: usize) -> Vec<i16> {
    crate::audio_wave::decode_wave(aw, wave, cap)
}
