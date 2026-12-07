pub struct Fst {
    pub raw: Vec<u8>,
    pub parents: Vec<u32>,
    pub strings: Vec<u8>,
}

pub fn count(fst: &Fst) -> usize {
    fst.parents.len()
}

fn raw_at(slot: usize) -> usize {
    slot * 12
}

pub fn is_dir(fst: &Fst, slot: usize) -> bool {
    fst.raw[raw_at(slot)] != 0
}

pub fn name_offset(fst: &Fst, slot: usize) -> u64 {
    crate::bytes::be32(&fst.raw, raw_at(slot)) & 0x00ffffff
}

pub fn parent(fst: &Fst, slot: usize) -> u32 {
    fst.parents[slot]
}

pub fn next(fst: &Fst, slot: usize) -> u32 {
    crate::bytes::be32(&fst.raw, raw_at(slot) + 8) as u32
}

pub fn file_offset(fst: &Fst, slot: usize) -> u64 {
    crate::bytes::be32(&fst.raw, raw_at(slot) + 4)
}

pub fn file_length(fst: &Fst, slot: usize) -> u64 {
    crate::bytes::be32(&fst.raw, raw_at(slot) + 8)
}

pub fn open(img: &mut crate::image::Image, offset: u64, size: u64) -> std::result::Result<Fst, i32> {
    if size < 12 || size > 67108864 || offset < 0x440 {
        return Err(-5);
    }
    let mut root = [0u8; 12];
    let root_count = crate::image::read(img, offset, &mut root)?;
    if root_count != 12 {
        return Err(-3);
    }
    let entries = crate::bytes::be32(&root, 8) as usize;
    if entries == 0 || entries > 16384 || entries * 12 > size as usize {
        return Err(-5);
    }
    let mut raw = Vec::with_capacity(entries * 12);
    raw.resize(entries * 12, 0u8);
    let mut slot = 0usize;
    while slot < entries {
        let mut block = [0u8; 12];
        let entry_count = crate::image::read(img, offset + slot as u64 * 12, &mut block)?;
        if entry_count != 12 {
            return Err(-3);
        }
        let at = raw_at(slot);
        let mut byte = 0usize;
        while byte < 12 {
            raw[at + byte] = block[byte];
            byte += 1;
        }
        slot += 1;
    }
    let mut parents = Vec::with_capacity(entries);
    parents.resize(entries, 0u32);
    let mut stack = Vec::with_capacity(entries);
    stack.resize(entries, 0usize);
    stack[0] = 0usize;
    let mut top = 1usize;
    let mut child = 1usize;
    while child < entries {
        while top > 0 && child >= next_fst(&raw, stack[top - 1]) as usize {
            top -= 1;
        }
        if top == 0 {
            break;
        }
        let owner = stack[top - 1];
        parents[child] = owner as u32;
        if raw[raw_at(child)] != 0 {
            stack[top] = child;
            top += 1;
        }
        child += 1;
    }
    let strings_at = offset + entries as u64 * 12;
    let strings_size = (size as usize) - entries * 12;
    if strings_size > 1048576 {
        return Err(-5);
    }
    let mut strings = Vec::with_capacity(strings_size);
    strings.resize(strings_size, 0u8);
    let mut done = 0usize;
    while done < strings_size {
        let mut chunk = [0u8; 4096];
        let mut want = strings_size - done;
        if want > 4096 {
            want = 4096;
        }
        let string_count = crate::image::read(img, strings_at + done as u64, &mut chunk[..want])?;
        if string_count == 0 {
            return Err(-3);
        }
        let mut at = 0usize;
        while at < string_count {
            strings[done + at] = chunk[at];
            at += 1;
        }
        done += string_count;
    }
    Ok(Fst {
        raw,
        parents,
        strings,
    })
}

fn next_fst(raw: &[u8], slot: usize) -> u32 {
    crate::bytes::be32(raw, raw_at(slot) + 8) as u32
}

fn lower(value: u8) -> u8 {
    if value >= b'A' && value <= b'Z' {
        value + 32
    } else {
        value
    }
}

fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut index = 0usize;
    while index < a.len() {
        if lower(a[index]) != lower(b[index]) {
            return false;
        }
        index += 1;
    }
    true
}

pub fn entry_name(fst: &Fst, slot: usize) -> &[u8] {
    if slot >= fst.parents.len() {
        return &[];
    }
    let start = name_offset(fst, slot) as usize;
    if start >= fst.strings.len() {
        return &[];
    }
    let mut end = start;
    while end < fst.strings.len() && fst.strings[end] != 0 {
        end += 1;
    }
    &fst.strings[start..end]
}

pub fn child_index(fst: &Fst, owner: usize, name: &[u8]) -> Option<usize> {
    if owner >= fst.parents.len() || name.is_empty() {
        return None;
    }
    let mut slot = 1usize;
    while slot < fst.parents.len() {
        if parent(fst, slot) as usize == owner && same(entry_name(fst, slot), name) {
            return Some(slot);
        }
        slot += 1;
    }
    None
}

pub fn find_entry(fst: &Fst, path: &[u8]) -> Option<usize> {
    let mut owner = 0usize;
    let mut index = 0usize;
    let mut found_any = false;
    let mut last = 0usize;
    while index <= path.len() {
        let at_end = index == path.len();
        let is_sep = if at_end { true } else { path[index] == b'/' };
        if is_sep {
            if index > 0 {
                // determine start of this component
                let mut start = index;
                while start > 0 {
                    let prev = path[start - 1];
                    if prev == b'/' {
                        break;
                    }
                    start -= 1;
                }
                if start < index {
                    let part = &path[start..index];
                    let found = match child_index(fst, owner, part) {
                        Some(value) => value,
                        None => return None,
                    };
                    found_any = true;
                    last = found;
                    if !at_end {
                        if !is_dir(fst, found) {
                            return None;
                        }
                        owner = found;
                    }
                }
            }
        }
        index += 1;
    }
    if found_any {
        Some(last)
    } else {
        None
    }
}

pub fn find_dir(fst: &Fst, path: &[u8]) -> Option<usize> {
    match find_entry(fst, path) {
        Some(slot) if is_dir(fst, slot) => Some(slot),
        _ => None,
    }
}

pub fn find_file(fst: &Fst, path: &[u8]) -> Option<usize> {
    match find_entry(fst, path) {
        Some(slot) if !is_dir(fst, slot) => Some(slot),
        _ => None,
    }
}

pub fn find(fst: &Fst, path: &[u8]) -> Option<usize> {
    find_file(fst, path)
}

pub fn has_suffix_ci(name: &[u8], suffix: &[u8]) -> bool {
    if suffix.len() == 0 || name.len() < suffix.len() {
        return false;
    }
    let start = name.len() - suffix.len();
    let mut index = 0usize;
    while index < suffix.len() {
        if lower(name[start + index]) != lower(suffix[index]) {
            return false;
        }
        index += 1;
    }
    true
}

pub fn is_descendant_of(fst: &Fst, mut slot: usize, ancestor: usize) -> bool {
    if ancestor >= fst.parents.len() || slot >= fst.parents.len() {
        return false;
    }
    let mut guard = 0usize;
    while slot != ancestor && guard <= fst.parents.len() {
        if slot == 0 {
            return false;
        }
        slot = parent(fst, slot) as usize;
        guard += 1;
    }
    slot == ancestor && guard <= fst.parents.len()
}

pub fn info(fst: &Fst, path: &[u8]) -> Option<(u64, u64)> {
    match find(fst, path) {
        Some(slot) => Some((file_offset(fst, slot), file_length(fst, slot))),
        None => None,
    }
}

pub fn read_file(
    img: &mut crate::image::Image,
    fst: &Fst,
    slot: usize,
    offset: u64,
    buffer: &mut [u8],
) -> std::result::Result<usize, i32> {
    if slot >= fst.parents.len() || is_dir(fst, slot) {
        return Err(-5);
    }
    let total = file_length(fst, slot);
    if offset >= total {
        return Ok(0);
    }
    let remaining = total - offset;
    let mut want = buffer.len() as u64;
    if want > remaining {
        want = remaining;
    }
    crate::image::read(
        img,
        file_offset(fst, slot) + offset,
        &mut buffer[..want as usize],
    )
}
