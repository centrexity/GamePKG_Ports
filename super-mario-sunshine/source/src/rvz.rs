use std::vec::Vec;

pub struct Rvz {
    pub grant: u64,
    pub iso_size: u64,
    pub chunk_size: u32,
    pub groups: Vec<Group>,
}

pub struct Group {
    pub data_off: u64,
    pub data_size: u32,
    pub compressed: u8,
    pub packed_size: u32,
}
impl Clone for Group { fn clone(&self) -> Group { Group { data_off: self.data_off, data_size: self.data_size, compressed: self.compressed, packed_size: self.packed_size } } }
impl Copy for Group {}

pub fn open(grant: u64) -> std::result::Result<Rvz, i32> {
    let mut head = [0u8; 0x48];
    let got = crate::gamepkg::file_read(grant, 0, &mut head)?;
    if got != head.len() { return Err(-3); }
    if head[0] != b'R' || head[1] != b'V' || head[2] != b'Z' || head[3] != 1u8 { return Err(-5); }
    let disc_size = be32(&head, 12) as usize;
    let iso_size = be64(&head, 0x24);
    if disc_size < 0x90 || disc_size > 4096 || iso_size == 0u64 { return Err(-5); }
    let mut disc: Vec<u8> = Vec::new();
    disc.resize(disc_size, 0u8);
    let got2 = crate::gamepkg::file_read(grant, 0x48, &mut disc[..])?;
    if got2 != disc_size { return Err(-3); }
    let disc_type = be32(&disc, 0);
    let comp = be32(&disc, 4);
    let chunk_size = be32(&disc, 12);
    if disc_type != 1u32 || comp != 5u32 || chunk_size == 0u32 || (chunk_size % 0x8000u32) != 0u32 { return Err(-5); }
    let mut off = 16usize + 0x80usize;
    let n_part = be32(&disc, off); off += 4usize;
    let _part_t_size = be32(&disc, off); off += 4usize;
    let _part_off = be64(&disc, off); off += 8usize;
    off += 20usize;
    let n_raw = be32(&disc, off); off += 4usize;
    let _raw_off = be64(&disc, off); off += 8usize;
    let _raw_size = be32(&disc, off); off += 4usize;
    let n_groups = be32(&disc, off); off += 4usize;
    let group_off = be64(&disc, off); off += 8usize;
    let group_size = be32(&disc, off); off += 4usize;
    if n_part != 0u32 || n_raw == 0u32 || n_groups == 0u32 { return Err(-5); }
    let groups = read_groups(grant, group_off, group_size, n_groups)?;
    Ok(Rvz { grant, iso_size, chunk_size, groups })
}

fn read_groups(grant: u64, off: u64, size: u32, n: u32) -> std::result::Result<Vec<Group>, i32> {
    let mut comp: Vec<u8> = Vec::new();
    comp.resize(size as usize, 0u8);
    let got = crate::gamepkg::file_read(grant, off, &mut comp[..])?;
    if got != comp.len() { return Err(-3); }
    let raw = crate::zstd_dec::decompress(&comp[..], n * 12u32)?;
    let mut out: Vec<Group> = Vec::new();
    out.resize(n as usize, Group { data_off: 0u64, data_size: 0u32, compressed: 0u8, packed_size: 0u32 });
    let mut i: u32 = 0u32;
    while i < n {
        let o = (i as usize) * 12usize;
        let do4 = be32(&raw, o);
        let ds = be32(&raw, o + 4usize);
        let packed = be32(&raw, o + 8usize);
        let compressed = if (ds >> 31u32) != 0u32 { 1u8 } else { 0u8 };
        out[i as usize] = Group { data_off: (do4 as u64) * 4u64, data_size: ds & 0x7fffffffu32, compressed, packed_size: packed };
        i += 1u32;
    }
    Ok(out)
}

fn be32(b: &[u8], o: usize) -> u32 {
    ((b[o] as u32) << 24u32) | ((b[o + 1usize] as u32) << 16u32) | ((b[o + 2usize] as u32) << 8u32) | (b[o + 3usize] as u32)
}
fn be64(b: &[u8], o: usize) -> u64 {
    ((be32(b, o) as u64) << 32u32) | (be32(b, o + 4usize) as u64)
}
