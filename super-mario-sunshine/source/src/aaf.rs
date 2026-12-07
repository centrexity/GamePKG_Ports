// Minimal, bounds-checked reader for the JAudio AAF directory and its BARC
// sequence index. All data comes from the disc copy of nintendo.arc/szs; no
// Nintendo tables or code are embedded here.

pub struct BlobRef {
    pub offset: usize,
    pub size: usize,
}
impl Clone for BlobRef {
    fn clone(&self) -> BlobRef {
        BlobRef { offset: self.offset.clone(), size: self.size.clone() }
    }
}


pub struct BankRef {
    pub offset: usize,
    pub size: usize,
    pub wsys_index: usize,
}
impl Clone for BankRef {
    fn clone(&self) -> BankRef {
        BankRef { offset: self.offset.clone(), size: self.size.clone(), wsys_index: self.wsys_index.clone() }
    }
}


pub struct Aaf {
    pub raw: Vec<u8>,
    pub sound_table_offset: usize,
    pub sound_table_size: usize,
    pub sequence_offset: usize,
    pub sequence_size: usize,
    pub banks: Vec<BankRef>,
    pub wave_systems: Vec<BlobRef>,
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

fn valid_span(data: &[u8], offset: u32, size: u32) -> bool {
    let start = offset as usize;
    let length = size as usize;
    start <= data.len() && length <= data.len() - start
}

pub fn f32_from_bits(bits: u32) -> f32 {
    let exponent = (bits >> 23) & 0xffu32;
    if exponent == 255u32 {
        return 0f32;
    }
    f32::from_bits(bits)
}

pub fn parse(data: &[u8]) -> std::result::Result<Aaf, i32> {
    if data.len() < 16 {
        return Err(-5);
    }
    let mut out = Aaf {
        raw: Vec::with_capacity(data.len()),
        sound_table_offset: 0usize,
        sound_table_size: 0usize,
        sequence_offset: 0usize,
        sequence_size: 0usize,
        banks: Vec::with_capacity(256usize),
        wave_systems: Vec::with_capacity(256usize),
    };
    let mut at = 0usize;
    while at + 4 <= data.len() {
        let kind = be32(data, at);
        at += 4;
        if kind == 0 {
            break;
        }
        if kind == 2 || kind == 3 {
            let mut entry_count = 0usize;
            while entry_count < 256 && at + 4 <= data.len() {
                let offset = be32(data, at);
                at += 4;
                if offset == 0 {
                    break;
                }
                if at + 8 > data.len() {
                    return Err(-5);
                }
                let size = be32(data, at);
                let extra = be32(data, at + 4);
                at += 8;
                if !valid_span(data, offset, size) {
                    return Err(-5);
                }
                if kind == 2 {
                    { let __push_value = BankRef {
                        offset: offset as usize,
                        size: size as usize,
                        wsys_index: extra as usize,
                    }; let __push_at = out.banks.len(); out.banks.resize(__push_at + 1usize, __push_value.clone()); out.banks[__push_at] = __push_value; };
                } else {
                    { let __push_value = BlobRef {
                        offset: offset as usize,
                        size: size as usize,
                    }; let __push_at = out.wave_systems.len(); out.wave_systems.resize(__push_at + 1usize, __push_value.clone()); out.wave_systems[__push_at] = __push_value; };
                }
                entry_count += 1;
            }
            if entry_count >= 256 {
                return Err(-5);
            }
            continue;
        }
        if at + 12 > data.len() {
            return Err(-5);
        }
        let offset = be32(data, at);
        let size = be32(data, at + 4);
        at += 12;
        if !valid_span(data, offset, size) {
            return Err(-5);
        }
        if kind == 1 {
            out.sound_table_offset = offset as usize;
            out.sound_table_size = size as usize;
        } else if kind == 4 {
            out.sequence_offset = offset as usize;
            out.sequence_size = size as usize;
        }
    }
    if out.banks.is_empty()
        || out.wave_systems.is_empty()
        || out.sequence_size == 0
        || !valid_span(data, out.sequence_offset as u32, out.sequence_size as u32)
    {
        return Err(-5);
    }
    out.raw.resize(data.len(), 0u8);
    let mut index = 0usize;
    while index < data.len() {
        out.raw[index] = data[index];
        index += 1;
    }
    Ok(out)
}

pub struct BarcEntry {
    pub name: Vec<u8>,
    pub offset: usize,
    pub size: usize,
}
impl Clone for BarcEntry {
    fn clone(&self) -> BarcEntry {
        BarcEntry { name: self.name.clone(), offset: self.offset.clone(), size: self.size.clone() }
    }
}


pub struct SequenceList {
    pub archive_name: Vec<u8>,
    pub entries: Vec<BarcEntry>,
}

pub fn parse_sequence_list(barc: &[u8]) -> std::result::Result<SequenceList, i32> {
    if barc.len() < 0x20 {
        return Err(-5);
    }
    if barc[0] != b'B' || barc[1] != b'A' || barc[2] != b'R' || barc[3] != b'C' {
        return Err(-5);
    }
    let entry_count = be32(barc, 12) as usize;
    if entry_count == 0 || entry_count > 1024 || 0x20usize + entry_count * 0x20 > barc.len() {
        return Err(-5);
    }
    let mut list = SequenceList {
        archive_name: Vec::with_capacity(16usize),
        entries: Vec::with_capacity(entry_count),
    };
    let mut arc_name_size = 0usize;
    while arc_name_size < 16usize && get_u8(barc, 16usize + arc_name_size) != 0 {
        arc_name_size += 1;
    }
    list.archive_name.resize(arc_name_size, 0u8);
    let mut at = 0usize;
    while at < arc_name_size {
        list.archive_name[at] = get_u8(barc, 16usize + at) as u8;
        at += 1;
    }
    if list.archive_name.is_empty() {
        return Err(-5);
    }
    let mut i = 0usize;
    while i < entry_count {
        let entry_at = 0x20usize + i * 0x20;
        let mut entry = BarcEntry {
            name: Vec::with_capacity(14usize),
            offset: 0usize,
            size: 0usize,
        };
        let mut entry_name_size = 0usize;
        while entry_name_size < 14usize && get_u8(barc, entry_at + entry_name_size) != 0 {
            entry_name_size += 1;
        }
        entry.name.resize(entry_name_size, 0u8);
        let mut name_at = 0usize;
        while name_at < entry_name_size {
            entry.name[name_at] = get_u8(barc, entry_at + name_at) as u8;
            name_at += 1;
        }
        entry.offset = be32(barc, entry_at + 24) as usize;
        entry.size = be32(barc, entry_at + 28) as usize;
        { let __push_value = entry; let __push_at = list.entries.len(); list.entries.resize(__push_at + 1usize, __push_value.clone()); list.entries[__push_at] = __push_value; };
        i += 1;
    }
    Ok(list)
}

pub struct SoundTable {
    pub raw: Vec<u8>,
}

pub struct SoundRecord {
    pub id: u32,
    pub sw: u32,
    pub priority: u8,
    pub track: u8,
    pub offset: u16,
    pub pitch: f32,
    pub volume: f32,
    pub fxmix: f32,
}

pub fn parse_sound_table(aaf: &Aaf) -> std::result::Result<SoundTable, i32> {
    if aaf.sound_table_size < 0x50usize || aaf.sound_table_size > 262144usize {
        return Err(-5);
    }
    if aaf.sound_table_offset > aaf.raw.len()
        || aaf.sound_table_size > aaf.raw.len() - aaf.sound_table_offset
    {
        return Err(-5);
    }
    let mut table = SoundTable {
        raw: Vec::new(),
    };
    table.raw.resize(aaf.sound_table_size, 0u8);
    let mut i = 0usize;
    while i < aaf.sound_table_size {
        table.raw[i] = aaf.raw[aaf.sound_table_offset + i];
        i += 1;
    }
    Ok(table)
}

pub fn sound_record(table: &SoundTable, sound_id: u32) -> Option<SoundRecord> {
    if (sound_id & 0xc0000000u32) != 0u32 {
        return None;
    }
    let category = ((sound_id >> 12) & 0xffu32) as usize;
    if category >= 16usize || table.raw.len() < 0x50usize {
        return None;
    }
    let sound_count = be16(&table.raw, 6usize + category * 4usize) as usize;
    let first = be16(&table.raw, 8usize + category * 4usize) as usize;
    let index = (sound_id & 0x03ffu32) as usize;
    if index >= sound_count {
        return None;
    }
    let span = first.saturating_add(index).saturating_mul(0x10usize);
    if span > table.raw.len() - 0x50usize {
        return None;
    }
    let at = 0x50usize + span;
    if at + 0x10usize > table.raw.len() {
        return None;
    }
    let format = table.raw[0];
    let resolved = if (format & 1u8) == 0u8 {
        sound_id
    } else {
        let alias = be16(&table.raw, at + 6usize);
        (sound_id & !0x03ffu32) | alias
    };
    let pitch = if (format & 2u8) != 0u8 {
        f32_from_bits(be32(&table.raw, at + 8usize))
    } else {
        1.0f32
    };
    let volume = if (format & 4u8) != 0u8 {
        table.raw[at + 0x0cusize] as f32 / 127.0f32
    } else {
        1.0f32
    };
    let fxmix = if (format & 8u8) != 0u8 {
        table.raw[at + 0x0dusize] as f32 / 127.0f32
    } else {
        0.0f32
    };
    Some(SoundRecord {
        id: resolved,
        sw: be32(&table.raw, at),
        priority: table.raw[at + 4usize],
        track: table.raw[at + 5usize],
        offset: be16(&table.raw, at + 6usize) as u16,
        pitch,
        volume,
        fxmix,
    })
}

// Sound ids seen in the SMS decomp use kind 0x80000000 for sequences. The
// low ten bits are the sound-table index; the retail BARC stores the SE
// dispatcher at slot zero and stage sequences at slot index+1, with 0x800 as
// the single DolPIC exception. All routing is numeric and disc-derived.
pub fn sequence_slot(list: &SequenceList, sound_id: u32) -> Option<usize> {
    if (sound_id & 0xc0000000u32) != 0x80000000u32 {
        return None;
    }
    let index = sound_id & 0x03ffu32;
    let slot = if index == 0x800u32 {
        1usize
    } else {
        (index + 1u32) as usize
    };
    if slot == 0usize || slot >= list.entries.len() {
        return None;
    }
    if list.entries[slot].size == 0usize {
        return None;
    }
    Some(slot)
}

pub fn sequence_bytes<'a>(
    list: &SequenceList,
    data: &'a [u8],
    index: usize,
) -> std::result::Result<&'a [u8], i32> {
    if index >= list.entries.len() {
        return Err(-5);
    }
    let entry = &list.entries[index];
    let start = entry.offset;
    let length = entry.size;
    if start > data.len() || length == 0 || length > data.len() - start {
        return Err(-5);
    }
    Ok(&data[start..start + length])
}
