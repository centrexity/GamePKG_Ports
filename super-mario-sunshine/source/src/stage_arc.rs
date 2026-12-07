const MAX_STAGES: usize = 64;
const MAX_SCENARIOS: usize = 16;

pub struct StageEntry {
    pub name: Vec<u8>,
    pub arcs: [Vec<u8>; MAX_SCENARIOS],
    pub arc_count: usize,
}

pub struct StageArcTable {
    pub stages: [StageEntry; MAX_STAGES],
    pub stage_count: usize,
}

fn empty_entry() -> StageEntry {
    StageEntry {
        name: Vec::new(),
        arcs: [
            Vec::new(), Vec::new(), Vec::new(), Vec::new(),
            Vec::new(), Vec::new(), Vec::new(), Vec::new(),
            Vec::new(), Vec::new(), Vec::new(), Vec::new(),
            Vec::new(), Vec::new(), Vec::new(), Vec::new(),
        ],
        arc_count: 0usize,
    }
}

pub fn empty() -> StageArcTable {
    StageArcTable {
        stages: [
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
            empty_entry(),
        ],
        stage_count: 0usize,
    }
}

fn tag_is(src: &[u8], at: usize, tag: &[u8]) -> bool {
    if at + 2 > src.len() { return false; }
    let length = crate::bytes::be16(src, at) as usize;
    if length != tag.len() || at + 2 + length > src.len() { return false; }
    let mut index = 0usize;
    while index < length {
        if src[at + 2 + index] != tag[index] { return false; }
        index += 1;
    }
    true
}

fn read_string(src: &[u8], at: usize, out: &mut Vec<u8>) -> std::result::Result<usize, i32> {
    if at + 2 > src.len() { return Err(-5); }
    let length = crate::bytes::be16(src, at) as usize;
    if at + 2 + length > src.len() { return Err(-5); }
    out.resize(length, 0u8);
    let mut index = 0usize;
    while index < length {
        out[index] = src[at + 2 + index];
        index += 1;
    }
    Ok(at + 2 + length)
}

fn parse_array(
    table: &mut StageArcTable,
    src: &[u8],
    at: usize,
    end: usize,
    depth: usize,
    stage_slot: usize,
) -> std::result::Result<usize, i32> {
    if at + 4 > end { return Err(-5); }
    let child_count = crate::bytes::be32(src, at) as usize;
    if child_count > MAX_SCENARIOS * MAX_STAGES { return Err(-5); }
    let mut cursor = at + 4;
    let mut index = 0usize;
    while index < child_count {
        cursor = parse_node(table, src, cursor, end, depth + 1, stage_slot)?;
        index += 1;
    }
    Ok(cursor)
}

fn parse_node(
    table: &mut StageArcTable,
    src: &[u8],
    at: usize,
    end: usize,
    depth: usize,
    stage_slot: usize,
) -> std::result::Result<usize, i32> {
    if at + 4 > end { return Err(-5); }
    let node_size = crate::bytes::be32(src, at) as usize;
    if node_size < 8 || node_size > end - at { return Err(-5); }
    let node_end = at + node_size;
    let mut cursor = at + 4;
    if cursor + 2 > node_end { return Err(-5); }
    cursor += 2;
    let mut type_name: Vec<u8> = Vec::new();
    cursor = read_string(src, cursor, &mut type_name)?;
    if cursor + 2 > node_end { return Err(-5); }
    cursor += 2;
    let mut instance_name: Vec<u8> = Vec::new();
    cursor = read_string(src, cursor, &mut instance_name)?;
    if cursor > node_end { return Err(-5); }

    if tag_is(src, at + 6, b"NameRefGrp")
        || tag_is(src, at + 6, b"ScenarioArchiveNamesInStage")
        || tag_is(src, at + 6, b"ScenarioArchiveNameTable")
    {
        let mut slot = stage_slot;
        if depth == 2 && tag_is(src, at + 6, b"ScenarioArchiveNameTable") {
            if table.stage_count >= MAX_STAGES { return Err(-5); }
            let mut entry = empty_entry();
            entry.name = instance_name;
            table.stages[table.stage_count] = entry;
            table.stage_count += 1usize;
            slot = table.stage_count - 1usize;
        }
        cursor = parse_array(table, src, cursor, node_end, depth, slot)?;
        if cursor > node_end { return Err(-5); }
        return Ok(node_end);
    }

    if tag_is(src, at + 6, b"ScenarioArchiveName") {
        if stage_slot < table.stage_count {
            let arc_total = table.stages[stage_slot].arc_count;
            if arc_total < MAX_SCENARIOS {
                let mut arc: Vec<u8> = Vec::new();
                let arc_end = read_string(src, cursor, &mut arc)?;
                if arc_end <= node_end {
                    table.stages[stage_slot].arcs[arc_total] = arc;
                    table.stages[stage_slot].arc_count = arc_total + 1;
                }
            }
        }
    }
    Ok(node_end)
}

pub fn parse(src: &[u8]) -> std::result::Result<StageArcTable, i32> {
    if src.len() < 0x20 { return Err(-5); }
    let mut table = empty();
    parse_node(&mut table, src, 0, src.len(), 0, 0xffffusize)?;
    Ok(table)
}

fn suffix_is_ci(value: &[u8], suffix: &[u8]) -> bool {
    if value.len() < suffix.len() { return false; }
    let start = value.len() - suffix.len();
    let mut index = 0usize;
    while index < suffix.len() {
        let mut a = value[start + index];
        let mut b = suffix[index];
        if a >= b'a' && a <= b'z' { a = a - 32; }
        if b >= b'a' && b <= b'z' { b = b - 32; }
        if a != b { return false; }
        index += 1;
    }
    true
}

fn append_scene_path(out: &mut Vec<u8>, name: &[u8], extension: &[u8]) {
    let prefix = b"/data/scene/";
    let mut length = name.len();
    if suffix_is_ci(name, b".arc") { length = length - 4usize; }
    let start = out.len();
    let total = start + prefix.len() + length + extension.len();
    out.resize(total, 0u8);
    let mut at = start;
    let mut index = 0usize;
    while index < prefix.len() {
        out[at] = prefix[index];
        at += 1usize;
        index += 1usize;
    }
    index = 0usize;
    while index < length {
        out[at] = name[index];
        at += 1usize;
        index += 1usize;
    }
    index = 0usize;
    while index < extension.len() {
        out[at] = extension[index];
        at += 1usize;
        index += 1usize;
    }
}

fn arc_is_none(name: &[u8]) -> bool {
    let mut length = name.len();
    if suffix_is_ci(name, b".arc") { length = length - 4; }
    if length != 4 { return false; }
    let mut index = 0usize;
    while index < 4 {
        let mut a = name[index];
        let mut b = b"none"[index];
        if a >= b'a' && a <= b'z' { a = a - 32; }
        if b >= b'a' && b <= b'z' { b = b - 32; }
        if a != b { return false; }
        index += 1;
    }
    true
}

pub fn archive_paths(table: &StageArcTable, stage: u32, scenario: u32) -> std::result::Result<(Vec<u8>, Vec<u8>), i32> {
    if stage as usize >= table.stage_count { return Err(-5); }
    let entry = &table.stages[stage as usize];
    if scenario as usize >= entry.arc_count { return Err(-5); }
    let name = &entry.arcs[scenario as usize];
    if name.is_empty() || arc_is_none(name) { return Err(-5); }
    let mut packed = Vec::new();
    let mut loose = Vec::new();
    append_scene_path(&mut packed, name, b".szs");
    append_scene_path(&mut loose, name, b".arc");
    Ok((packed, loose))
}
