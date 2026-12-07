const MAX_TEXT: usize = 256;
const MAX_MESSAGES: usize = 72;

pub struct Message {
    pub bytes: [u8; MAX_TEXT],
    pub length: usize,
}
impl Clone for Message {
    fn clone(&self) -> Message {
        Message { bytes: self.bytes.clone(), length: self.length.clone() }
    }
}


pub struct Messages {
    pub items: Vec<Message>,
    pub count: usize,
}

fn empty_message() -> Message {
    Message {
        bytes: [0u8; MAX_TEXT],
        length: 0usize,
    }
}

fn decode_range(
    src: &[u8],
    start: usize,
    end: usize,
    message: &mut Message,
) -> std::result::Result<(), i32> {
    if start >= end || end > src.len() {
        return Err(-5);
    }
    let mut used = 0usize;
    let mut cursor = start;
    while cursor < end {
        let current = src[cursor];
        if current == 0 {
            if used == 0 {
                cursor += 1;
                continue;
            }
            break;
        }
        if current == 0x1a {
            if cursor + 2 >= end {
                return Err(-3);
            }
            let tag_size = src[cursor + 1] as usize;
            if tag_size < 5 || tag_size > end - cursor {
                return Err(-5);
            }
            cursor += tag_size;
            continue;
        }
        if current >= 0x80 {
            if cursor + 1 >= end {
                return Err(-3);
            }
            if used < MAX_TEXT {
                message.bytes[used] = b'?';
                used += 1;
            }
            cursor += 2;
            continue;
        }
        if used < MAX_TEXT {
            if current == b'\n' || current == b'\r' {
                message.bytes[used] = b' ';
            } else {
                message.bytes[used] = current;
            }
            used += 1;
        }
        cursor += 1;
    }
    if used == 0 {
        message.length = 0usize;
        return Ok(());
    }
    message.length = used;
    Ok(())
}

pub fn decode(src: &[u8]) -> std::result::Result<Messages, i32> {
    if src.len() < 0x20
        || src[0] != b'M'
        || src[1] != b'E'
        || src[2] != b'S'
        || src[3] != b'G'
        || src[4] != b'b'
        || src[5] != b'm'
        || src[6] != b'g'
        || src[7] != b'1'
    {
        return Err(-5);
    }
    let blocks = crate::bytes::be32(src, 8) as usize;
    let section_total = crate::bytes::be32(src, 0x0c) as usize;
    if blocks == 0 || blocks > 65536 || section_total == 0 || section_total > 64 {
        return Err(-5);
    }
    let total = if let Some(declared) = blocks.checked_mul(32) {
        if declared >= 0x20 && declared <= src.len() {
            declared
        } else {
            src.len()
        }
    } else {
        src.len()
    };
    if src[0x10] != 0 {
        return Err(-5);
    }
    let mut at = 0x20usize;
    let mut section_index = 0usize;
    let mut inf_at = 0usize;
    let mut inf_size = 0usize;
    let mut dat_at = 0usize;
    let mut dat_size = 0usize;
    while section_index < section_total {
        if at + 8 > total {
            return Err(-3);
        }
        let size = crate::bytes::be32(src, at + 4) as usize;
        if size < 8 || (size & 31) != 0 || size > total - at {
            return Err(-5);
        }
        let inf =
            src[at] == b'I' && src[at + 1] == b'N' && src[at + 2] == b'F' && src[at + 3] == b'1';
        let dat =
            src[at] == b'D' && src[at + 1] == b'A' && src[at + 2] == b'T' && src[at + 3] == b'1';
        if inf && inf_at == 0 {
            inf_at = at;
            inf_size = size;
        } else if dat && dat_at == 0 {
            dat_at = at;
            dat_size = size;
        }
        at += size;
        section_index += 1;
    }
    if inf_at == 0 || dat_at == 0 || inf_size < 0x14 || dat_size <= 8 {
        return Err(-5);
    }
    let message_total = crate::bytes::be16(src, inf_at + 8) as usize;
    let entry_size = crate::bytes::be16(src, inf_at + 10) as usize;
    if message_total == 0 || entry_size < 4 || entry_size > 64 {
        return Err(-5);
    }
    let mut loaded = message_total;
    if loaded > MAX_MESSAGES {
        loaded = MAX_MESSAGES;
    }
    let entries_end = inf_at + 0x10 + loaded * entry_size;
    if entries_end > inf_at + inf_size {
        return Err(-5);
    }
    let mut items: Vec<Message> = Vec::new();
    let mut prepare = 0usize;
    while prepare < MAX_MESSAGES {
        { let __push_value = empty_message(); let __push_at = items.len(); items.resize(__push_at + 1usize, __push_value.clone()); items[__push_at] = __push_value; };
        prepare += 1;
    }
    let mut index = 0usize;
    while index < loaded {
        let entry_at = inf_at + 0x10 + index * entry_size;
        let offset = crate::bytes::be32(src, entry_at) as usize;
        if offset >= dat_size - 8 {
            return Err(-5);
        }
        let start = dat_at + 8 + offset;
        let end = dat_at + dat_size;
        decode_range(src, start, end, &mut items[index])?;
        index += 1;
    }
    Ok(Messages {
        items,
        count: loaded,
    })
}
