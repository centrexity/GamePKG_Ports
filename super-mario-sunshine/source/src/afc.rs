pub struct Afc {
    pub data: Vec<u8>,
    pub samples: u32,
    pub sample_rate: u32,
    pub channels: u32,
}

fn get_u8(b: &[u8], o: u32) -> u32 {
    let i = o as usize;
    if i < b.len() { b[i] as u32 } else { 0u32 }
}
fn be16(b: &[u8], o: u32) -> u32 { (get_u8(b, o) << 8) | get_u8(b, o + 1) }
fn be32(b: &[u8], o: u32) -> u32 { (get_u8(b, o) << 24) | (get_u8(b, o + 1) << 16) | (get_u8(b, o + 2) << 8) | get_u8(b, o + 3) }
fn be32s(b: &[u8], o: u32) -> i32 { be32(b, o) as i32 }

pub fn parse(data: &[u8]) -> std::result::Result<Afc, i32> {
    if data.len() < 0x20 { return Err(-5); }
    // AFC header: 0x00=file size-ish, 0x04=num_samples, 0x08=sample_rate, 0x0a=4, 0x0c=16 (per vgmstream afc.c)
    let ns = be32s(data, 0x04);
    let sr = be16(data, 0x08);
    let bps = be16(data, 0x0a);
    let spf = be16(data, 0x0c);
    if ns <= 0 || sr == 0 || bps != 4 || spf != 16 { return Err(-6); }
    let mut v: Vec<u8> = Vec::with_capacity(data.len());
    v.resize(data.len(), 0u8);
    let mut i: u32 = 0;
    let n = data.len() as u32;
    while i < n {
        v[i as usize] = data[i as usize];
        i += 1;
    }
    Ok(Afc { data: v, samples: ns as u32, sample_rate: sr, channels: 2 })
}

fn clamp16(v: i32) -> i16 {
    if v > 32767 { 32767i16 } else if v < -32768 { -32768i16 } else { v as i16 }
}

fn coef_c1(idx: u32) -> i32 {
    // vgmstream afc_decoder.c coefficients
    if idx == 0 { 0 }
    else if idx == 1 { 2048 }
    else if idx == 2 { 0 }
    else if idx == 3 { 1024 }
    else if idx == 4 { 4096 }
    else if idx == 5 { 3584 }
    else if idx == 6 { 3072 }
    else if idx == 7 { 4608 }
    else if idx == 8 { 4200 }
    else if idx == 9 { 4800 }
    else if idx == 10 { 5120 }
    else if idx == 11 { 2048 }
    else if idx == 12 { 1024 }
    else if idx == 13 { -1024 }
    else if idx == 14 { -1024 }
    else { -2048 }
}
fn coef_c2(idx: u32) -> i32 {
    if idx == 0 { 0 }
    else if idx == 1 { 0 }
    else if idx == 2 { 2048 }
    else if idx == 3 { 1024 }
    else if idx == 4 { -2048 }
    else if idx == 5 { -1536 }
    else if idx == 6 { -1024 }
    else if idx == 7 { -2560 }
    else if idx == 8 { -2248 }
    else if idx == 9 { -2300 }
    else if idx == 10 { -3072 }
    else if idx == 11 { -2048 }
    else if idx == 12 { -1024 }
    else if idx == 13 { 1024 }
    else if idx == 14 { 0 }
    else { 0 }
}

fn decode_nibble(nib: i32, scale: i32, c0: i32, c1: i32, h1: i32, h2: i32) -> i32 {
    // vgmstream AFC: sample = clamp16(((nib * (1<<scale)) << 11 + c0*h1 + c1*h2) >> 11)
    let scale_factor = 1i32 << scale;
    let s = (((nib * scale_factor) << 11) + c0 * h1 + c1 * h2) >> 11;
    if s > 32767 { 32767 } else if s < -32768 { -32768 } else { s }
}

pub fn decode_stereo(afc: &Afc, max_samples: u32) -> Vec<i16> {
    let total = if afc.samples < max_samples { afc.samples } else { max_samples };
    let total2 = total.saturating_mul(2) as usize;
    let mut out: Vec<i16> = Vec::with_capacity(total2);
    let mut k: usize = 0;
    while k < total2 { { let __push_value = 0i16; let __push_at = out.len(); out.resize(__push_at + 1usize, __push_value.clone()); out[__push_at] = __push_value; }; k += 1; }
    let mut h1l: i32 = 0; let mut h2l: i32 = 0;
    let mut h1r: i32 = 0; let mut h2r: i32 = 0;
    let mut produced: u32 = 0;
    let data_off: u32 = 0x20;
    let frame_bytes: u32 = 0x09;
    let mut frame_pair: u32 = 0;
    let data_len = afc.data.len() as u32;
    let mut out_idx: usize = 0;
    while produced < total {
        let lo = data_off + frame_pair * frame_bytes * 2;
        let ro = lo + frame_bytes;
        if ro + frame_bytes > data_len { break; }
        let lhead = get_u8(&afc.data, lo) as u8;
        let lscale = ((lhead >> 4) & 0x0f) as i32;
        let lidx = (lhead & 0x0f) as u32;
        let lc0 = coef_c1(lidx); let lc1 = coef_c2(lidx);
        let rhead = get_u8(&afc.data, ro) as u8;
        let rscale = ((rhead >> 4) & 0x0f) as i32;
        let ridx = (rhead & 0x0f) as u32;
        let rc0 = coef_c1(ridx); let rc1 = coef_c2(ridx);
        let mut j: u32 = 0;
        while j < 16 && produced < total {
            let lbyte = get_u8(&afc.data, lo + 1 + (j >> 1)) as u8;
            let lnib = if (j & 1) == 0 { (lbyte >> 4) as i32 } else { (lbyte & 0x0f) as i32 };
            let lsigned = if lnib >= 8 { lnib - 16 } else { lnib };
            let ls = decode_nibble(lsigned, lscale, lc0, lc1, h1l, h2l);
            h2l = h1l; h1l = ls;
            let rbyte = get_u8(&afc.data, ro + 1 + (j >> 1)) as u8;
            let rnib = if (j & 1) == 0 { (rbyte >> 4) as i32 } else { (rbyte & 0x0f) as i32 };
            let rsigned = if rnib >= 8 { rnib - 16 } else { rnib };
            let rs = decode_nibble(rsigned, rscale, rc0, rc1, h1r, h2r);
            h2r = h1r; h1r = rs;
            if out_idx + 1 < out.len() {
                out[out_idx] = clamp16(ls);
                out[out_idx + 1] = clamp16(rs);
            }
            out_idx += 2;
            produced += 1;
            j += 1;
        }
        frame_pair += 1;
    }
    out
}
