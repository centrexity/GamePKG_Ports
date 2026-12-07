// AW sample decoding for the disc-backed SFX path. The predictor table and
// byte layouts are derived from the retail audio format; samples come from
// player-supplied AW files only.

const AFC_FILTERS: [(i32, i32); 16usize] = [
    (0i32, 0i32),
    (2048i32, 0i32),
    (0i32, 2048i32),
    (1024i32, 1024i32),
    (4096i32, -2048i32),
    (3584i32, -1536i32),
    (3072i32, -1024i32),
    (4608i32, -2560i32),
    (4200i32, -2248i32),
    (4800i32, -2300i32),
    (5120i32, -3072i32),
    (2048i32, -2048i32),
    (1024i32, -1024i32),
    (-1024i32, 1024i32),
    (-1024i32, 0i32),
    (-2048i32, 0i32),
];

fn clamp16(value: i32) -> i16 {
    if value > 32767i32 {
        32767i16
    } else if value < -32768i32 {
        -32768i16
    } else {
        value as i16
    }
}

fn effective_limit(wave: &crate::audio_bank::WaveRef, cap: usize) -> usize {
    let mut limit = cap;
    let declared = wave.sample_count as usize;
    if declared > 0usize && declared < limit {
        limit = declared;
    }
    limit
}

fn decode_afc_hq(
    data: &[u8],
    offset: usize,
    size: usize,
    limit: usize,
) -> Vec<i16> {
    if offset > data.len() || size > data.len() - offset || limit == 0usize {
        return Vec::new();
    }
    let frames = size / 9usize;
    let mut frame_limit = limit / 16usize;
    if frame_limit > frames {
        frame_limit = frames;
    }
    if frame_limit == 0usize {
        return Vec::new();
    }
    let mut out: Vec<i16> = Vec::new();
    out.resize(frame_limit * 16usize, 0i16);
    let mut history1 = 0i32;
    let mut history2 = 0i32;
    let mut written = 0usize;
    let mut frame = 0usize;
    while frame < frame_limit && written < out.len() {
        let at = offset + frame * 9usize;
        let head = data[at] as usize;
        let scale = (head >> 4) & 0x0fusize;
        let delta = 1i32 << scale;
        let filter = AFC_FILTERS[head & 0x0fusize];
        let mut nibble = 0usize;
        while nibble < 16usize && written < out.len() {
            let packed = data[at + 1usize + (nibble >> 1usize)] as i32;
            let value = if (nibble & 1usize) == 0usize {
                packed >> 4
            } else {
                packed & 0x0fi32
            };
            let signed = if value >= 8i32 { value - 16i32 } else { value };
            let sample_value = ((delta * signed * 2048i32
                + filter.0 * history1
                + filter.1 * history2)
                >> 11) as i32;
            history2 = history1;
            history1 = sample_value;
            out[written] = clamp16(sample_value);
            written += 1;
            nibble += 1;
        }
        frame += 1;
    }
    out.truncate(written);
    out
}

fn decode_afc_lq(
    data: &[u8],
    offset: usize,
    size: usize,
    limit: usize,
) -> Vec<i16> {
    if offset > data.len() || size > data.len() - offset || limit == 0usize {
        return Vec::new();
    }
    let frames = size / 5usize;
    let mut frame_limit = limit / 16usize;
    if frame_limit > frames {
        frame_limit = frames;
    }
    if frame_limit == 0usize {
        return Vec::new();
    }
    let mut out: Vec<i16> = Vec::new();
    out.resize(frame_limit * 16usize, 0i16);
    let mut history1 = 0i32;
    let mut history2 = 0i32;
    let mut written = 0usize;
    let mut frame = 0usize;
    while frame < frame_limit && written < out.len() {
        let at = offset + frame * 5usize;
        let head = data[at] as usize;
        let scale = (head >> 4) & 0x0fusize;
        let delta = 1i32 << scale;
        let filter = AFC_FILTERS[head & 0x0fusize];
        let mut quarter = 0usize;
        while quarter < 4usize {
            let packed = data[at + 1usize + quarter] as i32;
            let bits = (packed >> (6i32 - (quarter as i32) * 2i32)) & 3i32;
            let signed = if bits >= 2i32 { bits - 4i32 } else { bits } * 4i32;
            let mut repeat = 0usize;
            while repeat < 4usize && written < out.len() {
                let sample_value = ((delta * signed * 2048i32
                    + filter.0 * history1
                    + filter.1 * history2)
                    >> 11) as i32;
                history2 = history1;
                history1 = sample_value;
                out[written] = clamp16(sample_value);
                written += 1;
                repeat += 1;
            }
            quarter += 1;
        }
        frame += 1;
    }
    out.truncate(written);
    out
}

fn decode_pcm8(data: &[u8], offset: usize, size: usize, limit: usize) -> Vec<i16> {
    if offset > data.len() || size > data.len() - offset || limit == 0usize {
        return Vec::new();
    }
    let mut frame_count = size;
    if frame_count > limit {
        frame_count = limit;
    }
    let mut out: Vec<i16> = Vec::new();
    out.resize(frame_count, 0i16);
    let mut i = 0usize;
    while i < frame_count {
        let value = data[offset + i] as i32;
        out[i] = clamp16(if value >= 128i32 { value - 256i32 } else { value });
        i += 1;
    }
    out
}

fn decode_pcm16(data: &[u8], offset: usize, size: usize, limit: usize) -> Vec<i16> {
    if offset > data.len() || size > data.len() - offset || limit == 0usize {
        return Vec::new();
    }
    let mut frame_count = size / 2usize;
    if frame_count > limit {
        frame_count = limit;
    }
    let mut out: Vec<i16> = Vec::new();
    out.resize(frame_count, 0i16);
    let mut i = 0usize;
    while i < frame_count {
        let at = offset + i * 2usize;
        let raw = ((data[at] as i32) << 8) | (data[at + 1usize] as i32);
        let signed = if raw >= 0x8000i32 { raw - 0x10000i32 } else { raw };
        out[i] = signed as i16;
        i += 1;
    }
    out
}

pub fn decode_wave(
    aw: &crate::audio_bank::AwCache,
    wave: &crate::audio_bank::WaveRef,
    cap: usize,
) -> Vec<i16> {
    let offset = wave.wave_offset;
    let size = wave.wave_size;
    if offset > aw.data.len() || size > aw.data.len() - offset {
        return Vec::new();
    }
    let limit = effective_limit(wave, cap);
    if limit == 0usize {
        return Vec::new();
    }
    if wave.kind == 0u8 {
        return decode_afc_hq(&aw.data, offset, size, limit);
    }
    if wave.kind == 1u8 {
        return decode_afc_lq(&aw.data, offset, size, limit);
    }
    if wave.kind == 2u8 {
        return decode_pcm8(&aw.data, offset, size, limit);
    }
    if wave.kind == 3u8 {
        return decode_pcm16(&aw.data, offset, size, limit);
    }
    Vec::new()
}
