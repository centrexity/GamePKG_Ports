pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    pub mips: Vec<u8>,
    pub mip_count: u8,
    pub filter_min: u8,
    pub filter_mag: u8,
    pub lod_lo: i8,
    pub lod_hi: i8,
    pub lod_bias: i16,
    pub max_aniso: u8,
}
impl Clone for Frame {
    fn clone(&self) -> Frame {
        Frame { width: self.width, height: self.height, pixels: self.pixels.clone(),
            mips: self.mips.clone(), mip_count: self.mip_count,
            filter_min: self.filter_min, filter_mag: self.filter_mag,
            lod_lo: self.lod_lo, lod_hi: self.lod_hi, lod_bias: self.lod_bias,
            max_aniso: self.max_aniso }
    }
}

fn rgb5a3_to_rgba(value: u64, out: &mut [u8], at: usize) {
    if (value & 0x8000) != 0 {
        let red = (value >> 10) & 31;
        let green = (value >> 5) & 31;
        let blue = value & 31;
        out[at] = (red << 3 | red >> 2) as u8;
        out[at + 1] = (green << 3 | green >> 2) as u8;
        out[at + 2] = (blue << 3 | blue >> 2) as u8;
        out[at + 3] = 255;
    } else {
        let alpha = (value >> 12) & 7;
        out[at] = (((value >> 8) & 15) * 17) as u8;
        out[at + 1] = (((value >> 4) & 15) * 17) as u8;
        out[at + 2] = ((value & 15) * 17) as u8;
        out[at + 3] = (alpha << 5 | alpha << 2 | alpha >> 1) as u8;
    }
}

fn ia8_to_rgba(value: u64, out: &mut [u8], at: usize) {
    let intensity = ((value >> 8) & 0xff) as u8;
    let alpha = (value & 0xff) as u8;
    out[at] = intensity;
    out[at + 1] = intensity;
    out[at + 2] = intensity;
    out[at + 3] = alpha;
}

fn rgb565_to_rgba(value: u64, out: &mut [u8], at: usize) {
    let red = (value >> 11) & 31;
    let green = (value >> 5) & 63;
    let blue = value & 31;
    out[at] = (red << 3 | red >> 2) as u8;
    out[at + 1] = (green << 2 | green >> 4) as u8;
    out[at + 2] = (blue << 3 | blue >> 2) as u8;
    out[at + 3] = 255;
}

fn gray_to_rgba(intensity: u8, out: &mut [u8], at: usize) {
    out[at] = intensity;
    out[at + 1] = intensity;
    out[at + 2] = intensity;
    out[at + 3] = 255;
}

fn decode_i4(src: &[u8], image_at: usize, frame: &mut Frame) -> std::result::Result<(), i32> {
    let tile_w: usize = 8;
    let tile_h: usize = 8;
    let tiles_x = (frame.width + tile_w - 1) / tile_w;
    let tiles_y = (frame.height + tile_h - 1) / tile_h;
    let needed = tiles_x.saturating_mul(tiles_y).saturating_mul(32);
    if image_at >= src.len() || needed > src.len() - image_at { return Err(-5); }
    let mut cursor = image_at;
    let mut ty: usize = 0;
    while ty < tiles_y {
        let mut tx: usize = 0;
        while tx < tiles_x {
            let mut row: usize = 0;
            while row < tile_h {
                let mut pair: usize = 0;
                while pair < 4 {
                    let packed = src[cursor] as u64;
                    cursor += 1;
                    let mut px = [0u8; 4];
                    let hi = ((packed >> 4) & 15) as u8;
                    gray_to_rgba(hi.saturating_mul(17), &mut px, 0);
                    write_pixel(frame, tx * tile_w + pair * 2, ty * tile_h + row, &px);
                    let lo = (packed & 15) as u8;
                    gray_to_rgba(lo.saturating_mul(17), &mut px, 0);
                    write_pixel(frame, tx * tile_w + pair * 2 + 1, ty * tile_h + row, &px);
                    pair += 1;
                }
                row += 1;
            }
            tx += 1;
        }
        ty += 1;
    }
    Ok(())
}

fn decode_i8(src: &[u8], image_at: usize, frame: &mut Frame) -> std::result::Result<(), i32> {
    let tile_w: usize = 8;
    let tile_h: usize = 4;
    let tiles_x = (frame.width + tile_w - 1) / tile_w;
    let tiles_y = (frame.height + tile_h - 1) / tile_h;
    let needed = tiles_x.saturating_mul(tiles_y).saturating_mul(32);
    if image_at >= src.len() || needed > src.len() - image_at { return Err(-5); }
    let mut cursor = image_at;
    let mut ty: usize = 0;
    while ty < tiles_y {
        let mut tx: usize = 0;
        while tx < tiles_x {
            let mut row: usize = 0;
            while row < tile_h {
                let mut col: usize = 0;
                while col < tile_w {
                    let mut px = [0u8; 4];
                    gray_to_rgba(src[cursor], &mut px, 0);
                    write_pixel(frame, tx * tile_w + col, ty * tile_h + row, &px);
                    cursor += 1;
                    col += 1;
                }
                row += 1;
            }
            tx += 1;
        }
        ty += 1;
    }
    Ok(())
}

fn cmpr_color(c0: u64, c1: u64, selection: u64, transparent: bool) -> [u8; 4] {
    let mut out = [0u8; 4];
    let r0 = (c0 >> 11) & 31;
    let g0 = (c0 >> 5) & 63;
    let b0 = c0 & 31;
    let r1 = (c1 >> 11) & 31;
    let g1 = (c1 >> 5) & 63;
    let b1 = c1 & 31;
    if selection == 0u64 {
        out[0] = r0 as u8;
        out[1] = g0 as u8;
        out[2] = b0 as u8;
        out[3] = 255;
    } else if selection == 1u64 {
        out[0] = r1 as u8;
        out[1] = g1 as u8;
        out[2] = b1 as u8;
        out[3] = 255;
    } else if selection == 2u64 {
        out[0] = (((r0 << 1) + r1) / 3) as u8;
        out[1] = (((g0 << 1) + g1) / 3) as u8;
        out[2] = (((b0 << 1) + b1) / 3) as u8;
        out[3] = 255;
    } else {
        out[0] = ((r0 + (r1 << 1)) / 3) as u8;
        out[1] = ((g0 + (g1 << 1)) / 3) as u8;
        out[2] = ((b0 + (b1 << 1)) / 3) as u8;
        out[3] = if transparent { 0 } else { 255 };
    }
    out[0] = (out[0] << 3 | out[0] >> 2) as u8;
    out[1] = (out[1] << 2 | out[1] >> 4) as u8;
    out[2] = (out[2] << 3 | out[2] >> 2) as u8;
    out
}

fn decode_cmpr(src: &[u8], image_at: usize, frame: &mut Frame) -> std::result::Result<(), i32> {
    let tile_w: usize = 8;
    let tile_h: usize = 8;
    let block_w: usize = 4;
    let block_h: usize = 4;
    let tiles_x = (frame.width + tile_w - 1) / tile_w;
    let tiles_y = (frame.height + tile_h - 1) / tile_h;
    // Four 4x4 S3TC-like blocks per 8x8 GX tile: 4 colour bytes + 4 index
    // bytes each, so 32 bytes per tile.
    let needed = tiles_x.saturating_mul(tiles_y).saturating_mul(32);
    if image_at >= src.len() || needed > src.len() - image_at { return Err(-5); }
    let mut cursor = image_at;
    let mut ty: usize = 0;
    while ty < tiles_y {
        let mut tx: usize = 0;
        while tx < tiles_x {
            let mut quad: usize = 0;
            while quad < 4usize {
                let qx = quad & 1usize;
                let qy = quad >> 1;
                let bx = tx * tile_w + qx * block_w;
                let by = ty * tile_h + qy * block_h;
                if cursor + 7 >= src.len() { return Err(-5); }
                let c0 = crate::bytes::be16(src, cursor) as u64;
                let c1 = crate::bytes::be16(src, cursor + 2) as u64;
                let transparent = c0 <= c1;
                cursor += 4;
                let mut row: usize = 0;
                while row < block_h {
                    let packed = src[cursor] as u64;
                    cursor += 1;
                    let mut col: usize = 0;
                    while col < block_w {
                        let shift = 6u64 - col as u64 * 2u64;
                        let selection = (packed >> shift) & 3u64;
                        let px = cmpr_color(c0, c1, selection, transparent);
                        write_pixel(frame, bx + col, by + row, &px);
                        col += 1;
                    }
                    row += 1;
                }
                quad += 1;
            }
            tx += 1;
        }
        ty += 1;
    }
    Ok(())
}

fn decode_rgba8(src: &[u8], image_at: usize, frame: &mut Frame) -> std::result::Result<(), i32> {
    let tile_w: usize = 4;
    let tile_h: usize = 4;
    let tiles_x = (frame.width + tile_w - 1) / tile_w;
    let tiles_y = (frame.height + tile_h - 1) / tile_h;
    let needed = tiles_x.saturating_mul(tiles_y).saturating_mul(64usize);
    if image_at >= src.len() || needed > src.len() - image_at { return Err(-5); }
    let mut cursor = image_at;
    let mut ty: usize = 0;
    while ty < tiles_y {
        let mut tx: usize = 0;
        while tx < tiles_x {
            let mut row: usize = 0;
            while row < tile_h {
                let ar_at = cursor.saturating_add(row.saturating_mul(8usize));
                let gb_at = cursor.saturating_add(32usize).saturating_add(row.saturating_mul(8usize));
                let mut col: usize = 0;
                while col < tile_w {
                    let a = src[ar_at + col * 2usize];
                    let r = src[ar_at + col * 2usize + 1usize];
                    let g = src[gb_at + col * 2usize];
                    let b = src[gb_at + col * 2usize + 1usize];
                    write_pixel(frame, tx * tile_w + col, ty * tile_h + row, &[r, g, b, a]);
                    col += 1;
                }
                row += 1;
            }
            cursor = cursor.saturating_add(64usize);
            tx += 1;
        }
        ty += 1;
    }
    Ok(())
}
fn decode_ci14x2(src: &[u8], image_at: usize, frame: &mut Frame,
                 palette_fmt: u8, palette_at: usize, palette_count: usize) -> std::result::Result<(), i32> {
    let tile_w: usize = 4;
    let tile_h: usize = 4;
    let tiles_x = (frame.width + tile_w - 1) / tile_w;
    let tiles_y = (frame.height + tile_h - 1) / tile_h;
    let needed = tiles_x.saturating_mul(tiles_y).saturating_mul(32usize);
    if image_at >= src.len() || needed > src.len() - image_at { return Err(-5); }
    if palette_count == 0 || palette_at >= src.len() || palette_count.saturating_mul(2usize) > src.len() - palette_at {
        return Err(-5);
    }
    let mut cursor = image_at;
    let mut ty: usize = 0;
    while ty < tiles_y {
        let mut tx: usize = 0;
        while tx < tiles_x {
            let mut row: usize = 0;
            while row < tile_h {
                let mut col: usize = 0;
                while col < tile_w {
                    if cursor + 1 >= src.len() { return Err(-5); }
                    let value = crate::bytes::be16(src, cursor) as usize;
                    cursor += 2;
                    let index = value & 0x3fffusize;
                    if index < palette_count {
                        let px = palette_lookup(src, palette_at, palette_fmt, index);
                        write_pixel(frame, tx * tile_w + col, ty * tile_h + row, &px);
                    }
                    col += 1;
                }
                row += 1;
            }
            tx += 1;
        }
        ty += 1;
    }
    Ok(())
}
fn ia4_to_rgba(value: u8, out: &mut [u8; 4], at: usize) {
    let intensity = (value >> 1) & 7u8;
    let alpha = (value & 1u8) * 255u8;
    // GX expands the 3-bit IA4 intensity by bit replication, not by truncating
    // intensity * 255 / 7; the two differ for several source values.
    let gray = intensity << 5 | intensity << 2 | intensity >> 1;
    out[at] = gray;
    out[at + 1] = gray;
    out[at + 2] = gray;
    out[at + 3] = alpha;
}

fn decode_ia4(src: &[u8], image_at: usize, frame: &mut Frame) -> std::result::Result<(), i32> {
    let tile_w: usize = 8;
    let tile_h: usize = 4;
    let tiles_x = (frame.width + tile_w - 1) / tile_w;
    let tiles_y = (frame.height + tile_h - 1) / tile_h;
    let needed = tiles_x.saturating_mul(tiles_y).saturating_mul(16);
    if image_at >= src.len() || needed > src.len() - image_at { return Err(-5); }
    let mut cursor = image_at;
    let mut ty: usize = 0;
    while ty < tiles_y {
        let mut tx: usize = 0;
        while tx < tiles_x {
            let mut row: usize = 0;
            while row < tile_h {
                let mut pair: usize = 0;
                while pair < 4 {
                    let packed = src[cursor];
                    cursor += 1;
                    let mut px = [0u8; 4];
                    ia4_to_rgba(packed >> 4, &mut px, 0);
                    write_pixel(frame, tx * tile_w + pair * 2, ty * tile_h + row, &px);
                    ia4_to_rgba(packed & 0x0f, &mut px, 0);
                    write_pixel(frame, tx * tile_w + pair * 2 + 1, ty * tile_h + row, &px);
                    pair += 1;
                }
                row += 1;
            }
            tx += 1;
        }
        ty += 1;
    }
    Ok(())
}

fn decode_ia8(src: &[u8], image_at: usize, frame: &mut Frame) -> std::result::Result<(), i32> {
    let tile_w: usize = 4;
    let tile_h: usize = 4;
    let tiles_x = (frame.width + tile_w - 1) / tile_w;
    let tiles_y = (frame.height + tile_h - 1) / tile_h;
    let needed = tiles_x.saturating_mul(tiles_y).saturating_mul(32);
    if image_at >= src.len() || needed > src.len() - image_at { return Err(-5); }
    let mut cursor = image_at;
    let mut ty: usize = 0;
    while ty < tiles_y {
        let mut tx: usize = 0;
        while tx < tiles_x {
            let mut row: usize = 0;
            while row < tile_h {
                let mut col: usize = 0;
                while col < tile_w {
                    if cursor + 1 >= src.len() { return Err(-5); }
                    let value = crate::bytes::be16(src, cursor) as u64;
                    cursor += 2;
                    let mut px = [0u8; 4];
                    ia8_to_rgba(value, &mut px, 0);
                    write_pixel(frame, tx * tile_w + col, ty * tile_h + row, &px);
                    col += 1;
                }
                row += 1;
            }
            tx += 1;
        }
        ty += 1;
    }
    Ok(())
}

fn write_pixel(frame: &mut Frame, x: usize, y: usize, rgba: &[u8; 4]) {
    if x >= frame.width || y >= frame.height {
        return;
    }
    let at = (y * frame.width + x) * 4;
    frame.pixels[at] = rgba[0];
    frame.pixels[at + 1] = rgba[1];
    frame.pixels[at + 2] = rgba[2];
    frame.pixels[at + 3] = rgba[3];
}

fn palette_lookup(src: &[u8], palette_at: usize, palette_fmt: u8, index: usize) -> [u8; 4] {
    let mut out = [0u8; 4];
    let entry_at = palette_at + index * 2;
    if entry_at + 1 >= src.len() {
        return out;
    }
    let value = crate::bytes::be16(src, entry_at);
    if palette_fmt == 0u8 {
        ia8_to_rgba(value, &mut out, 0);
    } else if palette_fmt == 1u8 {
        rgb565_to_rgba(value, &mut out, 0);
    } else {
        rgb5a3_to_rgba(value, &mut out, 0);
    }
    out
}

fn tile_layout(fmt: u8) -> Option<(usize, usize, usize)> {
    if fmt == 0u8 || fmt == 8u8 || fmt == 14u8 { return Some((8usize, 8usize, 32usize)); }
    if fmt == 1u8 || fmt == 2u8 || fmt == 9u8 { return Some((8usize, 4usize, 32usize)); }
    if fmt == 3u8 || fmt == 4u8 || fmt == 5u8 || fmt == 10u8 { return Some((4usize, 4usize, 32usize)); }
    if fmt == 6u8 { return Some((4usize, 4usize, 64usize)); }
    None
}
fn level_bytes(width: usize, height: usize, tile: (usize, usize, usize)) -> usize {
    let tiles_x = (width.saturating_add(tile.0).saturating_sub(1usize)) / tile.0;
    let tiles_y = (height.saturating_add(tile.1).saturating_sub(1usize)) / tile.1;
    tiles_x.saturating_mul(tiles_y).saturating_mul(tile.2)
}
fn decode_level(src: &[u8], image_at: usize, frame: &mut Frame) -> std::result::Result<(), i32> {
    if src.len() < 0x20 || image_at >= src.len() { return Err(-5); }
    let fmt = src[0];
    let palette_fmt = src[9];
    let palette_count = crate::bytes::be16(src, 10) as usize;
    let palette_at = crate::bytes::be32(src, 12) as usize;
    if fmt == 0u8 {
        match decode_i4(src, image_at, frame) { Ok(()) => return Ok(()), Err(code) => return Err(code) }
    }
    if fmt == 1u8 {
        match decode_i8(src, image_at, frame) { Ok(()) => return Ok(()), Err(code) => return Err(code) }
    }
    if fmt == 2u8 {
        match decode_ia4(src, image_at, frame) { Ok(()) => return Ok(()), Err(code) => return Err(code) }
    }
    if fmt == 3u8 {
        match decode_ia8(src, image_at, frame) { Ok(()) => return Ok(()), Err(code) => return Err(code) }
    }
    if fmt == 14u8 {
        match decode_cmpr(src, image_at, frame) { Ok(()) => return Ok(()), Err(code) => return Err(code) }
    }
    if fmt == 6u8 {
        match decode_rgba8(src, image_at, frame) { Ok(()) => return Ok(()), Err(code) => return Err(code) }
    }
    if fmt == 10u8 {
        match decode_ci14x2(src, image_at, frame, palette_fmt, palette_at, palette_count) {
            Ok(()) => return Ok(()), Err(code) => return Err(code),
        }
    }
    if fmt == 9 || fmt == 8 {
        if palette_count == 0 || palette_at >= src.len() || palette_count * 2 > src.len() - palette_at {
            return Err(-5);
        }
        if fmt == 9 {
            let tile_w = 8usize;
            let tile_h = 4usize;
            let tiles_x = (frame.width + tile_w - 1) / tile_w;
            let tiles_y = (frame.height + tile_h - 1) / tile_h;
            let needed = tiles_x * tiles_y * tile_w * tile_h;
            if needed > src.len() - image_at { return Err(-5); }
            let mut cursor = image_at;
            let mut ty = 0usize;
            while ty < tiles_y {
                let mut tx = 0usize;
                while tx < tiles_x {
                    let mut row = 0usize;
                    while row < tile_h {
                        let mut col = 0usize;
                        while col < tile_w {
                            let index = src[cursor] as usize;
                            cursor += 1;
                            let x = tx * tile_w + col;
                            let y = ty * tile_h + row;
                            if index < palette_count {
                                let px = palette_lookup(src, palette_at, palette_fmt, index);
                                write_pixel(frame, x, y, &px);
                            }
                            col += 1;
                        }
                        row += 1;
                    }
                    tx += 1;
                }
                ty += 1;
            }
        } else {
            let tile_w = 8usize;
            let tile_h = 8usize;
            let tiles_x = (frame.width + tile_w - 1) / tile_w;
            let tiles_y = (frame.height + tile_h - 1) / tile_h;
            let needed = tiles_x * tiles_y * tile_w * tile_h / 2;
            if needed > src.len() - image_at { return Err(-5); }
            let mut cursor = image_at;
            let mut ty = 0usize;
            while ty < tiles_y {
                let mut tx = 0usize;
                while tx < tiles_x {
                    let mut row = 0usize;
                    while row < tile_h {
                        let mut col = 0usize;
                        while col < tile_w {
                            let packed = src[cursor] as usize;
                            cursor += 1;
                            let hi = packed >> 4;
                            let lo = packed & 0x0f;
                            let x0 = tx * tile_w + col;
                            let y = ty * tile_h + row;
                            if hi < palette_count {
                                let px = palette_lookup(src, palette_at, palette_fmt, hi);
                                write_pixel(frame, x0, y, &px);
                            }
                            let x1 = tx * tile_w + col + 1;
                            if lo < palette_count {
                                let px = palette_lookup(src, palette_at, palette_fmt, lo);
                                write_pixel(frame, x1, y, &px);
                            }
                            col += 2;
                        }
                        row += 1;
                    }
                    tx += 1;
                }
                ty += 1;
            }
        }
        return Ok(());
    }
    if fmt == 5 {
        let tile_w = 4usize;
        let tile_h = 4usize;
        let tiles_x = (frame.width + tile_w - 1) / tile_w;
        let tiles_y = (frame.height + tile_h - 1) / tile_h;
        let needed = tiles_x * tiles_y * tile_w * tile_h * 2;
        if needed > src.len() - image_at { return Err(-5); }
        let mut cursor = image_at;
        let mut ty = 0usize;
        while ty < tiles_y {
            let mut tx = 0usize;
            while tx < tiles_x {
                let mut row = 0usize;
                while row < tile_h {
                    let mut col = 0usize;
                    while col < tile_w {
                        if cursor + 1 >= src.len() { return Err(-5); }
                        let value = crate::bytes::be16(src, cursor);
                        cursor += 2;
                        let x = tx * tile_w + col;
                        let y = ty * tile_h + row;
                        let mut px = [0u8; 4];
                        rgb5a3_to_rgba(value, &mut px, 0);
                        write_pixel(frame, x, y, &px);
                        col += 1;
                    }
                    row += 1;
                }
                tx += 1;
            }
            ty += 1;
        }
        return Ok(());
    }
    if fmt == 4 {
        let tile_w = 4usize;
        let tile_h = 4usize;
        let tiles_x = (frame.width + tile_w - 1) / tile_w;
        let tiles_y = (frame.height + tile_h - 1) / tile_h;
        let needed = tiles_x * tiles_y * tile_w * tile_h * 2;
        if needed > src.len() - image_at { return Err(-5); }
        let mut cursor = image_at;
        let mut ty = 0usize;
        while ty < tiles_y {
            let mut tx = 0usize;
            while tx < tiles_x {
                let mut row = 0usize;
                while row < tile_h {
                    let mut col = 0usize;
                    while col < tile_w {
                        if cursor + 1 >= src.len() { return Err(-5); }
                        let value = crate::bytes::be16(src, cursor);
                        cursor += 2;
                        let r = ((value >> 11) & 0x1f) as u8;
                        let g = ((value >> 5) & 0x3f) as u8;
                        let b = (value & 0x1f) as u8;
                        let px = [
                            (r << 3 | r >> 2),
                            (g << 2 | g >> 4),
                            (b << 3 | b >> 2),
                            255u8,
                        ];
                        let x = tx * tile_w + col;
                        let y = ty * tile_h + row;
                        write_pixel(frame, x, y, &px);
                        col += 1;
                    }
                    row += 1;
                }
                tx += 1;
            }
            ty += 1;
        }
        return Ok(());
    }
    Err(-5)
}
pub fn decode(src: &[u8]) -> std::result::Result<Frame, i32> {
    if src.len() < 0x20 { return Err(-5); }
    let fmt = src[0];
    let width = crate::bytes::be16(src, 2) as usize;
    let height = crate::bytes::be16(src, 4) as usize;
    let image_at = crate::bytes::be32(src, 0x1c) as usize;
    let filter_min = src[0x14];
    let filter_mag = src[0x15];
    let lod_lo = src[0x16] as i8;
    let lod_hi = src[0x17] as i8;
    let lod_bias = crate::bytes::be16(src, 0x1a) as i16;
    let max_aniso = src[0x13];
    if width == 0 || height == 0 || width > 1024 || height > 1024 { return Err(-5); }
    if width.saturating_mul(height) > 0x100000usize { return Err(-5); }
    if image_at >= src.len() { return Err(-5); }
    let mut frame = Frame {
        width,
        height,
        pixels: {
            let mut p = Vec::with_capacity(width * height * 4);
            p.resize(width * height * 4, 0u8);
            p
        },
        mips: Vec::new(),
        mip_count: 1u8,
        filter_min,
        filter_mag,
        lod_lo,
        lod_hi,
        lod_bias,
        max_aniso,
    };
    decode_level(src, image_at, &mut frame)?;
    let mip_enabled = src[0x10] != 0u8;
    let mip_count = src[0x18] as usize;
    if !mip_enabled || mip_count <= 1usize { return Ok(frame); }
    let tile = match tile_layout(fmt) { Some(value) => value, None => return Ok(frame) };
    let mut offset = image_at;
    let mut mip_width = width;
    let mut level_height = height;
    let mut level = 1usize;
    while level < mip_count && level < 16usize {
        if mip_width == 1usize && level_height == 1usize { break; }
        offset = offset.saturating_add(level_bytes(mip_width, level_height, tile));
        if offset >= src.len() { break; }
        mip_width = if mip_width > 1usize { mip_width >> 1 } else { 1usize };
        level_height = if level_height > 1usize { level_height >> 1 } else { 1usize };
        let needed = mip_width.saturating_mul(level_height).saturating_mul(4usize);
        if needed == 0usize || needed > 0x400000usize { break; }
        let mut sub = Frame {
            width: mip_width, height: level_height,
            pixels: { let mut p = Vec::with_capacity(needed); p.resize(needed, 0u8); p },
            mips: Vec::new(),
            mip_count: 1u8,
            filter_min: 0u8, filter_mag: 0u8,
            lod_lo: 0i8, lod_hi: 0i8, lod_bias: 0i16, max_aniso: 0u8,
        };
        if decode_level(src, offset, &mut sub).is_err() { break; }
        let mip_at = frame.mips.len();
        frame.mips.resize(mip_at.saturating_add(needed), 0u8);
        frame.mips[mip_at..mip_at.saturating_add(needed)].copy_from_slice(&sub.pixels[0usize..needed]);
        frame.mip_count = frame.mip_count.saturating_add(1u8);
        level += 1usize;
    }
    Ok(frame)
}
