pub struct Header {
    pub game_code: [u8; 4],
    pub disc_id: [u8; 2],
    pub revision: u8,
    pub region: u8,
    pub title: [u8; 64],
    pub dol_offset: u64,
    pub fst_offset: u64,
    pub fst_size: u64,
    pub disk_size: u64,
    pub valid: bool,
}

pub fn read(img: &mut crate::image::Image) -> std::result::Result<Header, i32> {
    let mut raw = [0u8; 1088];
    let got = crate::image::read(img, 0, &mut raw)?;
    if got != raw.len() {
        return Err(-3);
    }
    let mut header = Header {
        game_code: [0u8; 4],
        disc_id: [0u8; 2],
        revision: raw[6],
        region: raw[0x61],
        title: [0u8; 64],
        dol_offset: crate::bytes::be32(&raw, 0x420),
        fst_offset: crate::bytes::be32(&raw, 0x424),
        fst_size: crate::bytes::be32(&raw, 0x428),
        disk_size: img.size,
        valid: false,
    };
    let mut index = 0usize;
    while index < 4 {
        header.game_code[index] = raw[index];
        index += 1;
    }
    index = 0;
    while index < 2 {
        header.disc_id[index] = raw[4 + index];
        index += 1;
    }
    index = 0;
    while index < 64 {
        header.title[index] = raw[0x20 + index];
        index += 1;
    }
    let dvd = raw[0x1c] == 0xc2 && raw[0x1d] == 0x33 && raw[0x1e] == 0x9f && raw[0x1f] == 0x3d;
    let code = header.game_code[0] == b'G'
        && header.game_code[1] == b'M'
        && header.game_code[2] == b'S'
        && header.game_code[3] == b'E';
    let revision = header.revision == 0 && header.disc_id[0] == b'0' && header.disc_id[1] == b'1';
    let fst = header.fst_offset >= 0x440
        && header.fst_size >= 12
        && header.fst_size <= 67108864
        && header.fst_offset < img.size
        && header.fst_size <= img.size - header.fst_offset;
    header.valid = dvd && code && revision && fst;
    Ok(header)
}
