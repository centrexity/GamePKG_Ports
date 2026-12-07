use std::vec::Vec;

pub struct Image {
    pub grant: u64,
    pub ciso: bool,
    pub block_size: u64,
    pub map: Vec<i64>,
    pub size: u64,
    pub rvz: u8,
    pub rvz_meta: OptionRvz,
    pub rvz_cache: Vec<u8>,
    pub rvz_cache_group: i64,
}

pub struct OptionRvz {
    pub has: u8,
    pub v: crate::rvz::Rvz,
}

impl OptionRvz {
    fn none() -> OptionRvz {
        OptionRvz { has: 0u8, v: crate::rvz::Rvz { grant: 0u64, iso_size: 0u64, chunk_size: 0u32, groups: Vec::new() } }
    }
}

const CISO_HEADER: usize = 32768;
const CISO_MAP: usize = CISO_HEADER - 8;
const FULL_DISC: u64 = 1459978240;

pub fn open() -> std::result::Result<Image, i32> {
    let list = crate::gamepkg::grants()?;
    let mut index = 0usize;
    while index < list.len() {
        if list[index].kind == 3 {
            return open_grant(list[index].id);
        }
        index += 1;
    }
    Err(-4)
}

fn open_grant(grant: u64) -> std::result::Result<Image, i32> {
    let mut magic = [0u8; 4];
    let got = crate::gamepkg::file_read(grant, 0, &mut magic)?;
    if got != 4 {
        return Err(-3);
    }
    if magic[0] == b'C' && magic[1] == b'I' && magic[2] == b'S' && magic[3] == b'O' {
        return open_ciso(grant);
    }
    if magic[0] == b'R' && magic[1] == b'V' && magic[2] == b'Z' {
        return open_rvz(grant);
    }
    let size = crate::gamepkg::file_size(grant)?;
    Ok(Image {
        grant,
        ciso: false,
        block_size: 0,
        map: Vec::new(),
        size,
        rvz: 0u8,
        rvz_meta: OptionRvz::none(),
        rvz_cache: Vec::new(),
        rvz_cache_group: -1i64,
    })
}

fn open_ciso(grant: u64) -> std::result::Result<Image, i32> {
    let mut header = [0u8; CISO_HEADER];
    let got = crate::gamepkg::file_read(grant, 0, &mut header)?;
    if got != CISO_HEADER {
        return Err(-3);
    }
    let block_size = crate::bytes::le32(&header, 4);
    if block_size == 0 || block_size > 67108864 {
        return Err(-5);
    }
    let mut used = 0usize;
    let mut index = 0usize;
    while index < CISO_MAP {
        if header[8 + index] != 0 {
            used = index + 1;
        }
        index += 1;
    }
    let mut map = Vec::with_capacity(used);
    map.resize(used, -1i64);
    let mut position = CISO_HEADER as i64;
    index = 0;
    while index < used {
        if header[8 + index] != 0 {
            map[index] = position;
            position += block_size as i64;
        }
        index += 1;
    }
    let mut size = (used as u64) * block_size;
    if size < FULL_DISC && CISO_MAP as u64 * block_size >= FULL_DISC {
        size = FULL_DISC;
    }
    Ok(Image {
        grant,
        ciso: true,
        block_size,
        map,
        size,
        rvz: 0u8,
        rvz_meta: OptionRvz::none(),
        rvz_cache: Vec::new(),
        rvz_cache_group: -1i64,
    })
}

fn open_rvz(grant: u64) -> std::result::Result<Image, i32> {
    let rvz = crate::rvz::open(grant)?;
    let size = rvz.iso_size;
    let bs = rvz.chunk_size as u64;
    Ok(Image {
        grant,
        ciso: false,
        block_size: bs,
        map: Vec::new(),
        size,
        rvz: 1u8,
        rvz_meta: OptionRvz { has: 1u8, v: rvz },
        rvz_cache: Vec::new(),
        rvz_cache_group: -1i64,
    })
}

pub fn read(img: &mut Image, offset: u64, buffer: &mut [u8]) -> std::result::Result<usize, i32> {
    if offset >= img.size {
        return Ok(0);
    }
    let available = img.size - offset;
    let mut want = buffer.len() as u64;
    if want > available {
        want = available;
    }
    if want == 0 {
        return Ok(0);
    }
    if img.rvz != 0u8 {
        return read_rvz(img, offset, &mut buffer[..want as usize]);
    }
    if !img.ciso {
        return crate::gamepkg::file_read(img.grant, offset, &mut buffer[..want as usize]);
    }
    let mut done = 0usize;
    while (done as u64) < want {
        let position = offset + done as u64;
        let block = position / img.block_size;
        let inside = position % img.block_size;
        let mut chunk = img.block_size - inside;
        if chunk > want - done as u64 {
            chunk = want - done as u64;
        }
        let start = done;
        let end = done + chunk as usize;
        if block >= img.map.len() as u64 || img.map[block as usize] < 0 {
            let mut at = start;
            while at < end {
                buffer[at] = 0;
                at += 1;
            }
        } else {
            let at = img.map[block as usize] as u64 + inside;
            let got = crate::gamepkg::file_read(img.grant, at, &mut buffer[start..end])?;
            if got != chunk as usize {
                return Err(-3);
            }
        }
        done = end;
    }
    Ok(done)
}

fn read_rvz(img: &mut Image, offset: u64, out: &mut [u8]) -> std::result::Result<usize, i32> {
    let mut done = 0usize;
    while done < out.len() {
        let pos = offset + done as u64;
        let group = (pos / img.block_size) as i64;
        ensure_rvz_group(img, group)?;
        let inside = (pos % img.block_size) as usize;
        let avail = if img.rvz_cache.len() > inside { img.rvz_cache.len() - inside } else { 0usize };
        if avail == 0usize { break; }
        let mut n = avail;
        let rem = out.len() - done;
        if n > rem { n = rem; }
        let mut i = 0usize;
        while i < n {
            out[done + i] = img.rvz_cache[inside + i];
            i += 1;
        }
        done += n;
    }
    Ok(done)
}

fn ensure_rvz_group(img: &mut Image, group: i64) -> std::result::Result<(), i32> {
    if img.rvz_cache_group == group { return Ok(()); }
    let g = decode_rvz_group(img, group as usize)?;
    img.rvz_cache = g;
    img.rvz_cache_group = group;
    Ok(())
}

fn decode_rvz_group(img: &Image, group: usize) -> std::result::Result<Vec<u8>, i32> {
    if img.rvz_meta.has == 0u8 { return Err(-5); }
    let rvz = &img.rvz_meta.v;
    if group >= rvz.groups.len() { return Err(-3); }
    let g_data_off = rvz.groups[group].data_off;
    let g_data_size = rvz.groups[group].data_size;
    let g_compressed = rvz.groups[group].compressed;
    let g_packed_size = rvz.groups[group].packed_size;
    let bs = img.block_size as usize;
    let grant = img.grant;
    if g_data_size == 0u32 {
        let mut out: Vec<u8> = Vec::new();
        out.resize(bs, 0u8);
        return Ok(out);
    }
    let mut comp: Vec<u8> = Vec::new();
    comp.resize(g_data_size as usize, 0u8);
    let got = crate::gamepkg::file_read(grant, g_data_off, &mut comp[..])?;
    if got != comp.len() { return Err(-3); }
    let decoded: Vec<u8> = if g_compressed != 0u8 {
        crate::zstd_dec::decompress(&comp[..], g_packed_size)?
    } else {
        comp
    };
    let expected = if g_packed_size == 0u32 { decoded.len() } else { g_packed_size as usize };
    let mut out = if g_packed_size == 0u32 {
        decoded
    } else {
        unpack_rvz(&decoded, expected)?
    };
    if out.len() < bs { out.resize(bs, 0u8); }
    if out.len() > bs { out.truncate(bs); }
    Ok(out)
}

fn unpack_rvz(data: &[u8], expected: usize) -> std::result::Result<Vec<u8>, i32> {
    let mut out: Vec<u8> = Vec::new();
    out.resize(expected, 0u8);
    let mut out_pos: usize = 0usize;
    let mut at: usize = 0usize;
    while at < data.len() {
        if at + 4usize > data.len() { return Err(-5); }
        let size = ((data[at] as u32) << 24u32) | ((data[at + 1usize] as u32) << 16u32) | ((data[at + 2usize] as u32) << 8u32) | (data[at + 3usize] as u32);
        at += 4usize;
        let packed = (size & 0x80000000u32) != 0u32;
        let n = (size & 0x7fffffffu32) as usize;
        if packed {
            if at + 68usize > data.len() { return Err(-5); }
            prng_fill_at(&mut out[..], &mut out_pos, &data[at..(at + 68usize)], n)?;
            at += 68usize;
        } else {
            if at + n > data.len() { return Err(-5); }
            let mut i: usize = 0usize;
            while i < n {
                if out_pos < out.len() { out[out_pos] = data[at + i]; }
                out_pos += 1usize;
                i += 1usize;
            }
            at += n;
        }
    }
    if out_pos < expected { /* already zeroed */ }
    Ok(out)
}

fn prng_fill_at(out: &mut [u8], out_pos: &mut usize, seed: &[u8], n: usize) -> std::result::Result<(), i32> {
    let mut buffer: [u32; 521] = [0u32; 521];
    let mut i: usize = 0usize;
    while i < 17usize {
        let o = i * 4usize;
        buffer[i] = ((seed[o] as u32) << 24u32) | ((seed[o + 1usize] as u32) << 16u32) | ((seed[o + 2usize] as u32) << 8u32) | (seed[o + 3usize] as u32);
        i += 1usize;
    }
    while i < 521usize {
        let v = (buffer[i - 17usize] << 23u32) ^ (buffer[i - 16usize] >> 9u32) ^ buffer[i - 1usize];
        buffer[i] = v;
        i += 1usize;
    }
    let mut rounds: u32 = 0u32;
    while rounds < 4u32 {
        prng_advance(&mut buffer);
        rounds += 1u32;
    }
    let mut produced: usize = 0usize;
    let mut idx: usize = 0usize;
    while produced < n {
        if idx == 521usize {
            prng_advance(&mut buffer);
            idx = 0usize;
        }
        let v = buffer[idx];
        idx += 1usize;
        let b0 = (v >> 24u32) as u8;
        let b1 = (v >> 16u32) as u8;
        let b2 = (v >> 8u32) as u8;
        let b3 = v as u8;
        let bytes = [b0, b1, b2, b3];
        let mut b: usize = 0usize;
        while b < 4usize && produced < n {
            let p = *out_pos;
            if p < out.len() { out[p] = bytes[b]; }
            *out_pos = p + 1usize;
            produced += 1usize;
            b += 1usize;
        }
    }
    Ok(())
}

fn prng_advance(buffer: &mut [u32; 521]) {
    let mut i: usize = 0usize;
    while i < 32usize { buffer[i] ^= buffer[i + 489usize]; i += 1usize; }
    while i < 521usize { buffer[i] ^= buffer[i - 32usize]; i += 1usize; }
}
