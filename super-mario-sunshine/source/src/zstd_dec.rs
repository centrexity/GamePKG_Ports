use std::vec::Vec;

pub fn decompress(data: &[u8], expected: u32) -> std::result::Result<Vec<u8>, i32> {
    let mut out: Vec<u8> = Vec::new();
    if expected > 0u32 { out = Vec::with_capacity(expected as usize); }
    let mut pos: u32 = 0u32;
    let len = data.len() as u32;
    let mut rep0: u32 = 1u32;
    let mut rep1: u32 = 4u32;
    let mut rep2: u32 = 8u32;
    let mut huff: HuffTab = huff_empty();
    let mut ll_prev: FseTab = fse_empty();
    let mut of_prev: FseTab = fse_empty();
    let mut ml_prev: FseTab = fse_empty();
    let mut ll_has: u8 = 0u8;
    let mut of_has: u8 = 0u8;
    let mut ml_has: u8 = 0u8;
    while pos < len {
        if pos + 4u32 > len { break; }
        let m = le32(data, pos);
        if m == 0xFD2FB528u32 {
            pos += 4u32;
            let r = decode_frame(data, pos, &mut out, &mut rep0, &mut rep1, &mut rep2, &mut huff, &mut ll_prev, &mut of_prev, &mut ml_prev, &mut ll_has, &mut of_has, &mut ml_has);
            match r { Ok(np) => { pos = np; } Err(e) => { return Err(e); } }
        } else if (m & 0xFFFFFFF0u32) == 0x184D2A50u32 {
            pos += 4u32;
            if pos + 4u32 > len { return Err(-1); }
            let sz = le32(data, pos);
            pos += 4u32;
            if pos + sz > len { return Err(-1); }
            pos += sz;
        } else { break; }
        if expected > 0u32 { if (out.len() as u32) >= expected { break; } }
    }
    if expected > 0u32 { if (out.len() as u32) != expected { return Err(-2); } }
    Ok(out)
}

fn le32(d: &[u8], a: u32) -> u32 {
    let i = a as usize;
    (d[i] as u32) | ((d[i + 1usize] as u32) << 8u32) | ((d[i + 2usize] as u32) << 16u32) | ((d[i + 3usize] as u32) << 24u32)
}

struct Rbr { idx: i32, bits_consumed: u8, extra_bits: u32, src: Vec<u8>, bit_container: u64 }
fn rbr_new(source: &[u8]) -> std::result::Result<Rbr, i32> {
    let n = source.len();
    let mut src: Vec<u8> = Vec::new();
    src.resize(n, 0u8);
    let mut i: usize = 0usize;
    while i < n { src[i] = source[i]; i += 1usize; }
    Ok(Rbr { idx: src.len() as i32, bits_consumed: 64u8, extra_bits: 0u32, src, bit_container: 0u64 })
}
fn rbr_bits_left(r: &Rbr) -> i32 { r.idx * 8i32 + (64i32 - r.bits_consumed as i32) - r.extra_bits as i32 }
fn rbr_refill(r: &mut Rbr) {
    let bc = (r.bits_consumed / 8u8) as i32;
    if bc == 0i32 { return; }
    if r.idx >= bc {
        r.idx -= bc;
        r.bits_consumed = r.bits_consumed & 7u8;
        let mut v: u64 = 0u64;
        let mut i: u32 = 0u32;
        while i < 8u32 {
            let j = (r.idx as u32) + i;
            let b = if (j as usize) < r.src.len() { r.src[j as usize] as u64 } else { 0u64 };
            v |= b << (i * 8u32);
            i += 1u32;
        }
        r.bit_container = v;
    } else if r.idx > 0i32 {
        let mut v: u64 = 0u64;
        let mut i: usize = 0usize;
        let mut lim = r.src.len();
        if lim > 8usize { lim = 8usize; }
        while i < lim { v |= (r.src[i] as u64) << (i * 8usize); i += 1usize; }
        r.bit_container = v;
        let old = r.idx;
        r.idx = 0i32;
        r.bits_consumed -= 8u8 * (old as u8);
        r.bit_container <<= r.bits_consumed;
        r.extra_bits += r.bits_consumed as u32;
        r.bits_consumed = 0u8;
    } else if r.bits_consumed < 64u8 {
        r.bit_container <<= r.bits_consumed;
        r.extra_bits += r.bits_consumed as u32;
        r.bits_consumed = 0u8;
    } else {
        r.extra_bits += r.bits_consumed as u32;
        r.bits_consumed = 0u8;
        r.bit_container = 0u64;
    }
}
fn rbr_get_bits(r: &mut Rbr, n: u32) -> u32 {
    if n == 0u32 { return 0u32; }
    if (r.bits_consumed as u32) + n > 64u32 { rbr_refill(r); }
    let mask = if n >= 64u32 { 0xFFFFFFFFFFFFFFFFu64 } else { (1u64 << n) - 1u64 };
    let shift_by = 64u32 - (r.bits_consumed as u32) - n;
    let val = (r.bit_container >> shift_by) & mask;
    r.bits_consumed += n as u8;
    val as u32
}
fn rbr_take(r: &mut Rbr, n: u32) -> std::result::Result<u32, i32> { Ok(rbr_get_bits(r, n)) }

struct Fbr { idx: u32, len: u32, consumed: u32 }
fn fbr_new(n: u32) -> Fbr { Fbr { idx: 0u32, len: n, consumed: 0u32 } }
fn fbr_bits_left(br: &Fbr) -> u32 { br.len * 8u32 - br.idx }
fn fbr_bits_read(br: &Fbr) -> u32 { br.consumed }
fn fbr_return_bits(br: &mut Fbr, n: u32) { if br.idx >= n { br.idx -= n; } else { br.idx = 0u32; } if br.consumed >= n { br.consumed -= n; } else { br.consumed = 0u32; } }
fn fbr_get(source: &[u8], br: &mut Fbr, n: u32) -> std::result::Result<u32, i32> {
    if n == 0u32 { return Ok(0u32); }
    if n > 32u32 { return Err(-15); }
    if fbr_bits_left(br) < n { return Err(-15); }
    let bits_left_in_current_byte = 8u32 - (br.idx % 8u32);
    let bits_not_needed = 8u32 - bits_left_in_current_byte;
    let cur = source[(br.idx / 8u32) as usize] as u32;
    let mut value = (cur >> bits_not_needed) & ((1u32 << bits_left_in_current_byte) - 1u32);
    if bits_left_in_current_byte >= n {
        value &= (1u32 << n) - 1u32;
        br.idx += n;
    } else {
        br.idx += bits_left_in_current_byte;
        let full_bytes = (n - bits_left_in_current_byte) / 8u32;
        let bits_last = n - bits_left_in_current_byte - full_bytes * 8u32;
        let mut bit_shift = bits_left_in_current_byte;
        let mut fb: u32 = 0u32;
        while fb < full_bytes {
            let b = source[(br.idx / 8u32) as usize] as u32;
            value |= b << bit_shift;
            br.idx += 8u32;
            bit_shift += 8u32;
            fb += 1u32;
        }
        if bits_last > 0u32 {
            let b = source[(br.idx / 8u32) as usize] as u32;
            let val_last = b & ((1u32 << bits_last) - 1u32);
            value |= val_last << bit_shift;
            br.idx += bits_last;
        }
    }
    br.consumed += n;
    Ok(value)
}

struct FseEntry { sym: u16, bits: u8, base: u32 }
impl Clone for FseEntry { fn clone(&self) -> FseEntry { FseEntry { sym: self.sym, bits: self.bits, base: self.base } } }
impl Copy for FseEntry {}
struct FseTab { log: u32, dec: Vec<FseEntry> }
struct FseDec { state: u32 }
fn fse_empty() -> FseTab { FseTab { log: 0u32, dec: Vec::new() } }
fn fse_copy(dst: &mut FseTab, src: &FseTab) {
    dst.log = src.log;
    let n = src.dec.len();
    let mut dec: Vec<FseEntry> = Vec::new();
    dec.resize(n, FseEntry { sym: 0u16, bits: 0u8, base: 0u32 });
    let mut i: usize = 0usize;
    while i < n { dec[i].sym = src.dec[i].sym; dec[i].bits = src.dec[i].bits; dec[i].base = src.dec[i].base; i += 1usize; }
    dst.dec = dec;
}
fn fse_new(br: &mut Rbr, t: &FseTab) -> std::result::Result<FseDec, i32> {
    if t.log == 0u32 { return Ok(FseDec { state: 0u32 }); }
    let st = rbr_take(br, t.log)?;
    Ok(FseDec { state: st })
}
fn fse_peek(d: &FseDec, t: &FseTab) -> u32 { t.dec[d.state as usize].sym as u32 }
fn fse_next(d: &mut FseDec, br: &mut Rbr, t: &FseTab) -> std::result::Result<u32, i32> {
    let e_sym = t.dec[d.state as usize].sym as u32;
    let e_bits = t.dec[d.state as usize].bits as u32;
    let e_base = t.dec[d.state as usize].base;
    let v = rbr_take(br, e_bits)?;
    d.state = e_base + v;
    Ok(e_sym)
}

fn highest_bit_set(x: u32) -> u32 {
    if x == 0u32 { return 0u32; }
    let mut v = x;
    let mut n: u32 = 0u32;
    while v > 0u32 { v >>= 1u32; n += 1u32; }
    n
}
fn next_position(mut p: u32, table_size: u32) -> u32 {
    p += (table_size >> 1u32) + (table_size >> 3u32) + 3u32;
    p &= table_size - 1u32;
    p
}
fn calc_baseline(num_states_total: u32, num_states_symbol: u32, state_number: u32) -> u32 {
    if num_states_symbol == 0u32 { return 0u32; }
    let hb = highest_bit_set(num_states_symbol);
    let pow2 = 1u32 << (hb - 1u32);
    let num_state_slices = if pow2 == num_states_symbol { num_states_symbol } else { 1u32 << hb };
    let num_double_width_state_slices = num_state_slices - num_states_symbol;
    let num_single_width_state_slices = num_states_symbol - num_double_width_state_slices;
    let slice_width = num_states_total / num_state_slices;
    if state_number < num_double_width_state_slices { num_single_width_state_slices * slice_width + state_number * slice_width * 2u32 }
    else { (state_number - num_double_width_state_slices) * slice_width }
}
fn calc_numbits(num_states_total: u32, num_states_symbol: u32, state_number: u32) -> u8 {
    if num_states_symbol == 0u32 { return 0u8; }
    let hb = highest_bit_set(num_states_symbol);
    let pow2 = 1u32 << (hb - 1u32);
    let num_state_slices = if pow2 == num_states_symbol { num_states_symbol } else { 1u32 << hb };
    let num_double_width_state_slices = num_state_slices - num_states_symbol;
    let slice_width = num_states_total / num_state_slices;
    let num_bits = highest_bit_set(slice_width) - 1u32;
    if state_number < num_double_width_state_slices { (num_bits + 1u32) as u8 } else { num_bits as u8 }
}

fn build_fse_tab(probs: &Vec<i32>, max_sym: u32, acc_log: u32) -> std::result::Result<FseTab, i32> {
    let size = 1u32 << acc_log;
    let mut dec: Vec<FseEntry> = Vec::new();
    dec.resize(size as usize, FseEntry { sym: 0u16, bits: 0u8, base: 0u32 });
    let mut high: i32 = (size as i32) - 1i32;
    let mut sym: u32 = 0u32;
    while sym <= max_sym {
        let p = if (sym as usize) < probs.len() { probs[sym as usize] } else { 0i32 };
        if p == -1i32 {
            if high < 0i32 { return Err(-40); }
            let h = high as usize;
            dec[h].sym = sym as u16;
            dec[h].bits = acc_log as u8;
            dec[h].base = 0u32;
            high -= 1i32;
        }
        sym += 1u32;
    }
    let mut pos: u32 = 0u32;
    sym = 0u32;
    while sym <= max_sym {
        let p = if (sym as usize) < probs.len() { probs[sym as usize] } else { 0i32 };
        if p > 0i32 {
            let mut j: i32 = 0i32;
            while j < p {
                dec[pos as usize].sym = sym as u16;
                pos = next_position(pos, size);
                while pos as i32 > high { pos = next_position(pos, size); }
                j += 1i32;
            }
        }
        sym += 1u32;
    }
    let mut sym_counters: Vec<u32> = Vec::new();
    sym_counters.resize((max_sym + 1u32) as usize, 0u32);
    let negative_idx = (high as u32).wrapping_add(1u32);
    let mut idx: u32 = 0u32;
    while idx < negative_idx {
        let u = idx as usize;
        let symbol = dec[u].sym as u32;
        let p = if (symbol as usize) < probs.len() { probs[symbol as usize] } else { 0i32 };
        let cnt = sym_counters[symbol as usize];
        let ps = if p < 0i32 { 0u32 } else { p as u32 };
        let nb = calc_numbits(size, ps, cnt);
        let bl = calc_baseline(size, ps, cnt);
        sym_counters[symbol as usize] = cnt + 1u32;
        dec[u].base = bl;
        dec[u].bits = nb;
        idx += 1u32;
    }
    Ok(FseTab { log: acc_log, dec })
}

fn read_fse_table_fwd(src: &[u8], max_sym: u32, max_acc: u32) -> std::result::Result<(FseTab, u32), i32> {
    let mut br = fbr_new(src.len() as u32);
    let al4 = fbr_get(src, &mut br, 4u32)?;
    let acc_log = al4 + 5u32;
    if acc_log > max_acc { return Err(-41); }
    let mut probs: Vec<i32> = Vec::new();
    probs.resize((max_sym + 1u32) as usize, 0i32);
    let mut probs_len: u32 = 0u32;
    let prob_total = 1i32 << (acc_log as i32);
    let mut prob_counter: i32 = 0i32;
    while prob_counter < prob_total {
        let max_remaining = (prob_total - prob_counter + 1i32) as u32;
        let bits_to_read = highest_bit_set(max_remaining);
        let unchecked = fbr_get(src, &mut br, bits_to_read)? as i32;
        let low_threshold = ((1i32 << (bits_to_read as i32)) - 1i32) - (max_remaining as i32);
        let mask = (1i32 << ((bits_to_read as i32) - 1i32)) - 1i32;
        let small = unchecked & mask;
        let value = if small < low_threshold {
            fbr_return_bits(&mut br, 1u32);
            small
        } else if unchecked > mask {
            unchecked - low_threshold
        } else {
            unchecked
        };
        let prob = value - 1i32;
        if probs_len > max_sym { return Err(-43); }
        probs[probs_len as usize] = prob;
        probs_len += 1u32;
        if prob != 0i32 {
            if prob > 0i32 { prob_counter += prob; } else { prob_counter += 1i32; }
        } else {
            loop {
                let skip = fbr_get(src, &mut br, 2u32)? as u32;
                let mut z: u32 = 0u32;
                while z < skip {
                    if probs_len > max_sym { return Err(-43); }
                    probs[probs_len as usize] = 0i32;
                    probs_len += 1u32;
                    z += 1u32;
                }
                if skip != 3u32 { break; }
            }
        }
    }
    if prob_counter != prob_total { return Err(-42); }
    let brd = fbr_bits_read(&br);
    let bytes_read = if brd % 8u32 == 0u32 { brd / 8u32 } else { (brd / 8u32) + 1u32 };
    while probs_len < max_sym + 1u32 { probs[probs_len as usize] = 0i32; probs_len += 1u32; }
    let t = build_fse_tab(&probs, max_sym, acc_log)?;
    Ok((t, bytes_read))
}

fn ll_base(code: u32) -> u32 {
    if code < 16u32 { return code; }
    if code == 16u32 { return 16u32; } if code == 17u32 { return 18u32; } if code == 18u32 { return 20u32; } if code == 19u32 { return 22u32; }
    if code == 20u32 { return 24u32; } if code == 21u32 { return 28u32; } if code == 22u32 { return 32u32; } if code == 23u32 { return 40u32; }
    if code == 24u32 { return 48u32; } if code == 25u32 { return 64u32; } if code == 26u32 { return 128u32; } if code == 27u32 { return 256u32; }
    if code == 28u32 { return 512u32; } if code == 29u32 { return 1024u32; } if code == 30u32 { return 2048u32; } if code == 31u32 { return 4096u32; }
    if code == 32u32 { return 8192u32; } if code == 33u32 { return 16384u32; } if code == 34u32 { return 32768u32; } if code == 35u32 { return 65536u32; }
    0u32
}
fn ll_bits(code: u32) -> u32 {
    if code < 16u32 { return 0u32; }
    if code <= 19u32 { return 1u32; } if code <= 21u32 { return 2u32; } if code <= 23u32 { return 3u32; } if code == 24u32 { return 4u32; }
    if code == 25u32 { return 6u32; } if code == 26u32 { return 7u32; } if code == 27u32 { return 8u32; } if code == 28u32 { return 9u32; }
    if code == 29u32 { return 10u32; } if code == 30u32 { return 11u32; } if code == 31u32 { return 12u32; } if code == 32u32 { return 13u32; }
    if code == 33u32 { return 14u32; } if code == 34u32 { return 15u32; } if code == 35u32 { return 16u32; }
    0u32
}
fn ml_base(code: u32) -> u32 {
    if code < 32u32 { return 3u32 + code; }
    if code == 32u32 { return 35u32; } if code == 33u32 { return 37u32; } if code == 34u32 { return 39u32; } if code == 35u32 { return 41u32; }
    if code == 36u32 { return 43u32; } if code == 37u32 { return 47u32; } if code == 38u32 { return 51u32; } if code == 39u32 { return 59u32; }
    if code == 40u32 { return 67u32; } if code == 41u32 { return 83u32; } if code == 42u32 { return 99u32; } if code == 43u32 { return 131u32; }
    if code == 44u32 { return 259u32; } if code == 45u32 { return 515u32; } if code == 46u32 { return 1027u32; } if code == 47u32 { return 2051u32; }
    if code == 48u32 { return 4099u32; } if code == 49u32 { return 8195u32; } if code == 50u32 { return 16387u32; } if code == 51u32 { return 32771u32; }
    if code == 52u32 { return 65539u32; }
    3u32
}
fn ml_bits(code: u32) -> u32 {
    if code < 32u32 { return 0u32; }
    if code <= 35u32 { return 1u32; } if code <= 37u32 { return 2u32; } if code <= 39u32 { return 3u32; } if code <= 41u32 { return 4u32; }
    if code == 42u32 { return 5u32; } if code == 43u32 { return 7u32; } if code == 44u32 { return 8u32; } if code == 45u32 { return 9u32; }
    if code == 46u32 { return 10u32; } if code == 47u32 { return 11u32; } if code == 48u32 { return 12u32; } if code == 49u32 { return 13u32; }
    if code == 50u32 { return 14u32; } if code == 51u32 { return 15u32; } if code == 52u32 { return 16u32; }
    0u32
}

fn default_ll_tab() -> FseTab {
    let mut p: Vec<i32> = Vec::new();
    p.resize(36usize, 0i32);
    p[0]=4; p[1]=3; p[2]=2; p[3]=2; p[4]=2; p[5]=2; p[6]=2; p[7]=2; p[8]=2; p[9]=2; p[10]=2; p[11]=2; p[12]=2; p[13]=1; p[14]=1; p[15]=1;
    p[16]=2; p[17]=2; p[18]=2; p[19]=2; p[20]=2; p[21]=2; p[22]=2; p[23]=2; p[24]=2; p[25]=3; p[26]=2; p[27]=1; p[28]=1; p[29]=1; p[30]=1; p[31]=1;
    p[32]=-1; p[33]=-1; p[34]=-1; p[35]=-1;
    let r = build_fse_tab(&p, 35u32, 6u32);
    match r { Ok(t) => t, Err(_) => fse_empty() }
}
fn default_of_tab() -> FseTab {
    let mut p: Vec<i32> = Vec::new();
    p.resize(29usize, 0i32);
    p[0]=1; p[1]=1; p[2]=1; p[3]=1; p[4]=1; p[5]=1; p[6]=2; p[7]=2; p[8]=2; p[9]=1; p[10]=1; p[11]=1; p[12]=1; p[13]=1; p[14]=1; p[15]=1;
    p[16]=1; p[17]=1; p[18]=1; p[19]=1; p[20]=1; p[21]=1; p[22]=1; p[23]=1; p[24]=-1; p[25]=-1; p[26]=-1; p[27]=-1; p[28]=-1;
    let r = build_fse_tab(&p, 28u32, 5u32);
    match r { Ok(t) => t, Err(_) => fse_empty() }
}
fn default_ml_tab() -> FseTab {
    let mut p: Vec<i32> = Vec::new();
    p.resize(53usize, 0i32);
    p[0]=1; p[1]=4; p[2]=3; p[3]=2; p[4]=2; p[5]=2; p[6]=2; p[7]=2; p[8]=2; p[9]=1; p[10]=1; p[11]=1; p[12]=1; p[13]=1; p[14]=1; p[15]=1;
    p[16]=1; p[17]=1; p[18]=1; p[19]=1; p[20]=1; p[21]=1; p[22]=1; p[23]=1; p[24]=1; p[25]=1; p[26]=1; p[27]=1; p[28]=1; p[29]=1; p[30]=1; p[31]=1;
    p[32]=1; p[33]=1; p[34]=1; p[35]=1; p[36]=1; p[37]=1; p[38]=1; p[39]=1; p[40]=1; p[41]=1; p[42]=1; p[43]=1; p[44]=1; p[45]=1; p[46]=1; p[47]=1;
    p[48]=-1; p[49]=-1; p[50]=-1; p[51]=-1; p[52]=-1;
    let r = build_fse_tab(&p, 52u32, 6u32);
    match r { Ok(t) => t, Err(_) => fse_empty() }
}

fn read_seq_table(src: &[u8], fwd: &mut u32, mode: u32, max_sym: u32, max_acc: u32, kind: u32, prev: &mut FseTab, has: &mut u8) -> std::result::Result<FseTab, i32> {
    if mode == 0u32 {
        let t = if kind == 0u32 { default_ll_tab() } else if kind == 1u32 { default_of_tab() } else { default_ml_tab() };
        fse_copy(prev, &t);
        *has = 1u8;
        return Ok(t);
    }
    if mode == 1u32 {
        if *fwd >= src.len() as u32 { return Err(-44); }
        let sym = src[*fwd as usize] as u32;
        *fwd += 1u32;
        let size = 1u32 << max_acc;
        let mut dec: Vec<FseEntry> = Vec::new();
        dec.resize(size as usize, FseEntry { sym: sym as u16, bits: 0u8, base: 0u32 });
        let t = FseTab { log: max_acc, dec };
        fse_copy(prev, &t);
        *has = 1u8;
        return Ok(t);
    }
    if mode == 2u32 {
        let rem = src.len() as u32 - *fwd;
        let slice = &src[(*fwd as usize)..];
        let r = read_fse_table_fwd(slice, max_sym, max_acc);
        match r {
            Ok((t, used)) => {
                *fwd += used;
                fse_copy(prev, &t);
                *has = 1u8;
                Ok(t)
            }
            Err(e) => Err(e)
        }
    } else {
        if *has == 0u8 { return Err(-45); }
        let mut t = fse_empty();
        fse_copy(&mut t, prev);
        Ok(t)
    }
}

fn compute_offset(of_raw: u32, ll: u32, rep0: &mut u32, rep1: &mut u32, rep2: &mut u32) -> u32 {
    let mut rep = [*rep0, *rep1, *rep2];
    let actual_offset = if ll > 0u32 {
        if of_raw >= 1u32 && of_raw <= 3u32 { rep[(of_raw - 1u32) as usize] } else { of_raw - 3u32 }
    } else {
        if of_raw >= 1u32 && of_raw <= 2u32 { rep[of_raw as usize] } else if of_raw == 3u32 { if rep[0] > 1u32 { rep[0] - 1u32 } else { 1u32 } } else { of_raw - 3u32 }
    };
    if ll > 0u32 {
        if of_raw == 1u32 {
        } else if of_raw == 2u32 {
            rep[1] = rep[0];
            rep[0] = actual_offset;
        } else {
            rep[2] = rep[1];
            rep[1] = rep[0];
            rep[0] = actual_offset;
        }
    } else {
        if of_raw == 1u32 {
            rep[1] = rep[0];
            rep[0] = actual_offset;
        } else {
            rep[2] = rep[1];
            rep[1] = rep[0];
            rep[0] = actual_offset;
        }
    }
    *rep0 = rep[0]; *rep1 = rep[1]; *rep2 = rep[2];
    actual_offset
}

fn exec_sequences(seq_src: &[u8], seq_count: u32, ll_mode: u32, of_mode: u32, ml_mode: u32, lits: &[u8], out: &mut Vec<u8>, rep0: &mut u32, rep1: &mut u32, rep2: &mut u32, ll_prev: &mut FseTab, of_prev: &mut FseTab, ml_prev: &mut FseTab, ll_has: &mut u8, of_has: &mut u8, ml_has: &mut u8) -> std::result::Result<(), i32> {
    let mut fwd: u32 = 0u32;
    let ll_t = read_seq_table(seq_src, &mut fwd, ll_mode, 35u32, 9u32, 0u32, ll_prev, ll_has)?;
    let of_t = read_seq_table(seq_src, &mut fwd, of_mode, 31u32, 8u32, 1u32, of_prev, of_has)?;
    let ml_t = read_seq_table(seq_src, &mut fwd, ml_mode, 52u32, 9u32, 2u32, ml_prev, ml_has)?;
    let bits_part = &seq_src[(fwd as usize)..];
    let mut br = match rbr_new(bits_part) { Ok(v) => v, Err(e) => { return Err(e); } };
    let mut skipped: u32 = 0u32;
    loop { let v = rbr_get_bits(&mut br, 1u32); skipped += 1u32; if v == 1u32 || skipped > 8u32 { break; } }
    if skipped > 8u32 { return Err(-82); }
    let mut ll_st = if ll_mode == 1u32 { FseDec { state: 0u32 } } else { fse_new(&mut br, &ll_t)? };
    let mut of_st = if of_mode == 1u32 { FseDec { state: 0u32 } } else { fse_new(&mut br, &of_t)? };
    let mut ml_st = if ml_mode == 1u32 { FseDec { state: 0u32 } } else { fse_new(&mut br, &ml_t)? };
    let mut lit_pos: u32 = 0u32;
    let mut i: u32 = 0u32;
    while i < seq_count {
        let ll_code = fse_peek(&ll_st, &ll_t);
        let of_code = fse_peek(&of_st, &of_t);
        let ml_code = fse_peek(&ml_st, &ml_t);
        let llb = ll_base(ll_code);
        let llbt = ll_bits(ll_code);
        let mlb = ml_base(ml_code);
        let mlbt = ml_bits(ml_code);
        let of_add = rbr_take(&mut br, of_code)?;
        let ml_add = rbr_take(&mut br, mlbt)?;
        let ll_add = rbr_take(&mut br, llbt)?;
        let ll = llb + ll_add;
        let ml = mlb + ml_add;
        let of_raw = (1u32 << of_code) + of_add;
        if lit_pos + ll > lits.len() as u32 { return Err(-70); }
        let mut j: u32 = 0u32;
        while j < ll { let b = lits[(lit_pos + j) as usize]; let ol = out.len(); out.resize(ol + 1usize, b); j += 1u32; }
        lit_pos += ll;
        let actual_of = compute_offset(of_raw, ll, rep0, rep1, rep2);
        let ol2 = out.len() as u32;
        if actual_of == 0u32 || actual_of > ol2 { return Err(-71); }
        let mut m: u32 = 0u32;
        while m < ml {
            let src_idx = (out.len() as u32) - actual_of;
            let b = out[src_idx as usize];
            let ol3 = out.len();
            out.resize(ol3 + 1usize, b);
            m += 1u32;
        }
        i += 1u32;
        if i < seq_count {
            if ll_mode != 1u32 { fse_next(&mut ll_st, &mut br, &ll_t)?; }
            if ml_mode != 1u32 { fse_next(&mut ml_st, &mut br, &ml_t)?; }
            if of_mode != 1u32 { fse_next(&mut of_st, &mut br, &of_t)?; }
        }
    }
    let mut j: u32 = lit_pos;
    let llrem = lits.len() as u32;
    while j < llrem { let b = lits[j as usize]; let ol = out.len(); out.resize(ol + 1usize, b); j += 1u32; }
    Ok(())
}


struct HuffTab { max_bits: u32, sym: Vec<u8>, bits: Vec<u8>, base: Vec<u32> }
fn huff_empty() -> HuffTab { HuffTab { max_bits: 0u32, sym: Vec::new(), bits: Vec::new(), base: Vec::new() } }
fn build_huff_from_weights(weights: &Vec<u8>) -> std::result::Result<HuffTab, i32> {
    let mut weight_sum: u32 = 0u32;
    let mut i: u32 = 0u32;
    let n = weights.len() as u32;
    while i < n { let w = weights[i as usize] as u32; if w > 0u32 { weight_sum += 1u32 << (w - 1u32); } i += 1u32; }
    if weight_sum == 0u32 { return Err(-54); }
    let max_bits = highest_bit_set(weight_sum);
    let left_over = (1u32 << max_bits) - weight_sum;
    if left_over == 0u32 || (left_over & (left_over - 1u32)) != 0u32 { return Err(-55); }
    let last_weight = highest_bit_set(left_over);
    let mut ranks: Vec<u32> = Vec::new();
    ranks.resize((max_bits + 1u32) as usize, 0u32);
    let mut r: u32 = 0u32; while r <= max_bits { r += 1u32; }
    let mut bits_arr: Vec<u8> = Vec::new();
    bits_arr.resize((n + 1u32) as usize, 0u8);
    i = 0u32;
    while i < n {
        let w = weights[i as usize] as u32;
        let b = if w > 0u32 { max_bits + 1u32 - w } else { 0u32 };
        bits_arr[i as usize] = b as u8;
        let bi = b as usize;
        ranks[bi] = ranks[bi] + 1u32;
        i += 1u32;
    }
    let total_syms = n + 1u32;
    let last_bits = max_bits + 1u32 - last_weight;
    bits_arr[n as usize] = last_bits as u8;
    let lbi = last_bits as usize;
    ranks[lbi] = ranks[lbi] + 1u32;

    let table_size = 1u32 << max_bits;
    let mut dec_sym: Vec<u8> = Vec::new(); dec_sym.resize(table_size as usize, 0u8);
    let mut dec_bits: Vec<u8> = Vec::new(); dec_bits.resize(table_size as usize, 0u8);
    let mut dec_base: Vec<u32> = Vec::new(); dec_base.resize(table_size as usize, 0u32);

    let mut rank_idx: Vec<u32> = Vec::new();
    rank_idx.resize((max_bits + 1u32) as usize, 0u32);
    rank_idx[max_bits as usize] = 0u32;
    let mut rb: u32 = max_bits;
    while rb > 0u32 {
        let prev = rb - 1u32;
        rank_idx[prev as usize] = rank_idx[rb as usize] + ranks[rb as usize] * (1u32 << (max_bits - rb));
        rb -= 1u32;
    }
    let mut sym_i: u32 = 0u32;
    while sym_i < total_syms {
        let b = bits_arr[sym_i as usize] as u32;
        if b != 0u32 {
            let num_entries = 1u32 << (max_bits - b);
            let base_idx = rank_idx[b as usize];
            rank_idx[b as usize] = base_idx + num_entries;
            let mut e: u32 = 0u32;
            while e < num_entries {
                let idx = base_idx + e;
                if idx < table_size {
                    let di2 = idx as usize;
                    dec_sym[di2] = if sym_i < 256u32 { sym_i as u8 } else { 0u8 };
                    dec_bits[di2] = b as u8;
                    dec_base[di2] = e << b;
                }
                e += 1u32;
            }
        }
        sym_i += 1u32;
    }
    Ok(HuffTab { max_bits, sym: dec_sym, bits: dec_bits, base: dec_base })
}

fn read_huff_table(src: &[u8], huff: &mut HuffTab) -> std::result::Result<u32, i32> {
    if src.len() == 0usize { return Err(-50); }
    let header = src[0] as u32;
    if header < 128u32 {
        let fse_size = header;
        if (src.len() as u32) < 1u32 + fse_size { return Err(-51); }
        let fse_src = &src[1usize..((1u32 + fse_size) as usize)];
        let fr = read_fse_table_fwd(fse_src, 255u32, 6u32)?;
        let fse_t = fr.0;
        let fse_read = fr.1;
        let comp_start = 1u32 + fse_read;
        let comp_end = 1u32 + fse_size;
        if comp_end > src.len() as u32 { return Err(-52); }
        let comp = &src[(comp_start as usize)..(comp_end as usize)];
        let mut br = match rbr_new(comp) { Ok(v) => v, Err(e) => { return Err(e); } };
        let mut skipped: u32 = 0u32;
        loop { let val = rbr_get_bits(&mut br, 1u32); skipped += 1u32; if val == 1u32 || skipped > 8u32 { break; } }
        if skipped > 8u32 { return Err(-56); }
        let mut d1 = fse_new(&mut br, &fse_t)?;
        let mut d2 = fse_new(&mut br, &fse_t)?;
        let mut weights: Vec<u8> = Vec::new();
        weights.resize(256usize, 0u8);
        let mut wlen: u32 = 0u32;
        loop {
            let w = fse_next(&mut d1, &mut br, &fse_t)? as u8;
            if wlen < 256u32 { weights[wlen as usize] = w; wlen += 1u32; }
            if rbr_bits_left(&br) <= -1i32 { let wp = fse_peek(&d2, &fse_t) as u8; if wlen < 256u32 { weights[wlen as usize] = wp; wlen += 1u32; } break; }
            let w2 = fse_next(&mut d2, &mut br, &fse_t)? as u8;
            if wlen < 256u32 { weights[wlen as usize] = w2; wlen += 1u32; }
            if rbr_bits_left(&br) <= -1i32 { let wp2 = fse_peek(&d1, &fse_t) as u8; if wlen < 256u32 { weights[wlen as usize] = wp2; wlen += 1u32; } break; }
            if wlen > 254u32 { break; }
        }
        weights.truncate(wlen as usize);
        let t = build_huff_from_weights(&weights)?;
        *huff = t;
        return Ok(comp_end);
    }
    let mut weights: Vec<u8> = Vec::new();
    weights.resize(256usize, 0u8);
    let mut wi: u32 = 0u32;
    let mut src_i: u32 = 1u32;
    let sl = src.len() as u32;
    while src_i < sl && wi < 256u32 {
        let b = src[src_i as usize] as u32;
        src_i += 1u32;
        let w1 = (b >> 4u32) & 15u32;
        let w2 = b & 15u32;
        if wi < 256u32 { weights[wi as usize] = w1 as u8; wi += 1u32; }
        if wi < 256u32 { weights[wi as usize] = w2 as u8; wi += 1u32; }
    }
    let mut nweights = wi;
    if nweights > 256u32 { nweights = 256u32; }
    let mut max_w: u32 = 0u32;
    let mut k: u32 = 0u32;
    while k < nweights { let w = weights[k as usize] as u32; if w > max_w { max_w = w; } k += 1u32; }
    if max_w == 0u32 { *huff = huff_empty(); return Ok(1u32); }
    let max_bits = max_w;
    let table_size = 1u32 << max_bits;
    let mut dec_sym: Vec<u8> = Vec::new(); dec_sym.resize(table_size as usize, 0u8);
    let mut dec_bits: Vec<u8> = Vec::new(); dec_bits.resize(table_size as usize, 0u8);
    let mut dec_base: Vec<u32> = Vec::new(); dec_base.resize(table_size as usize, 0u32);
    let mut rank_count: Vec<u32> = Vec::new(); rank_count.resize((max_bits + 1u32) as usize, 0u32);
    k = 0u32;
    while k < nweights { let w = weights[k as usize] as u32; if w > 0u32 { rank_count[w as usize] += 1u32; } k += 1u32; }
    let mut next_code: Vec<u32> = Vec::new(); next_code.resize((max_bits + 1u32) as usize, 0u32);
    let mut code: u32 = 0u32;
    let mut rnk: i32 = max_bits as i32;
    while rnk >= 1i32 { code = (code + rank_count[rnk as usize]) >> 1u32; next_code[rnk as usize] = code; rnk -= 1i32; }
    k = 0u32;
    while k < nweights {
        let w = weights[k as usize] as u32;
        if w > 0u32 {
            let c = next_code[w as usize];
            next_code[w as usize] = c + 1u32;
            let nb = max_bits - w;
            let fill = 1u32 << nb;
            let base = c << nb;
            let mut j: u32 = 0u32;
            while j < fill {
                let idx = base + j;
                if (idx as usize) < dec_sym.len() { dec_sym[idx as usize] = k as u8; dec_bits[idx as usize] = nb as u8; dec_base[idx as usize] = base; }
                j += 1u32;
            }
        }
        k += 1u32;
    }
    huff.max_bits = max_bits; huff.sym = dec_sym; huff.bits = dec_bits; huff.base = dec_base;
    let used = 1u32 + ((nweights + 1u32) / 2u32);
    Ok(used)
}
fn huff_stream(src: &[u8], huff: &HuffTab, out: &mut Vec<u8>) -> std::result::Result<(), i32> {
    if src.len() == 0usize { return Ok(()); }
    let mut br = match rbr_new(src) { Ok(v) => v, Err(e) => { return Err(e); } };
    if huff.max_bits == 0u32 { return Err(-62); }
    let mut skipped: u32 = 0u32;
    loop { let val = rbr_get_bits(&mut br, 1u32); skipped += 1u32; if val == 1u32 || skipped > 8u32 { break; } }
    if skipped > 8u32 { return Err(-63); }
    let mut state = rbr_take(&mut br, huff.max_bits)?;
    let limit = -(huff.max_bits as i32);
    loop {
        let bl = rbr_bits_left(&br);
        if bl <= limit { break; }
        let si = state as usize;
        if si >= huff.sym.len() { return Err(-64); }
        let sym = huff.sym[si];
        let ol = out.len(); out.resize(ol + 1usize, sym);
        let nb = huff.bits[si] as u32;
        let new_bits = rbr_take(&mut br, nb)?;
        state = huff.base[si] + new_bits;
    }
    Ok(())
}
fn decode_huff(src: &[u8], regen: u32, four_streams: bool, lit_type: u32, huff: &mut HuffTab) -> std::result::Result<Vec<u8>, i32> {
    let mut used: u32 = 0u32;
    let data: &[u8];
    if lit_type == 2u32 {
        used = read_huff_table(src, huff)?;
        if (used as usize) > src.len() { return Err(-65); }
        data = &src[(used as usize)..];
    } else {
        data = src;
    }
    let mut out: Vec<u8> = Vec::new();
    out = Vec::with_capacity(regen as usize);
    if four_streams {
        if data.len() < 6usize { return Err(-60); }
        let j1 = (data[0] as u32) | ((data[1] as u32) << 8u32);
        let j2 = j1 + ((data[2] as u32) | ((data[3] as u32) << 8u32));
        let j3 = j2 + ((data[4] as u32) | ((data[5] as u32) << 8u32));
        let body = &data[6usize..];
        let bl = body.len() as u32;
        if j3 > bl { return Err(-61); }
        huff_stream(&body[0usize..(j1 as usize)], huff, &mut out)?;
        huff_stream(&body[(j1 as usize)..(j2 as usize)], huff, &mut out)?;
        huff_stream(&body[(j2 as usize)..(j3 as usize)], huff, &mut out)?;
        huff_stream(&body[(j3 as usize)..], huff, &mut out)?;
    } else {
        huff_stream(data, huff, &mut out)?;
    }
    if (out.len() as u32) != regen {
        out.truncate(regen as usize);
        while (out.len() as u32) < regen { let ol = out.len(); out.resize(ol + 1usize, 0u8); }
    }
    Ok(out)
}

fn decode_compressed(data: &[u8], pos: u32, bsize: u32, out: &mut Vec<u8>, rep0: &mut u32, rep1: &mut u32, rep2: &mut u32, huff: &mut HuffTab, ll_prev: &mut FseTab, of_prev: &mut FseTab, ml_prev: &mut FseTab, ll_has: &mut u8, of_has: &mut u8, ml_has: &mut u8) -> std::result::Result<u32, i32> {
    let end = pos + bsize;
    if end > data.len() as u32 { return Err(-3); }
    let mut i = pos;
    let lh = data[i as usize] as u32;
    i += 1u32;
    let lit_type = lh & 3u32;
    let size_fmt = (lh >> 2u32) & 3u32;
    let mut regen: u32 = 0u32;
    let mut comp: u32 = 0u32;
    let mut num_streams: u32 = 1u32;
    if lit_type == 0u32 || lit_type == 1u32 {
        if size_fmt == 0u32 || size_fmt == 2u32 { regen = lh >> 3u32; }
        else if size_fmt == 1u32 { if i >= end { return Err(-10); } let b1 = data[i as usize] as u32; i += 1u32; regen = (lh >> 4u32) | (b1 << 4u32); }
        else { if i + 1u32 >= end { return Err(-10); } let b1 = data[i as usize] as u32; let b2 = data[(i+1u32) as usize] as u32; i += 2u32; regen = (lh >> 4u32) | (b1 << 4u32) | (b2 << 12u32); }
        comp = if lit_type == 0u32 { regen } else { 1u32 };
    } else {
        if size_fmt >= 1u32 { num_streams = 4u32; }
        if size_fmt == 0u32 { if i + 1u32 >= end { return Err(-10); } let b1=data[i as usize] as u32; let b2=data[(i+1u32) as usize] as u32; i+=2u32; regen=(lh>>4u32)|((b1&0x3Fu32)<<4u32); comp=(b1>>6u32)|(b2<<2u32); }
        else if size_fmt == 1u32 { if i + 1u32 >= end { return Err(-10); } let b1=data[i as usize] as u32; let b2=data[(i+1u32) as usize] as u32; i+=2u32; regen=(lh>>4u32)|((b1&0x3Fu32)<<4u32); comp=(b1>>6u32)|(b2<<2u32); }
        else if size_fmt == 2u32 { if i + 2u32 >= end { return Err(-10); } let b1=data[i as usize] as u32; let b2=data[(i+1u32) as usize] as u32; let b3=data[(i+2u32) as usize] as u32; i+=3u32; regen=(lh>>4u32)|(b1<<4u32)|((b2&0x03u32)<<12u32); comp=(b2>>2u32)|(b3<<6u32); }
        else { if i + 3u32 >= end { return Err(-10); } let b1=data[i as usize] as u32; let b2=data[(i+1u32) as usize] as u32; let b3=data[(i+2u32) as usize] as u32; let b4=data[(i+3u32) as usize] as u32; i+=4u32; regen=(lh>>4u32)|(b1<<4u32)|((b2&0x3Fu32)<<12u32); comp=(b2>>6u32)|(b3<<2u32)|(b4<<10u32); }
    }

    let mut lits: Vec<u8> = Vec::new();
    lits = Vec::with_capacity(regen as usize);
    if lit_type == 0u32 {
        if i + regen > end { return Err(-11); }
        let mut j: u32 = 0u32;
        while j < regen { let ol = lits.len(); lits.resize(ol + 1usize, data[(i+j) as usize]); j += 1u32; }
        i += regen;
    } else if lit_type == 1u32 {
        if i + 1u32 > end { return Err(-11); }
        let b = data[i as usize];
        i += 1u32;
        let mut j: u32 = 0u32;
        while j < regen { let ol = lits.len(); lits.resize(ol + 1usize, b); j += 1u32; }
    } else {
        if i + comp > end { return Err(-11); }
        let src_l = &data[(i as usize)..((i+comp) as usize)];
        let dl = decode_huff(src_l, regen, num_streams == 4u32, lit_type, huff)?;
        lits = dl;
        i += comp;
    }

    if i == end {
        let mut j: u32 = 0u32; let n = lits.len() as u32;
        while j < n { let b = lits[j as usize]; let ol = out.len(); out.resize(ol + 1usize, b); j += 1u32; }
        return Ok(end);
    }

    let scb = data[i as usize] as u32; i += 1u32;
    let seq_count = if scb == 0u32 { 0u32 } else if scb < 128u32 { scb } else if scb < 255u32 { if i >= end { return Err(-12); } let b1=data[i as usize] as u32; i+=1u32; ((scb-128u32)<<8u32)|b1 } else { if i+1u32 >= end { return Err(-12); } let b1=data[i as usize] as u32; let b2=data[(i+1u32) as usize] as u32; i+=2u32; b1|(b2<<8u32)|0x7F00u32 };
    if seq_count == 0u32 {
        let mut j: u32 = 0u32; let n = lits.len() as u32;
        while j < n { let b = lits[j as usize]; let ol = out.len(); out.resize(ol + 1usize, b); j += 1u32; }
        return Ok(end);
    }
    let mode = data[i as usize] as u32; i += 1u32;
    let ll_mode = (mode >> 6u32) & 3u32;
    let of_mode = (mode >> 4u32) & 3u32;
    let ml_mode = (mode >> 2u32) & 3u32;
    let seq_src = &data[(i as usize)..(end as usize)];
    exec_sequences(seq_src, seq_count, ll_mode, of_mode, ml_mode, &lits, out, rep0, rep1, rep2, ll_prev, of_prev, ml_prev, ll_has, of_has, ml_has)?;
    Ok(end)
}

fn decode_frame(data: &[u8], mut pos: u32, out: &mut Vec<u8>, rep0: &mut u32, rep1: &mut u32, rep2: &mut u32, huff: &mut HuffTab, ll_prev: &mut FseTab, of_prev: &mut FseTab, ml_prev: &mut FseTab, ll_has: &mut u8, of_has: &mut u8, ml_has: &mut u8) -> std::result::Result<u32, i32> {
    let len = data.len() as u32;
    if pos >= len { return Err(-1); }
    let fhd = data[pos as usize] as u32;
    pos += 1u32;
    let fcs_flag = (fhd >> 6u32) & 3u32;
    let single = (fhd & 0x20u32) != 0u32;
    let checksum = (fhd & 0x04u32) != 0u32;
    let did_flag = fhd & 3u32;
    if !single { if pos >= len { return Err(-1); } pos += 1u32; }
    let mut did_size: u32 = 0u32;
    if did_flag == 0u32 { did_size = 0u32; } else if did_flag == 1u32 { did_size = 1u32; } else if did_flag == 2u32 { did_size = 2u32; } else { did_size = 4u32; }
    if pos + did_size > len { return Err(-1); }
    pos += did_size;
    let mut fcs_size: u32 = 0u32;
    if fcs_flag == 0u32 { fcs_size = 0u32; } else if fcs_flag == 1u32 { fcs_size = 2u32; } else if fcs_flag == 2u32 { fcs_size = 4u32; } else { fcs_size = 8u32; }
    if single && fcs_flag == 0u32 { fcs_size = 1u32; }
    if pos + fcs_size > len { return Err(-1); }
    pos += fcs_size;
    *rep0 = 1u32; *rep1 = 4u32; *rep2 = 8u32;
    *huff = huff_empty();
    *ll_prev = fse_empty(); *of_prev = fse_empty(); *ml_prev = fse_empty();
    *ll_has = 0u8; *of_has = 0u8; *ml_has = 0u8;
    loop {
        if pos + 3u32 > len { return Err(-2); }
        let h0 = data[pos as usize] as u32;
        let h1 = data[(pos+1u32) as usize] as u32;
        let h2 = data[(pos+2u32) as usize] as u32;
        pos += 3u32;
        let last = h0 & 1u32;
        let btype = (h0 >> 1u32) & 3u32;
        let bsize = (h0 >> 3u32) | (h1 << 5u32) | (h2 << 13u32);
        if pos + bsize > len { return Err(-3); }
        if btype == 0u32 {
            let mut j: u32 = 0u32;
            while j < bsize { let b = data[(pos+j) as usize]; let ol = out.len(); out.resize(ol + 1usize, b); j += 1u32; }
            pos += bsize;
        } else if btype == 1u32 {
            if bsize < 1u32 { return Err(-4); }
            let b = data[pos as usize]; pos += 1u32;
            let mut j: u32 = 0u32;
            while j < bsize { let ol = out.len(); out.resize(ol + 1usize, b); j += 1u32; }
        } else if btype == 2u32 {
            let r = decode_compressed(data, pos, bsize, out, rep0, rep1, rep2, huff, ll_prev, of_prev, ml_prev, ll_has, of_has, ml_has);
            match r { Ok(np) => { pos = np; } Err(e) => { return Err(e); } }
        } else { return Err(-5); }
        if last == 1u32 { break; }
    }
    if checksum { if pos + 4u32 > len { return Err(-6); } pos += 4u32; }
    Ok(pos)
}
