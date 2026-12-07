pub struct FileRef {
    pub offset: usize,
    pub length: usize,
}

fn lower(value: u8) -> u8 {
    if value >= b'A' && value <= b'Z' {
        value + 32
    } else {
        value
    }
}

fn same(arc: &[u8], at: usize, target: &[u8]) -> bool {
    if at >= arc.len() {
        return false;
    }
    let mut index = 0usize;
    while at + index < arc.len() {
        let ch = arc[at + index];
        if ch == 0 {
            return index == target.len();
        }
        if index >= target.len() || lower(ch) != lower(target[index]) {
            return false;
        }
        index += 1;
    }
    false
}

pub fn find(arc: &[u8], directory: &[u8], filename: &[u8]) -> Option<FileRef> {
    if arc.len() < 0x40 || arc[0] != b'R' || arc[1] != b'A' || arc[2] != b'R' || arc[3] != b'C' {
        return None;
    }
    let info_at = 0x20usize;
    let node_count = crate::bytes::be32(arc, info_at) as usize;
    let nodes_at = info_at + crate::bytes::be32(arc, info_at + 4) as usize;
    let file_count = crate::bytes::be32(arc, info_at + 8) as usize;
    let files_at = info_at + crate::bytes::be32(arc, info_at + 12) as usize;
    let strings_at = info_at + crate::bytes::be32(arc, info_at + 20) as usize;
    let data_at = info_at + crate::bytes::be32(arc, 0x0c) as usize;
    if node_count == 0
        || node_count > 4096
        || file_count > 65536
        || strings_at >= arc.len()
        || data_at > arc.len()
        || nodes_at > arc.len()
        || files_at > arc.len()
        || node_count * 16 > arc.len() - nodes_at
        || file_count * 20 > arc.len() - files_at
    {
        return None;
    }
    let mut node_index = 0usize;
    while node_index < node_count {
        let node = nodes_at + node_index * 16;
        let name_at = strings_at + crate::bytes::be32(arc, node + 4) as usize;
        if same(arc, name_at, directory) {
            let file_start = crate::bytes::be32(arc, node + 12) as usize;
            let entries = crate::bytes::be16(arc, node + 10) as usize;
            if file_start > file_count || entries > file_count - file_start {
                return None;
            }
            let mut file_index = file_start;
            while file_index < file_start + entries {
                let entry = files_at + file_index * 20;
                let flags = crate::bytes::be16(arc, entry + 4);
                if (flags & 0x0200) == 0 {
                    let field = crate::bytes::be32(arc, entry + 4);
                    let file_name_at = strings_at + (field & 0x00ffffff) as usize;
                    if same(arc, file_name_at, filename) {
                        let offset = data_at + crate::bytes::be32(arc, entry + 8) as usize;
                        let length = crate::bytes::be32(arc, entry + 12) as usize;
                        if offset > arc.len() || length > arc.len() - offset {
                            return None;
                        }
                        return Some(FileRef { offset, length });
                    }
                }
                file_index += 1;
            }
        }
        node_index += 1;
    }
    None
}

pub fn extract(
    arc: &[u8],
    directory: &[u8],
    filename: &[u8],
    limit: usize,
) -> std::result::Result<Vec<u8>, i32> {
    let file = match find(arc, directory, filename) {
        Some(value) => value,
        None => return Err(-5),
    };
    if file.length > limit {
        return Err(-5);
    }
    let mut out = Vec::with_capacity(file.length);
    out.resize(file.length, 0u8);
    let mut index = 0usize;
    while index < file.length {
        out[index] = arc[file.offset + index];
        index += 1;
    }
    Ok(out)
}

fn name_len(arc: &[u8], at: usize) -> usize {
    if at >= arc.len() {
        return 0;
    }
    let mut index = 0usize;
    while at + index < arc.len() {
        if arc[at + index] == 0 {
            return index;
        }
        index += 1;
    }
    0
}

pub fn extract_named_anywhere(
    arc: &[u8],
    filename: &[u8],
    limit: usize,
) -> std::result::Result<Vec<u8>, i32> {
    if arc.len() < 0x40 || arc[0] != b'R' || arc[1] != b'A' || arc[2] != b'R' || arc[3] != b'C' {
        return Err(-5);
    }
    let info_at = 0x20usize;
    let node_count = crate::bytes::be32(arc, info_at) as usize;
    let nodes_at = info_at + crate::bytes::be32(arc, info_at + 4) as usize;
    let file_count = crate::bytes::be32(arc, info_at + 8) as usize;
    let files_at = info_at + crate::bytes::be32(arc, info_at + 12) as usize;
    let strings_at = info_at + crate::bytes::be32(arc, info_at + 20) as usize;
    let data_at = info_at + crate::bytes::be32(arc, 0x0c) as usize;
    if node_count == 0
        || node_count > 4096
        || file_count > 65536
        || strings_at >= arc.len()
        || data_at > arc.len()
        || nodes_at > arc.len()
        || files_at > arc.len()
        || node_count * 16 > arc.len() - nodes_at
        || file_count * 20 > arc.len() - files_at
    {
        return Err(-5);
    }
    let mut node_index = 0usize;
    while node_index < node_count {
        let node = nodes_at + node_index * 16;
        let file_start = crate::bytes::be32(arc, node + 12) as usize;
        let entries = crate::bytes::be16(arc, node + 10) as usize;
        if file_start > file_count || entries > file_count - file_start {
            return Err(-5);
        }
        let mut file_index = file_start;
        while file_index < file_start + entries {
            let entry = files_at + file_index * 20;
            let flags = crate::bytes::be16(arc, entry + 4);
            if (flags & 0x0200) == 0 {
                let field = crate::bytes::be32(arc, entry + 4);
                let file_name_at = strings_at + (field & 0x00ffffff) as usize;
                if same(arc, file_name_at, filename) {
                    let offset = data_at + crate::bytes::be32(arc, entry + 8) as usize;
                    let length = crate::bytes::be32(arc, entry + 12) as usize;
                    if length > limit || offset > arc.len() || length > arc.len() - offset {
                        return Err(-5);
                    }
                    let mut out = Vec::with_capacity(length);
                    out.resize(length, 0u8);
                    let mut at = 0usize;
                    while at < length {
                        out[at] = arc[offset + at];
                        at += 1;
                    }
                    return Ok(out);
                }
            }
            file_index += 1;
        }
        node_index += 1;
    }
    Err(-5)
}


pub fn dir_count(arc: &[u8]) -> usize {
    if arc.len() < 0x40 || arc[0] != b'R' || arc[1] != b'A' || arc[2] != b'R' || arc[3] != b'C' {
        return 0;
    }
    crate::bytes::be32(arc, 0x20) as usize
}

pub fn has_dir(arc: &[u8], name: &[u8]) -> bool {
    if arc.len() < 0x40 || arc[0] != b'R' || arc[1] != b'A' || arc[2] != b'R' || arc[3] != b'C' {
        return false;
    }
    let info_at = 0x20usize;
    let node_count = crate::bytes::be32(arc, info_at) as usize;
    let nodes_at = info_at + crate::bytes::be32(arc, info_at + 4) as usize;
    let strings_at = info_at + crate::bytes::be32(arc, info_at + 20) as usize;
    if node_count == 0 || node_count > 4096 || nodes_at > arc.len() || strings_at >= arc.len() || node_count * 16 > arc.len() - nodes_at {
        return false;
    }
    let mut i = 0usize;
    while i < node_count {
        let node = nodes_at + i * 16;
        let name_at = strings_at + crate::bytes::be32(arc, node + 4) as usize;
        if same(arc, name_at, name) {
            return true;
        }
        i += 1;
    }
    false
}

pub fn file_info(arc: &[u8], directory: &[u8], filename: &[u8]) -> Option<(usize, usize)> {
    let f = find(arc, directory, filename)?;
    Some((f.offset, f.length))
}

pub fn count_files_with_suffix(arc: &[u8], suffix: &[u8]) -> u32 {
    if arc.len() < 0x40 || arc[0] != b'R' || arc[1] != b'A' || arc[2] != b'R' || arc[3] != b'C' {
        return 0;
    }
    let info_at = 0x20usize;
    let node_count = crate::bytes::be32(arc, info_at) as usize;
    let nodes_at = info_at + crate::bytes::be32(arc, info_at + 4) as usize;
    let file_count = crate::bytes::be32(arc, info_at + 8) as usize;
    let files_at = info_at + crate::bytes::be32(arc, info_at + 12) as usize;
    let strings_at = info_at + crate::bytes::be32(arc, info_at + 20) as usize;
    let data_at = info_at + crate::bytes::be32(arc, 0x0c) as usize;
    if node_count == 0 || node_count > 4096 || file_count > 65536 || strings_at >= arc.len() || data_at > arc.len() || nodes_at > arc.len() || files_at > arc.len() || node_count * 16 > arc.len() - nodes_at || file_count * 20 > arc.len() - files_at {
        return 0;
    }
    let mut out: u32 = 0;
    let mut ni = 0usize;
    while ni < node_count {
        let node = nodes_at + ni * 16;
        let file_start = crate::bytes::be32(arc, node + 12) as usize;
        let entries = crate::bytes::be16(arc, node + 10) as usize;
        if file_start > file_count || entries > file_count - file_start { ni += 1; continue; }
        let mut fi = file_start;
        while fi < file_start + entries {
            let entry = files_at + fi * 20;
            let flags = crate::bytes::be16(arc, entry + 4);
            if (flags & 0x0200) == 0 {
                let field = crate::bytes::be32(arc, entry + 4);
                let name_at = strings_at + (field & 0x00ffffff) as usize;
                let nlen = name_len(arc, name_at);
                if nlen >= suffix.len() {
                    let mut ok = true;
                    let mut si = 0usize;
                    let start = nlen - suffix.len();
                    while si < suffix.len() {
                        if lower(arc[name_at + start + si]) != lower(suffix[si]) { ok = false; break; }
                        si += 1;
                    }
                    if ok { out = out.saturating_add(1); }
                }
            }
            fi += 1;
        }
        ni += 1;
    }
    out
}

pub fn extract_bmg_nth(arc: &[u8], nth: usize, limit: usize) -> std::result::Result<Vec<u8>, i32> {
    if arc.len() < 0x40 || arc[0] != b'R' || arc[1] != b'A' || arc[2] != b'R' || arc[3] != b'C' {
        return Err(-5);
    }
    let info_at = 0x20usize;
    let node_count = crate::bytes::be32(arc, info_at) as usize;
    let nodes_at = info_at + crate::bytes::be32(arc, info_at + 4) as usize;
    let file_count = crate::bytes::be32(arc, info_at + 8) as usize;
    let files_at = info_at + crate::bytes::be32(arc, info_at + 12) as usize;
    let strings_at = info_at + crate::bytes::be32(arc, info_at + 20) as usize;
    let data_at = info_at + crate::bytes::be32(arc, 0x0c) as usize;
    if node_count == 0
        || node_count > 4096
        || file_count > 65536
        || strings_at >= arc.len()
        || data_at > arc.len()
        || nodes_at > arc.len()
        || files_at > arc.len()
        || node_count * 16 > arc.len() - nodes_at
        || file_count * 20 > arc.len() - files_at
    {
        return Err(-5);
    }
    let mut pass = 0usize;
    while pass < 2 {
        let mut found = 0usize;
        let mut node_index = 0usize;
        while node_index < node_count {
            let node = nodes_at + node_index * 16;
            let file_start = crate::bytes::be32(arc, node + 12) as usize;
            let entries = crate::bytes::be16(arc, node + 10) as usize;
            if file_start > file_count || entries > file_count - file_start {
                return Err(-5);
            }
            let mut file_index = file_start;
            while file_index < file_start + entries {
                let entry = files_at + file_index * 20;
                let flags = crate::bytes::be16(arc, entry + 4);
                if (flags & 0x0200) == 0 {
                    let field = crate::bytes::be32(arc, entry + 4);
                    let file_name_at = strings_at + (field & 0x00ffffff) as usize;
                    let len = name_len(arc, file_name_at);
                    let mut suffix_match = false;
                    if len >= 4 {
                        let suf = b".bmg";
                        let start = len - 4;
                        let mut si = 0usize;
                        suffix_match = true;
                        while si < 4 {
                            if lower(arc[file_name_at + start + si]) != suf[si] {
                                suffix_match = false;
                                break;
                            }
                            si += 1;
                        }
                    }
                    let consider = if pass == 0 { suffix_match } else { !suffix_match };
                    if consider {
                        let offset = data_at + crate::bytes::be32(arc, entry + 8) as usize;
                        let length = crate::bytes::be32(arc, entry + 12) as usize;
                        if length >= 8
                            && length <= limit
                            && offset <= arc.len()
                            && length <= arc.len() - offset
                            && arc[offset] == b'M'
                            && arc[offset + 1] == b'E'
                            && arc[offset + 2] == b'S'
                            && arc[offset + 3] == b'G'
                            && arc[offset + 4] == b'b'
                            && arc[offset + 5] == b'm'
                            && arc[offset + 6] == b'g'
                            && arc[offset + 7] == b'1'
                        {
                            if found == nth {
                                let mut out = Vec::with_capacity(length);
                                out.resize(length, 0u8);
                                let mut at = 0usize;
                                while at < length {
                                    out[at] = arc[offset + at];
                                    at += 1;
                                }
                                return Ok(out);
                            }
                            found += 1;
                        }
                    }
                }
                file_index += 1;
            }
            node_index += 1;
        }
        pass += 1;
    }
    Err(-5)
}

pub fn extract_bti_nth(arc: &[u8], nth: usize, limit: usize) -> std::result::Result<Vec<u8>, i32> {
    if arc.len() < 0x40 || arc[0] != b'R' || arc[1] != b'A' || arc[2] != b'R' || arc[3] != b'C' {
        return Err(-5);
    }
    let info_at = 0x20usize;
    let node_count = crate::bytes::be32(arc, info_at) as usize;
    let nodes_at = info_at + crate::bytes::be32(arc, info_at + 4) as usize;
    let file_count = crate::bytes::be32(arc, info_at + 8) as usize;
    let files_at = info_at + crate::bytes::be32(arc, info_at + 12) as usize;
    let strings_at = info_at + crate::bytes::be32(arc, info_at + 20) as usize;
    let data_at = info_at + crate::bytes::be32(arc, 0x0c) as usize;
    if node_count == 0
        || node_count > 4096
        || file_count > 65536
        || strings_at >= arc.len()
        || data_at > arc.len()
        || nodes_at > arc.len()
        || files_at > arc.len()
        || node_count * 16 > arc.len() - nodes_at
        || file_count * 20 > arc.len() - files_at
    {
        return Err(-5);
    }
    let mut found = 0usize;
    let mut node_index = 0usize;
    while node_index < node_count {
        let node = nodes_at + node_index * 16;
        let file_start = crate::bytes::be32(arc, node + 12) as usize;
        let entries = crate::bytes::be16(arc, node + 10) as usize;
        if file_start > file_count || entries > file_count - file_start {
            return Err(-5);
        }
        let mut file_index = file_start;
        while file_index < file_start + entries {
            let entry = files_at + file_index * 20;
            let flags = crate::bytes::be16(arc, entry + 4);
            if (flags & 0x0200) == 0 {
                let field = crate::bytes::be32(arc, entry + 4);
                let file_name_at = strings_at + (field & 0x00ffffff) as usize;
                let len = name_len(arc, file_name_at);
                if len >= 4 {
                    let mut suffix_match = true;
                    let suf = b".bti";
                    let start = len - 4;
                    let mut si = 0usize;
                    while si < 4 {
                        if lower(arc[file_name_at + start + si]) != suf[si] {
                            suffix_match = false;
                            break;
                        }
                        si += 1;
                    }
                    if suffix_match {
                        let offset = data_at + crate::bytes::be32(arc, entry + 8) as usize;
                        let length = crate::bytes::be32(arc, entry + 12) as usize;
                        if length >= 0x20
                            && length <= limit
                            && offset <= arc.len()
                            && length <= arc.len() - offset
                        {
                            if found == nth {
                                let mut out = Vec::with_capacity(length);
                                out.resize(length, 0u8);
                                let mut at = 0usize;
                                while at < length {
                                    out[at] = arc[offset + at];
                                    at += 1;
                                }
                                return Ok(out);
                            }
                            found += 1;
                        }
                    }
                }
            }
            file_index += 1;
        }
        node_index += 1;
    }
    Err(-5)
}

pub fn extract_suffix_nth(
    arc: &[u8],
    suffix: &[u8],
    nth: usize,
    limit: usize,
) -> std::result::Result<(Vec<u8>, Vec<u8>), i32> {
    if arc.len() < 0x40 || arc[0] != b'R' || arc[1] != b'A' || arc[2] != b'R' || arc[3] != b'C' {
        return Err(-5);
    }
    let info_at = 0x20usize;
    let node_count = crate::bytes::be32(arc, info_at) as usize;
    let nodes_at = info_at + crate::bytes::be32(arc, info_at + 4) as usize;
    let file_count = crate::bytes::be32(arc, info_at + 8) as usize;
    let files_at = info_at + crate::bytes::be32(arc, info_at + 12) as usize;
    let strings_at = info_at + crate::bytes::be32(arc, info_at + 20) as usize;
    let data_at = info_at + crate::bytes::be32(arc, 0x0c) as usize;
    if node_count == 0
        || node_count > 4096
        || file_count > 65536
        || strings_at >= arc.len()
        || data_at > arc.len()
        || nodes_at > arc.len()
        || files_at > arc.len()
        || node_count * 16 > arc.len() - nodes_at
        || file_count * 20 > arc.len() - files_at
    {
        return Err(-5);
    }
    let mut found = 0usize;
    let mut node_index = 0usize;
    while node_index < node_count {
        let node = nodes_at + node_index * 16;
        let file_start = crate::bytes::be32(arc, node + 12) as usize;
        let entries = crate::bytes::be16(arc, node + 10) as usize;
        if file_start > file_count || entries > file_count - file_start {
            return Err(-5);
        }
        let mut file_index = file_start;
        while file_index < file_start + entries {
            let entry = files_at + file_index * 20;
            let flags = crate::bytes::be16(arc, entry + 4);
            if (flags & 0x0200) == 0 {
                let field = crate::bytes::be32(arc, entry + 4);
                let file_name_at = strings_at + (field & 0x00ffffff) as usize;
                let len = name_len(arc, file_name_at);
                if len >= suffix.len() && suffix.len() > 0usize {
                    let start = len - suffix.len();
                    let mut si = 0usize;
                    let mut matches = true;
                    while si < suffix.len() {
                        if lower(arc[file_name_at + start + si]) != lower(suffix[si]) {
                            matches = false;
                            break;
                        }
                        si += 1usize;
                    }
                    if matches {
                        let offset = data_at + crate::bytes::be32(arc, entry + 8) as usize;
                        let length = crate::bytes::be32(arc, entry + 12) as usize;
                        if length > 0usize
                            && length <= limit
                            && offset <= arc.len()
                            && length <= arc.len() - offset
                        {
                            if found == nth {
                                let mut name = Vec::with_capacity(len);
                                name.resize(len, 0u8);
                                let mut at = 0usize;
                                while at < len {
                                    name[at] = arc[file_name_at + at];
                                    at += 1usize;
                                }
                                let mut data = Vec::with_capacity(length);
                                data.resize(length, 0u8);
                                at = 0usize;
                                while at < length {
                                    data[at] = arc[offset + at];
                                    at += 1usize;
                                }
                                return Ok((name, data));
                            }
                            found += 1usize;
                        }
                    }
                }
            }
            file_index += 1usize;
        }
        node_index += 1usize;
    }
    Err(-5)
}

