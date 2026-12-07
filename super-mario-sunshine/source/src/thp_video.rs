// Portable THP/JPEG video path: baseline entropy decoding, Huffman tables,
// dequantization, floating-point IDCT, retail GQR6 u8 sample stores, GX I8 tiled
// layout, and linear output.

const THP_ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27,
    20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

const THP_AAN_SCALE: [f64; 8] = [
    1.0,
    1.387039845,
    1.306562965,
    1.175875602,
    1.0,
    0.785694958,
    0.541196100,
    0.275899379,
];

struct ThpBitReader {
    data: Vec<u8>,
    byte_at: usize,
    bit_at: u32,
}

impl ThpBitReader {
    fn thp_new(thp_input: &[u8]) -> ThpBitReader {
        let thp_copy = thp_input.to_vec();
        ThpBitReader {
            data: thp_copy,
            byte_at: 0,
            bit_at: 0,
        }
    }

    fn thp_bit(&mut self) -> std::result::Result<u32, i32> {
        if self.byte_at >= self.data.len() {
            return Err(-8);
        }
        let thp_value = ((self.data[self.byte_at] >> (7 - self.bit_at)) & 1) as u32;
        self.bit_at += 1;
        if self.bit_at == 8 {
            self.bit_at = 0;
            self.byte_at += 1;
        }
        Ok(thp_value)
    }

    fn thp_bits(&mut self, thp_count: u32) -> std::result::Result<i32, i32> {
        let mut thp_value = 0i32;
        let mut thp_i = 0;
        while thp_i < thp_count {
            thp_value = (thp_value << 1) | (self.thp_bit()? as i32);
            thp_i += 1;
        }
        Ok(thp_value)
    }

    fn thp_align(&mut self) {
        if self.bit_at != 0 {
            self.bit_at = 0;
            self.byte_at += 1;
        }
    }

    fn thp_peek16(&self) -> i32 {
        if self.byte_at + 1 >= self.data.len() {
            return -1;
        }
        ((self.data[self.byte_at] as i32) << 8) | (self.data[self.byte_at + 1] as i32)
    }

    fn thp_skip_bytes(&mut self, thp_count: usize) {
        self.byte_at += thp_count;
        self.bit_at = 0;
    }
}

struct ThpHuffman {
    max_code: [i32; 17],
    val_ptr: [i32; 17],
    vij: Vec<u8>,
}

impl ThpHuffman {
    fn thp_new() -> ThpHuffman {
        ThpHuffman {
            max_code: [-1; 17],
            val_ptr: [-1; 17],
            vij: Vec::new(),
        }
    }

    fn thp_add(&mut self, thp_count_tab: &[u8], thp_values: &[u8]) -> std::result::Result<(), i32> {
        if thp_values.len() > 256 {
            return Err(-7);
        }
        self.vij = Vec::with_capacity(thp_values.len());
        self.vij.resize(thp_values.len(), 0u8);
        let mut thp_i = 0;
        while thp_i < thp_values.len() {
            self.vij[thp_i] = thp_values[thp_i];
            thp_i += 1;
        }
        let mut thp_size_tab = [0u8; 257];
        let mut thp_p = 0usize;
        let mut thp_length = 1usize;
        while thp_length <= 16 {
            let mut thp_n = thp_count_tab[thp_length - 1] as usize;
            while thp_n > 0 {
                if thp_p >= 256 {
                    return Err(-7);
                }
                thp_size_tab[thp_p] = thp_length as u8;
                thp_p += 1;
                thp_n -= 1;
            }
            thp_length += 1;
        }
        let mut thp_code_tab = [0u16; 257];
        let mut thp_q = 0usize;
        let mut thp_code = 0u16;
        let mut thp_si = thp_size_tab[0];
        while thp_size_tab[thp_q] != 0 {
            while thp_size_tab[thp_q] == thp_si {
                if thp_q >= 256 {
                    return Err(-7);
                }
                thp_code_tab[thp_q] = thp_code;
                thp_q += 1;
                thp_code += 1;
            }
            thp_code <<= 1;
            thp_si += 1;
        }
        thp_p = 0;
        thp_length = 1;
        while thp_length <= 16 {
            if thp_count_tab[thp_length - 1] != 0 {
                if thp_p >= thp_code_tab.len() {
                    return Err(-7);
                }
                self.val_ptr[thp_length] = (thp_p as i32) - (thp_code_tab[thp_p] as i32);
                thp_p += thp_count_tab[thp_length - 1] as usize;
                if thp_p == 0 {
                    return Err(-7);
                }
                self.max_code[thp_length] = thp_code_tab[thp_p - 1] as i32;
            } else {
                self.max_code[thp_length] = -1;
                self.val_ptr[thp_length] = -1;
            }
            thp_length += 1;
        }
        Ok(())
    }

    fn thp_read(&self, thp_reader: &mut ThpBitReader) -> std::result::Result<u8, i32> {
        let mut thp_code = 0i32;
        let mut thp_length = 1usize;
        while thp_length <= 16 {
            thp_code = (thp_code << 1) | (thp_reader.thp_bit()? as i32);
            if thp_code <= self.max_code[thp_length] {
                let thp_at = thp_code + self.val_ptr[thp_length];
                if thp_at < 0 || thp_at as usize >= self.vij.len() {
                    return Err(-9);
                }
                return Ok(self.vij[thp_at as usize]);
            }
            thp_length += 1;
        }
        Err(-8)
    }
}

struct ThpJpegComponent {
    quant: usize,
    dc: usize,
    ac: usize,
}

pub struct ThpJpeg {
    width: usize,
    height: usize,
    quant: [[f32; 64]; 3],
    dc: [ThpHuffman; 4],
    ac: [ThpHuffman; 4],
    comps: [ThpJpegComponent; 3],
    restart_interval: usize,
}

fn thp_be16(thp_data: &[u8], thp_at: usize) -> std::result::Result<usize, i32> {
    if thp_at > thp_data.len() || thp_data.len() - thp_at < 2 {
        return Err(-2);
    }
    Ok(((thp_data[thp_at] as usize) << 8) | (thp_data[thp_at + 1] as usize))
}

pub fn thp_jpeg_header(thp_data: &[u8]) -> std::result::Result<(ThpJpeg, usize), i32> {
    if thp_data.len() < 4 || thp_data[0] != 0xff || thp_data[1] != 0xd8 {
        return Err(-1);
    }
    let mut thp_jpeg = ThpJpeg {
        width: 0,
        height: 0,
        quant: [[0.0; 64]; 3],
        dc: [
            ThpHuffman::thp_new(),
            ThpHuffman::thp_new(),
            ThpHuffman::thp_new(),
            ThpHuffman::thp_new(),
        ],
        ac: [
            ThpHuffman::thp_new(),
            ThpHuffman::thp_new(),
            ThpHuffman::thp_new(),
            ThpHuffman::thp_new(),
        ],
        comps: [
            ThpJpegComponent {
                quant: 0,
                dc: 0,
                ac: 0,
            },
            ThpJpegComponent {
                quant: 0,
                dc: 0,
                ac: 0,
            },
            ThpJpegComponent {
                quant: 0,
                dc: 0,
                ac: 0,
            },
        ],
        restart_interval: 0,
    };
    let mut thp_at = 2usize;
    let mut thp_saw_sof = false;
    let mut thp_entropy_at = 0usize;
    while thp_at + 1 < thp_data.len() {
        if thp_data[thp_at] != 0xff {
            return Err(-2);
        }
        while thp_at < thp_data.len() && thp_data[thp_at] == 0xff {
            thp_at += 1;
        }
        if thp_at >= thp_data.len() {
            return Err(-2);
        }
        let thp_marker = thp_data[thp_at];
        thp_at += 1;
        if thp_marker == 0xd9 {
            break;
        }
        if thp_marker == 0x01 || (thp_marker >= 0xd0 && thp_marker <= 0xd7) {
            continue;
        }
        let thp_length = thp_be16(thp_data, thp_at)?;
        if thp_length < 2 || thp_at + thp_length > thp_data.len() {
            return Err(-2);
        }
        let thp_segment_start = thp_at + 2;
        let thp_segment_end = thp_at + thp_length;
        if thp_marker == 0xdb {
            let mut thp_p = thp_segment_start;
            while thp_p + 65 <= thp_segment_end {
                let thp_id = (thp_data[thp_p] as usize) & 15;
                if thp_id >= 3 {
                    return Err(-3);
                }
                thp_p += 1;
                let mut thp_raw = [0u8; 64];
                let mut thp_k = 0;
                while thp_k < 64 {
                    thp_raw[THP_ZIGZAG[thp_k]] = thp_data[thp_p + thp_k];
                    thp_k += 1;
                }
                let mut thp_row = 0;
                while thp_row < 8 {
                    let mut thp_col = 0;
                    while thp_col < 8 {
                        let thp_index = thp_row * 8 + thp_col;
                        thp_jpeg.quant[thp_id][thp_index] =
                            (thp_raw[thp_index] as f64 * THP_AAN_SCALE[thp_row]
                                * THP_AAN_SCALE[thp_col]) as f32;
                        thp_col += 1;
                    }
                    thp_row += 1;
                }
                thp_p += 64;
            }
        } else if thp_marker == 0xc0 {
            if thp_segment_end < thp_segment_start + 6 || thp_data[thp_segment_start] != 8 {
                return Err(-4);
            }
            thp_jpeg.height = thp_be16(thp_data, thp_segment_start + 1)?;
            thp_jpeg.width = thp_be16(thp_data, thp_segment_start + 3)?;
            let thp_component_total = thp_data[thp_segment_start + 5] as usize;
            if thp_component_total != 3 || thp_segment_end < thp_segment_start + 14 {
                return Err(-4);
            }
            let mut thp_i = 0;
            while thp_i < 3 {
                let thp_offset = thp_segment_start + 6 + thp_i * 3;
                let thp_hv = thp_data[thp_offset + 1];
                thp_jpeg.comps[thp_i] = ThpJpegComponent {
                    quant: (thp_data[thp_offset + 2] as usize) & 15,
                    dc: 0,
                    ac: 0,
                };
                if thp_i == 0 && thp_hv != 0x22 {
                    return Err(-4);
                }
                if thp_i > 0 && thp_hv != 0x11 {
                    return Err(-4);
                }
                thp_i += 1;
            }
            thp_saw_sof = true;
        } else if thp_marker == 0xc4 {
            let mut thp_p = thp_segment_start;
            while thp_p < thp_segment_end {
                if thp_p + 17 > thp_segment_end {
                    return Err(-5);
                }
                let thp_spec = thp_data[thp_p];
                let thp_class = (thp_spec >> 4) as usize;
                let thp_id = (thp_spec & 15) as usize;
                if thp_class > 1 || thp_id >= 4 {
                    return Err(-5);
                }
                let mut thp_counts = [0u8; 16];
                let mut thp_i = 0;
                while thp_i < 16 {
                    thp_counts[thp_i] = thp_data[thp_p + 1 + thp_i];
                    thp_i += 1;
                }
                let mut thp_total = 0usize;
                thp_i = 0;
                while thp_i < 16 {
                    thp_total += thp_counts[thp_i] as usize;
                    thp_i += 1;
                }
                if thp_p + 17 + thp_total > thp_segment_end {
                    return Err(-5);
                }
                let thp_table = (thp_id << 1) + thp_class;
                let thp_values: &[u8] = &thp_data[thp_p + 17..thp_p + 17 + thp_total];
                if thp_class == 0 {
                    thp_jpeg.dc[thp_table].thp_add(&thp_counts, thp_values)?;
                } else {
                    thp_jpeg.ac[thp_table].thp_add(&thp_counts, thp_values)?;
                }
                thp_p += 17 + thp_total;
            }
        } else if thp_marker == 0xdd {
            if thp_segment_start + 2 <= thp_segment_end {
                thp_jpeg.restart_interval = thp_be16(thp_data, thp_segment_start)?;
            }
        } else if thp_marker == 0xda {
            let thp_component_total = thp_data[thp_segment_start] as usize;
            if thp_segment_start + 1 + thp_component_total * 2 + 3 > thp_segment_end {
                return Err(-6);
            }
            let mut thp_i = 0;
            while thp_i < thp_component_total {
                let thp_id = thp_data[thp_segment_start + 1 + thp_i * 2];
                let thp_tables = thp_data[thp_segment_start + 2 + thp_i * 2];
                let mut thp_component = 0;
                let mut thp_found = false;
                while thp_component < 3 {
                    let thp_expected = if thp_component == 0 {
                        1
                    } else if thp_component == 1 {
                        2
                    } else {
                        3
                    };
                    if thp_id == thp_expected {
                        thp_jpeg.comps[thp_component].dc = (thp_tables >> 4) as usize;
                        thp_jpeg.comps[thp_component].ac = (thp_tables & 15) as usize;
                        thp_found = true;
                        break;
                    }
                    thp_component += 1;
                }
                if !thp_found {
                    return Err(-6);
                }
                thp_i += 1;
            }
            thp_entropy_at = thp_segment_end;
            break;
        }
        thp_at = thp_segment_end;
    }
    if !thp_saw_sof || thp_entropy_at == 0 || thp_jpeg.width == 0 || thp_jpeg.height == 0 {
        return Err(-7);
    }
    Ok((thp_jpeg, thp_entropy_at))
}

fn thp_sign_extend(thp_value: i32, thp_count: u32) -> i32 {
    if thp_count == 0 {
        return 0;
    }
    if thp_value < (1 << (thp_count - 1)) {
        thp_value - ((1 << thp_count) - 1)
    } else {
        thp_value
    }
}

fn thp_jpeg_block(
    thp_jpeg: &ThpJpeg,
    thp_reader: &mut ThpBitReader,
    thp_component: usize,
    thp_predictors: &mut [i16; 3],
) -> std::result::Result<[i16; 64], i32> {
    let thp_info = &thp_jpeg.comps[thp_component];
    let mut thp_block = [0i16; 64];
    let thp_size = thp_jpeg.dc[thp_info.dc * 2].thp_read(thp_reader)? as u32;
    if thp_size != 0 {
        let thp_bits_value = thp_reader.thp_bits(thp_size)?;
        let thp_diff = thp_sign_extend(thp_bits_value, thp_size) as i16;
        thp_predictors[thp_component] = thp_predictors[thp_component].wrapping_add(thp_diff);
    }
    thp_block[0] = thp_predictors[thp_component];
    let mut thp_k = 1usize;
    while thp_k < 64 {
        let thp_rs = thp_jpeg.ac[thp_info.ac * 2 + 1].thp_read(thp_reader)? as usize;
        let thp_run = thp_rs >> 4;
        let thp_size = thp_rs & 15;
        if thp_size != 0 {
            thp_k += thp_run;
            let thp_bits_value = thp_reader.thp_bits(thp_size as u32)?;
            let thp_value = thp_sign_extend(thp_bits_value, thp_size as u32) as i16;
            let thp_index = if thp_k < 64 { THP_ZIGZAG[thp_k] } else { 63 };
            thp_block[thp_index] = thp_value;
        } else {
            if thp_run != 15 {
                break;
            }
            thp_k += 15;
        }
        thp_k += 1;
    }
    Ok(thp_block)
}

fn thp_jpeg_mcu(
    thp_jpeg: &ThpJpeg,
    thp_reader: &mut ThpBitReader,
    thp_predictors: &mut [i16; 3],
) -> std::result::Result<[[i16; 64]; 6], i32> {
    let thp_b0 = thp_jpeg_block(thp_jpeg, thp_reader, 0, thp_predictors)?;
    let thp_b1 = thp_jpeg_block(thp_jpeg, thp_reader, 0, thp_predictors)?;
    let thp_b2 = thp_jpeg_block(thp_jpeg, thp_reader, 0, thp_predictors)?;
    let thp_b3 = thp_jpeg_block(thp_jpeg, thp_reader, 0, thp_predictors)?;
    let thp_cb = thp_jpeg_block(thp_jpeg, thp_reader, 1, thp_predictors)?;
    let thp_cr = thp_jpeg_block(thp_jpeg, thp_reader, 2, thp_predictors)?;
    Ok([thp_b0, thp_b1, thp_b2, thp_b3, thp_cb, thp_cr])
}

// Retail THPDec.c:407-430 sets GQR6 to 0x3D043D04: ST_TYPE=4 (u8) and
// ST_SCALE=0x3D (-3). THPDec.c:541-551,719-804 adds bias 1024.0F to the f32 row
// IDCT sums before the psq_st stores at :777-801, so each sample is
// saturate_u8(trunc((row_sum + 1024.0F) * 0.125)). The bias must be added in
// f32 before the power-of-two scale; adding 128.0 after scaling can round
// differently. The Gekko quantization store rounds toward zero, not half-even.
// Retained differences: this scalar IDCT does not reproduce retail's paired-
// single fused ps_madd/ps_nmsub arithmetic or its three specialized MCU row
// decoders, so small f32 intermediate differences can remain before the store.
// GX/TEV filtering and presentation remain host-blocked and are not claimed
// exact here.
fn thp_quantize_gqr6_u8(thp_biased: f32) -> u8 {
    let thp_scaled = thp_biased * 0.125f32;
    if thp_biased.is_nan() || thp_biased >= 2040.0f32 {
        255u8
    } else if thp_scaled <= 0.0f32 {
        0u8
    } else {
        thp_scaled.trunc() as u8
    }
}

fn thp_idct_store(
    thp_coeff: &[i16; 64],
    thp_quant: &[f32; 64],
    thp_x_pos: usize,
    thp_y_tile: usize,
    thp_plane: &mut [u8],
    thp_base: usize,
    thp_width: usize,
) {
    let mut thp_ws = [0f32; 64];
    let mut thp_col = 0usize;
    while thp_col < 8 {
        if thp_coeff[thp_col + 8] == 0
            && thp_coeff[thp_col + 16] == 0
            && thp_coeff[thp_col + 24] == 0
            && thp_coeff[thp_col + 32] == 0
            && thp_coeff[thp_col + 40] == 0
            && thp_coeff[thp_col + 48] == 0
            && thp_coeff[thp_col + 56] == 0
        {
            let thp_dc = thp_coeff[thp_col] as f32 * thp_quant[thp_col];
            let mut thp_row = 0;
            while thp_row < 8 {
                thp_ws[thp_row * 8 + thp_col] = thp_dc;
                thp_row += 1;
            }
            thp_col += 1;
            continue;
        }
        let thp_t0 = thp_coeff[thp_col] as f32 * thp_quant[thp_col];
        let thp_t1 = thp_coeff[thp_col + 16] as f32 * thp_quant[thp_col + 16];
        let thp_t2 = thp_coeff[thp_col + 32] as f32 * thp_quant[thp_col + 32];
        let thp_t3 = thp_coeff[thp_col + 48] as f32 * thp_quant[thp_col + 48];
        let thp_t10 = thp_t0 + thp_t2;
        let thp_t11 = thp_t0 - thp_t2;
        let thp_t13 = thp_t1 + thp_t3;
        let thp_t12 = (thp_t1 - thp_t3) * 1.414213562f32 - thp_t13;
        let thp_a0 = thp_t10 + thp_t13;
        let thp_a3 = thp_t10 - thp_t13;
        let thp_a1 = thp_t11 + thp_t12;
        let thp_a2 = thp_t11 - thp_t12;
        let thp_t4 = thp_coeff[thp_col + 8] as f32 * thp_quant[thp_col + 8];
        let thp_t5 = thp_coeff[thp_col + 24] as f32 * thp_quant[thp_col + 24];
        let thp_t6 = thp_coeff[thp_col + 40] as f32 * thp_quant[thp_col + 40];
        let thp_t7 = thp_coeff[thp_col + 56] as f32 * thp_quant[thp_col + 56];
        let thp_z13 = thp_t6 + thp_t5;
        let thp_z10 = thp_t6 - thp_t5;
        let thp_z11 = thp_t4 + thp_t7;
        let thp_z12 = thp_t4 - thp_t7;
        let thp_b7 = thp_z11 + thp_z13;
        let thp_b11 = (thp_z11 - thp_z13) * 1.414213562f32;
        let thp_z5 = (thp_z10 + thp_z12) * 1.847759065f32;
        let thp_b10 = 1.082392200f32 * thp_z12 - thp_z5;
        let thp_b12 = -2.613125930f32 * thp_z10 + thp_z5;
        let thp_b6 = thp_b12 - thp_b7;
        let thp_b5 = thp_b11 - thp_b6;
        let thp_b4 = thp_b10 + thp_b5;
        thp_ws[0 * 8 + thp_col] = thp_a0 + thp_b7;
        thp_ws[7 * 8 + thp_col] = thp_a0 - thp_b7;
        thp_ws[1 * 8 + thp_col] = thp_a1 + thp_b6;
        thp_ws[6 * 8 + thp_col] = thp_a1 - thp_b6;
        thp_ws[2 * 8 + thp_col] = thp_a2 + thp_b5;
        thp_ws[5 * 8 + thp_col] = thp_a2 - thp_b5;
        thp_ws[4 * 8 + thp_col] = thp_a3 + thp_b4;
        thp_ws[3 * 8 + thp_col] = thp_a3 - thp_b4;
        thp_col += 1;
    }
    let mut thp_row = 0usize;
    while thp_row < 8 {
        let thp_row_base = thp_row * 8;
        let thp_t10 = thp_ws[thp_row_base + 0] + thp_ws[thp_row_base + 4];
        let thp_t11 = thp_ws[thp_row_base + 0] - thp_ws[thp_row_base + 4];
        let thp_t13 = thp_ws[thp_row_base + 2] + thp_ws[thp_row_base + 6];
        let thp_t12 =
            (thp_ws[thp_row_base + 2] - thp_ws[thp_row_base + 6]) * 1.414213562f32 - thp_t13;
        let thp_a0 = thp_t10 + thp_t13;
        let thp_a3 = thp_t10 - thp_t13;
        let thp_a1 = thp_t11 + thp_t12;
        let thp_a2 = thp_t11 - thp_t12;
        let thp_z13 = thp_ws[thp_row_base + 5] + thp_ws[thp_row_base + 3];
        let thp_z10 = thp_ws[thp_row_base + 5] - thp_ws[thp_row_base + 3];
        let thp_z11 = thp_ws[thp_row_base + 1] + thp_ws[thp_row_base + 7];
        let thp_z12 = thp_ws[thp_row_base + 1] - thp_ws[thp_row_base + 7];
        let thp_b7 = thp_z11 + thp_z13;
        let thp_b11 = (thp_z11 - thp_z13) * 1.414213562f32;
        let thp_z5 = (thp_z10 + thp_z12) * 1.847759065f32;
        let thp_b10 = 1.082392200f32 * thp_z12 - thp_z5;
        let thp_b12 = -2.613125930f32 * thp_z10 + thp_z5;
        let thp_b6 = thp_b12 - thp_b7;
        let thp_b5 = thp_b11 - thp_b6;
        let thp_b4 = thp_b10 + thp_b5;
        let mut thp_out = [0u8; 8];
        thp_out[0] = thp_quantize_gqr6_u8((thp_a0 + thp_b7) + 1024.0f32);
        thp_out[7] = thp_quantize_gqr6_u8((thp_a0 - thp_b7) + 1024.0f32);
        thp_out[1] = thp_quantize_gqr6_u8((thp_a1 + thp_b6) + 1024.0f32);
        thp_out[6] = thp_quantize_gqr6_u8((thp_a1 - thp_b6) + 1024.0f32);
        thp_out[2] = thp_quantize_gqr6_u8((thp_a2 + thp_b5) + 1024.0f32);
        thp_out[5] = thp_quantize_gqr6_u8((thp_a2 - thp_b5) + 1024.0f32);
        thp_out[4] = thp_quantize_gqr6_u8((thp_a3 + thp_b4) + 1024.0f32);
        thp_out[3] = thp_quantize_gqr6_u8((thp_a3 - thp_b4) + 1024.0f32);
        let thp_tile_row = (thp_y_tile + thp_row / 4) * (thp_width * 4);
        let thp_tile_col = thp_x_pos * 4 + (thp_row % 4) * 8;
        let mut thp_k = 0;
        while thp_k < 8 {
            let thp_address = thp_base + thp_tile_row + thp_tile_col + thp_k;
            if thp_address < thp_plane.len() {
                thp_plane[thp_address] = thp_out[thp_k];
            }
            thp_k += 1;
        }
        thp_row += 1;
    }
}

pub struct ThpVideoPlanes {
    pub y: Vec<u8>,
    pub u: Vec<u8>,
    pub v: Vec<u8>,
    pub y_width: usize,
    pub c_width: usize,
    pub width: usize,
    pub height: usize,
}

fn thp_zeros(thp_len: usize) -> Vec<u8> {
    let mut thp_out = Vec::with_capacity(thp_len);
    thp_out.resize(thp_len, 0u8);
    thp_out
}

pub fn thp_video_decode(thp_data: &[u8]) -> std::result::Result<ThpVideoPlanes, i32> {
    let (thp_jpeg, thp_entropy_at) = thp_jpeg_header(thp_data)?;
    if thp_entropy_at > thp_data.len() {
        return Err(-2);
    }
    let mut thp_reader = ThpBitReader::thp_new(&thp_data[thp_entropy_at..]);
    let thp_mcu_cols = (thp_jpeg.width + 15) / 16;
    let thp_mcu_rows = (thp_jpeg.height + 15) / 16;
    let thp_y_width = thp_mcu_cols * 16;
    let thp_c_width = thp_mcu_cols * 8;
    let thp_y_height = thp_mcu_rows * 16;
    let thp_c_height = thp_mcu_rows * 8;
    let mut thp_y_plane = thp_zeros(thp_y_width * thp_y_height);
    let mut thp_u_plane = thp_zeros(thp_c_width * thp_c_height);
    let mut thp_v_plane = thp_zeros(thp_c_width * thp_c_height);
    let mut thp_predictors = [0i16; 3];
    let mut thp_restart_count = 0usize;
    let mut thp_mcu = 0usize;
    while thp_mcu < thp_mcu_cols * thp_mcu_rows {
        let thp_mcu_x = thp_mcu % thp_mcu_cols;
        let thp_mcu_y = thp_mcu / thp_mcu_cols;
        let thp_y_base = thp_mcu_y * thp_y_width * 16;
        let thp_c_base = thp_mcu_y * thp_c_width * 8;
        let thp_blocks = match thp_jpeg_mcu(&thp_jpeg, &mut thp_reader, &mut thp_predictors) {
            Ok(thp_value) => thp_value,
            Err(_) => break,
        };
        let thp_x = thp_mcu_x * 16;
        thp_idct_store(
            &thp_blocks[0],
            &thp_jpeg.quant[thp_jpeg.comps[0].quant],
            thp_x,
            0,
            &mut thp_y_plane,
            thp_y_base,
            thp_y_width,
        );
        thp_idct_store(
            &thp_blocks[1],
            &thp_jpeg.quant[thp_jpeg.comps[0].quant],
            thp_x + 8,
            0,
            &mut thp_y_plane,
            thp_y_base,
            thp_y_width,
        );
        thp_idct_store(
            &thp_blocks[2],
            &thp_jpeg.quant[thp_jpeg.comps[0].quant],
            thp_x,
            2,
            &mut thp_y_plane,
            thp_y_base,
            thp_y_width,
        );
        thp_idct_store(
            &thp_blocks[3],
            &thp_jpeg.quant[thp_jpeg.comps[0].quant],
            thp_x + 8,
            2,
            &mut thp_y_plane,
            thp_y_base,
            thp_y_width,
        );
        let thp_cx = thp_mcu_x * 8;
        thp_idct_store(
            &thp_blocks[4],
            &thp_jpeg.quant[thp_jpeg.comps[1].quant],
            thp_cx,
            0,
            &mut thp_u_plane,
            thp_c_base,
            thp_c_width,
        );
        thp_idct_store(
            &thp_blocks[5],
            &thp_jpeg.quant[thp_jpeg.comps[2].quant],
            thp_cx,
            0,
            &mut thp_v_plane,
            thp_c_base,
            thp_c_width,
        );
        thp_mcu += 1;
        if thp_jpeg.restart_interval != 0 {
            thp_restart_count += 1;
            if thp_restart_count == thp_jpeg.restart_interval {
                thp_reader.thp_align();
                let thp_marker = thp_reader.thp_peek16();
                if thp_marker >= 0xffd0 && thp_marker <= 0xffd7 {
                    thp_reader.thp_skip_bytes(2);
                }
                thp_predictors[0] = 0;
                thp_predictors[1] = 0;
                thp_predictors[2] = 0;
                thp_restart_count = 0;
            }
        }
    }
    Ok(ThpVideoPlanes {
        y: thp_y_plane,
        u: thp_u_plane,
        v: thp_v_plane,
        y_width: thp_y_width,
        c_width: thp_c_width,
        width: thp_jpeg.width,
        height: thp_jpeg.height,
    })
}

fn thp_clamp_rgb_u8(thp_value: i32) -> u8 {
    if thp_value < 0 {
        0
    } else if thp_value > 255 {
        255
    } else {
        thp_value as u8
    }
}

// THPPlayer binds Y/U/V as GX_TF_I8 textures and uses a four-stage TEV chain
// (THPDraw.c). The GX combine rules scale 255 to 256, add 128 before right
// shifting for adds and 127 for subtracts, and clamp after the Y add. Applying
// those rules to all 256^3 byte triples reduces to this exact integer form.
fn thp_gx_yuv_to_rgb(thp_y: u8, thp_u: u8, thp_v: u8) -> (u8, u8, u8) {
    let thp_luma = thp_y as i32;
    let thp_cb = thp_u as i32;
    let thp_cr = thp_v as i32;
    let thp_red = thp_luma - 180 + ((360 * thp_cr + 128) >> 8);
    let thp_blue = thp_luma - 228 + 2 * ((227 * thp_cb + 128) >> 8);
    let thp_green = thp_luma + 135
        - ((88 * thp_cb + 127) >> 8)
        - ((183 * thp_cr + 127) >> 8);
    (
        thp_clamp_rgb_u8(thp_red),
        thp_clamp_rgb_u8(thp_green),
        thp_clamp_rgb_u8(thp_blue),
    )
}

fn thp_tiled_sample(
    thp_plane: &[u8],
    thp_plane_width: usize,
    thp_strip_height: usize,
    thp_x: usize,
    thp_y: usize,
) -> u8 {
    let thp_strip = thp_y / thp_strip_height;
    let thp_within = thp_y % thp_strip_height;
    let thp_tile_row = thp_within / 4;
    let thp_tile_col = thp_x / 8;
    let thp_at = thp_strip * thp_plane_width * thp_strip_height
        + thp_tile_row * thp_plane_width * 4
        + thp_tile_col * 32
        + (thp_within % 4) * 8
        + (thp_x % 8);
    if thp_at < thp_plane.len() {
        thp_plane[thp_at]
    } else {
        0
    }
}

impl ThpVideoPlanes {
    pub fn rgba_bytes(&self) -> Vec<u8> {
        let mut thp_out = thp_zeros(self.width * self.height * 4);
        let mut thp_row = 0usize;
        while thp_row < self.height {
            let mut thp_col = 0usize;
            while thp_col < self.width {
                let thp_y = thp_tiled_sample(&self.y, self.y_width, 16, thp_col, thp_row);
                let thp_u = thp_tiled_sample(&self.u, self.c_width, 8, thp_col / 2, thp_row / 2);
                let thp_v = thp_tiled_sample(&self.v, self.c_width, 8, thp_col / 2, thp_row / 2);
                let (thp_red, thp_green, thp_blue) = thp_gx_yuv_to_rgb(thp_y, thp_u, thp_v);
                let thp_at = (thp_row * self.width + thp_col) * 4;
                thp_out[thp_at] = thp_red;
                thp_out[thp_at + 1] = thp_green;
                thp_out[thp_at + 2] = thp_blue;
                thp_out[thp_at + 3] = 255;
                thp_col += 1;
            }
            thp_row += 1;
        }
        thp_out
    }

    pub fn yuv420_bytes(&self) -> Vec<u8> {
        let mut thp_out = Vec::with_capacity(self.width * self.height * 3 / 2);
        thp_out.resize(self.width * self.height * 3 / 2, 0u8);
        let mut thp_at = 0usize;
        let mut thp_row = 0;
        while thp_row < self.height {
            let mut thp_col = 0;
            while thp_col < self.width {
                thp_out[thp_at] = thp_tiled_sample(&self.y, self.y_width, 16, thp_col, thp_row);
                thp_at += 1usize;
                thp_col += 1;
            }
            thp_row += 1;
        }
        thp_row = 0;
        while thp_row < self.height / 2 {
            let mut thp_col = 0;
            while thp_col < self.width / 2 {
                thp_out[thp_at] = thp_tiled_sample(&self.u, self.c_width, 8, thp_col, thp_row);
                thp_at += 1usize;
                thp_col += 1;
            }
            thp_row += 1;
        }
        thp_row = 0;
        while thp_row < self.height / 2 {
            let mut thp_col = 0;
            while thp_col < self.width / 2 {
                thp_out[thp_at] = thp_tiled_sample(&self.v, self.c_width, 8, thp_col, thp_row);
                thp_at += 1usize;
                thp_col += 1;
            }
            thp_row += 1;
        }
        thp_out
    }

    pub fn rgb_bytes(&self) -> Vec<u8> {
        let thp_rgba = self.rgba_bytes();
        let mut thp_out = Vec::with_capacity(self.width * self.height * 3);
        thp_out.resize(self.width * self.height * 3, 0u8);
        let mut thp_at = 0;
        let mut thp_out_at = 0usize;
        while thp_at < thp_rgba.len() {
            thp_out[thp_out_at] = thp_rgba[thp_at];
            thp_out[thp_out_at + 1usize] = thp_rgba[thp_at + 1usize];
            thp_out[thp_out_at + 2usize] = thp_rgba[thp_at + 2usize];
            thp_out_at += 3usize;
            thp_at += 4;
        }
        thp_out
    }
}
