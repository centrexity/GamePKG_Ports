pub fn be16(bytes: &[u8], at: usize) -> u64 {
    let a = u64::from(bytes[at]);
    let b = u64::from(bytes[at + 1]);
    (a << 8) | b
}

pub fn be32(bytes: &[u8], at: usize) -> u64 {
    let a = u64::from(bytes[at]);
    let b = u64::from(bytes[at + 1]);
    let c = u64::from(bytes[at + 2]);
    let d = u64::from(bytes[at + 3]);
    (a << 24) | (b << 16) | (c << 8) | d
}

pub fn be64(bytes: &[u8], at: usize) -> u64 {
    let mut value = 0u64;
    let mut index = 0usize;
    while index < 8usize {
        value = (value << 8usize) | (bytes[at + index] as u64);
        index += 1usize;
    }
    value
}

pub fn le32(bytes: &[u8], at: usize) -> u64 {
    let a = u64::from(bytes[at]);
    let b = u64::from(bytes[at + 1]);
    let c = u64::from(bytes[at + 2]);
    let d = u64::from(bytes[at + 3]);
    a | (b << 8) | (c << 16) | (d << 24)
}

pub fn put_be32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at] = (value >> 24) as u8;
    bytes[at + 1] = (value >> 16) as u8;
    bytes[at + 2] = (value >> 8) as u8;
    bytes[at + 3] = value as u8;
}

pub fn put_be64(bytes: &mut [u8], at: usize, value: u64) {
    let mut index = 0usize;
    while index < 8usize {
        let shift = 56usize - index * 8usize;
        bytes[at + index] = (value >> shift) as u8;
        index += 1usize;
    }
}

