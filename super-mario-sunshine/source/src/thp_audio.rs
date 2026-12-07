// THP ADPCM audio matching THPAudio.c. Every packet carries its own
// THPAudioRecordHeader: coefficient tables and lYn/rYn predictors are reset
// from that header before decoding, and reconstruction uses the retail 64-bit
// accumulator with its 0x8000 rounding rule. Output remains 32 kHz stereo
// interleaved for multi-channel movies.

pub const THP_AUDIO_MAX_SAMPLES: usize = 0x4000usize;

pub struct ThpAudioHeader {
    pub offset_next_channel: usize,
    pub sample_size: usize,
    pub left_coef: [[i32; 2]; 8],
    pub right_coef: [[i32; 2]; 8],
    pub left_yn: [i32; 2],
    pub right_yn: [i32; 2],
}

pub struct ThpPcmCursor {
    channels: usize,
}

fn thp_be16(thp_data: &[u8], thp_at: usize) -> std::result::Result<i32, i32> {
    if thp_at > thp_data.len() || thp_data.len() - thp_at < 2 {
        return Err(-1);
    }
    let thp_raw = ((thp_data[thp_at] as u32) << 8) | (thp_data[thp_at + 1usize] as u32);
    if thp_raw >= 0x8000u32 {
        Ok(thp_raw as i32 - 0x10000i32)
    } else {
        Ok(thp_raw as i32)
    }
}

fn thp_sign4(thp_value: u8) -> i32 {
    if thp_value >= 8u8 {
        (thp_value as i32) - 16i32
    } else {
        thp_value as i32
    }
}

// THPAudio.c: yn = coef[1]*yn2 + coef[0]*yn1 + (sample << scale) << 11;
// yn <<= 5; round the low 16 bits; clamp to s32; emit (s16)(yn >> 16).
pub fn thp_audio_reconstruct(
    thp_yn1: i32,
    thp_yn2: i32,
    thp_coef1: i32,
    thp_coef2: i32,
    thp_sample: i32,
    thp_scale: u32,
) -> i16 {
    let mut thp_yn = (thp_coef2 as i64) * (thp_yn2 as i64);
    thp_yn += (thp_coef1 as i64) * (thp_yn1 as i64);
    thp_yn += ((thp_sample as i64) << thp_scale) << 11;
    thp_yn <<= 5;
    let thp_low = (thp_yn & 0xffffi64) as u16;
    if thp_low > 0x8000u16 {
        thp_yn += 0x10000i64;
    } else if thp_low == 0x8000u16 && (thp_yn & 0x10000i64) != 0i64 {
        thp_yn += 0x10000i64;
    }
    if thp_yn > 2147483647i64 {
        thp_yn = 2147483647i64;
    } else if thp_yn < -2147483648i64 {
        thp_yn = -2147483648i64;
    }
    (thp_yn >> 16) as i16
}

pub fn thp_audio_header_from_bytes(
    thp_data: &[u8],
) -> std::result::Result<ThpAudioHeader, i32> {
    if thp_data.len() < 80usize {
        return Err(-2);
    }
    let thp_offset_next_channel = ((thp_data[0] as usize) << 24)
        | ((thp_data[1] as usize) << 16)
        | ((thp_data[2] as usize) << 8)
        | (thp_data[3] as usize);
    let thp_sample_size = ((thp_data[4] as usize) << 24)
        | ((thp_data[5] as usize) << 16)
        | ((thp_data[6] as usize) << 8)
        | (thp_data[7] as usize);
    if thp_sample_size > THP_AUDIO_MAX_SAMPLES {
        return Err(-3);
    }
    let mut thp_left_coef = [[0i32; 2]; 8];
    let mut thp_right_coef = [[0i32; 2]; 8];
    let mut thp_at = 8usize;
    let mut thp_i = 0usize;
    while thp_i < 8usize {
        let mut thp_pair = 0usize;
        while thp_pair < 2usize {
            thp_left_coef[thp_i][thp_pair] = thp_be16(thp_data, thp_at)?;
            thp_at += 2usize;
            thp_pair += 1usize;
        }
        thp_i += 1usize;
    }
    thp_i = 0usize;
    while thp_i < 8usize {
        let mut thp_pair = 0usize;
        while thp_pair < 2usize {
            thp_right_coef[thp_i][thp_pair] = thp_be16(thp_data, thp_at)?;
            thp_at += 2usize;
            thp_pair += 1usize;
        }
        thp_i += 1usize;
    }
    let thp_left_yn = [thp_be16(thp_data, thp_at)?, thp_be16(thp_data, thp_at + 2usize)?];
    thp_at += 4usize;
    let thp_right_yn = [thp_be16(thp_data, thp_at)?, thp_be16(thp_data, thp_at + 2usize)?];
    Ok(ThpAudioHeader {
        offset_next_channel: thp_offset_next_channel,
        sample_size: thp_sample_size,
        left_coef: thp_left_coef,
        right_coef: thp_right_coef,
        left_yn: thp_left_yn,
        right_yn: thp_right_yn,
    })
}

fn thp_audio_decode_channel(
    thp_data: &[u8],
    thp_start: usize,
    thp_coef: &[[i32; 2]; 8],
    thp_predictors: &mut [i32; 2],
    thp_sample_count: usize,
) -> std::result::Result<Vec<i16>, i32> {
    if thp_start > thp_data.len() || thp_data.len() - thp_start < 1usize {
        return Err(-5);
    }
    let mut thp_out = Vec::with_capacity(thp_sample_count);
    thp_out.resize(thp_sample_count, 0i16);
    let mut thp_at = thp_start;
    let mut thp_sample_at = 0usize;
    while thp_sample_at < thp_sample_count {
        if thp_at >= thp_data.len() {
            return Err(-5);
        }
        let thp_group = thp_data[thp_at];
        thp_at += 1usize;
        // THP packet byte: bits 6..4 select one of the 8 coefficient pairs in
        // ThpAudioRecordHeader; the pair already contains both coefficients.
        let thp_index = ((thp_group >> 4) & 7u8) as usize;
        let thp_scale = (thp_group & 15u8) as u32;
        let mut thp_byte = 0u8;
        let mut thp_n = 0usize;
        while thp_n < 14usize && thp_sample_at < thp_sample_count {
            let thp_nibble = if thp_n & 1usize == 1usize {
                thp_sign4(thp_byte & 15u8)
            } else {
                if thp_at >= thp_data.len() {
                    return Err(-5);
                }
                thp_byte = thp_data[thp_at];
                thp_at += 1usize;
                thp_sign4(thp_byte >> 4)
            };
            let thp_value = thp_audio_reconstruct(
                thp_predictors[0usize],
                thp_predictors[1usize],
                thp_coef[thp_index][0usize],
                thp_coef[thp_index][1usize],
                thp_nibble,
                thp_scale,
            );
            thp_out[thp_sample_at] = thp_value;
            thp_predictors[1usize] = thp_predictors[0usize];
            thp_predictors[0usize] = thp_value as i32;
            thp_sample_at += 1usize;
            thp_n += 1usize;
        }
    }
    Ok(thp_out)
}

pub fn thp_audio_decode(
    thp_data: &[u8],
    thp_channels: usize,
    thp_first: bool,
    thp_state: &mut [[i32; 2]; 2],
) -> std::result::Result<Vec<i16>, i32> {
    let _ = thp_first;
    let thp_header = thp_audio_header_from_bytes(thp_data)?;
    let thp_out_channels = if thp_channels == 0usize {
        1usize
    } else if thp_channels > 2usize {
        return Err(-4);
    } else {
        thp_channels
    };
    let thp_stereo = thp_header.offset_next_channel != 0usize;
    let mut thp_left_predictors = thp_header.left_yn;
    let mut thp_right_predictors = thp_header.right_yn;
    let thp_left = thp_audio_decode_channel(
        thp_data,
        80usize,
        &thp_header.left_coef,
        &mut thp_left_predictors,
        thp_header.sample_size,
    )?;
    let mut thp_right: Vec<i16> = Vec::new();
    if thp_stereo {
        let thp_right_at = match 80usize.checked_add(thp_header.offset_next_channel) {
            Some(thp_value) => thp_value,
            None => return Err(-5),
        };
        thp_right = thp_audio_decode_channel(
            thp_data,
            thp_right_at,
            &thp_header.right_coef,
            &mut thp_right_predictors,
            thp_header.sample_size,
        )?;
    }
    thp_state[0usize] = thp_left_predictors;
    thp_state[1usize] = thp_right_predictors;
    let mut thp_out = Vec::with_capacity(thp_header.sample_size * thp_out_channels);
    thp_out.resize(thp_header.sample_size * thp_out_channels, 0i16);
    let mut thp_i = 0usize;
    while thp_i < thp_header.sample_size {
        if thp_out_channels == 1usize {
            thp_out[thp_i] = thp_left[thp_i];
        } else {
            thp_out[thp_i * 2usize] = thp_left[thp_i];
            if thp_stereo {
                thp_out[thp_i * 2usize + 1usize] = thp_right[thp_i];
            } else {
                thp_out[thp_i * 2usize + 1usize] = thp_left[thp_i];
            }
        }
        thp_i += 1usize;
    }
    Ok(thp_out)
}

pub fn thp_pcm_bytes(thp_samples: &[i16]) -> Vec<u8> {
    let mut thp_out = Vec::with_capacity(thp_samples.len() * 2usize);
    thp_out.resize(thp_samples.len() * 2usize, 0u8);
    let mut thp_i = 0usize;
    while thp_i < thp_samples.len() {
        let thp_low = (thp_samples[thp_i] & 255i16) as u8;
        let thp_high = ((thp_samples[thp_i] >> 8) & 255i16) as u8;
        thp_out[thp_i * 2usize] = thp_low;
        thp_out[thp_i * 2usize + 1usize] = thp_high;
        thp_i += 1usize;
    }
    thp_out
}

impl ThpPcmCursor {
    pub fn thp_new(thp_channels: usize) -> ThpPcmCursor {
        ThpPcmCursor {
            channels: thp_channels,
        }
    }

    pub fn thp_pcm_packet(&mut self, thp_data: &[u8]) -> std::result::Result<Vec<i16>, i32> {
        let mut thp_state = [[0i32; 2]; 2];
        thp_audio_decode(thp_data, self.channels, true, &mut thp_state)
    }

    pub fn thp_pcm_packet_bytes(&mut self, thp_data: &[u8]) -> std::result::Result<Vec<u8>, i32> {
        let thp_samples = self.thp_pcm_packet(thp_data)?;
        Ok(thp_pcm_bytes(&thp_samples))
    }
}
