pub fn decode(src: &[u8], limit: usize) -> std::result::Result<Vec<u8>, i32> {
    if src.len() < 16 {
        return Err(-5);
    }
    let magic = src[0] == b'Y' && src[1] == b'a' && src[2] == b'z' && src[3] == b'0';
    if !magic {
        let mut plain = Vec::with_capacity(src.len());
        plain.resize(src.len(), 0u8);
        let mut at = 0usize;
        while at < src.len() {
            plain[at] = src[at];
            at += 1;
        }
        return Ok(plain);
    }
    let expected = crate::bytes::be32(src, 4) as usize;
    if expected == 0 || expected > limit {
        return Err(-5);
    }
    let mut out = Vec::with_capacity(expected);
    out.resize(expected, 0u8);
    let mut length = 0usize;
    let mut cursor = 16usize;
    let mut flags = 0u8;
    let mut remaining = 0u8;
    while length < expected {
        if remaining == 0 {
            if cursor >= src.len() {
                return Err(-3);
            }
            flags = src[cursor];
            cursor += 1;
            remaining = 8;
        }
        let literal = (flags & 0x80) != 0;
        flags <<= 1;
        remaining -= 1;
        if literal {
            if cursor >= src.len() {
                return Err(-3);
            }
            out[length] = src[cursor];
            length += 1;
            cursor += 1;
            continue;
        }
        if cursor + 2 > src.len() {
            return Err(-3);
        }
        let lead = src[cursor];
        let second = src[cursor + 1];
        cursor += 2;
        let distance = (((lead as usize & 15) << 8) | second as usize) + 1;
        let mut span = (lead >> 4) as usize;
        if span == 0 {
            if cursor >= src.len() {
                return Err(-3);
            }
            span = src[cursor] as usize + 18;
            cursor += 1;
        } else {
            span += 2;
        }
        if distance > length || span > expected - length {
            return Err(-5);
        }
        let mut copied = 0usize;
        while copied < span {
            let source = length - distance;
            out[length] = out[source];
            length += 1;
            copied += 1;
        }
    }
    if length != expected {
        return Err(-5);
    }
    Ok(out)
}
