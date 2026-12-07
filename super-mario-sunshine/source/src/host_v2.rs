use std::vec::Vec;

const CALLBACK_VI: u32 = 1u32;
const CALLBACK_DAC: u32 = 2u32;
const CALLBACK_AI: u32 = 3u32;
const CALLBACK_SUBFRAME: u32 = 4u32;
const CALLBACK_RECORD_BYTES: u32 = 40u32;
const CALLBACK_MAX: u32 = 32u32;
const PCM_MAX_FRAMES: u32 = 560u32;
const PCM_HEADER_BYTES: u32 = 28u32;
const THP_CHUNK_BYTES: u32 = 65536u32;
const THP_CHUNK_HEADER_BYTES: u32 = 44u32;
const J3D_STATE_V2_WORDS: usize = 226usize;
const J3D_FRAMEBUFFER_DIM: u32 = 512u32;
const FONT_GLYPH_W: u32 = 5u32;
const FONT_GLYPH_H: u32 = 7u32;
const FONT_GLYPH_ADVANCE: u32 = 6u32;
const FONT_CODES_LEN: usize = 95usize;
const FONT_ATLAS_WIDTH: u32 = 570u32;
const FONT_ATLAS_HEIGHT: u32 = 7u32;
const FONT_ATLAS_RGBA_LEN: usize = 15960usize;
const FONT_EMPTY_GLYPH: crate::gamepkg::FontGlyphRecord = crate::gamepkg::FontGlyphRecord {
    codepoint: 0u32,
    x: 0u32,
    y: 0u32,
    w: 0u32,
    h: 0u32,
    advance: 0u32,
    bearing_x: 0i32,
    bearing_y: 0i32,
};

pub struct TimingSnapshot {
    pub records: u32,
    pub vi: u32,
    pub dac: u32,
    pub ai: u32,
    pub subframe: u32,
    pub overflow: u8,
    pub last_ns: u64,
    pub pcm_peak: u16,
}

struct CallbackCache {
    overflow: u8,
}

struct FontCache {
    font: u64,
    ready: bool,
    ink: [u8; 4usize],
    images: Vec<((u32, u32, [u8; 4usize]), (u64, u32, u32))>,
}

struct J3dCache {
    material: u64,
    framebuffer: u64,
}

impl CallbackCache {
    const fn new() -> Self {
        Self { overflow: 0u8 }
    }
}

impl FontCache {
    const fn new() -> Self {
        Self {
            font: 0u64,
            ready: false,
            ink: [255u8, 255u8, 255u8, 255u8],
            images: Vec::new(),
        }
    }
}

impl J3dCache {
    const fn new() -> Self {
        Self {
            material: 0u64,
            framebuffer: 0u64,
        }
    }
}

static CALLBACKS: crate::gamepkg::GameState<CallbackCache> =
    crate::gamepkg::GameState::new(CallbackCache::new());
static FONT_CACHE: crate::gamepkg::GameState<FontCache> =
    crate::gamepkg::GameState::new(FontCache::new());
static J3D_CACHE: crate::gamepkg::GameState<J3dCache> =
    crate::gamepkg::GameState::new(J3dCache::new());

pub fn boot() -> i32 {
    let _ = crate::gamepkg::callback_register(CALLBACK_VI, 1u32);
    let _ = crate::gamepkg::callback_register(CALLBACK_DAC, 2u32);
    let _ = crate::gamepkg::callback_register(CALLBACK_AI, 3u32);
    let _ = crate::gamepkg::callback_register(CALLBACK_SUBFRAME, 4u32);
    match crate::gamepkg::callback_capabilities() {
        Ok(value) => {
            if let Some(mut cache) = CALLBACKS.try_lock() {
                cache.overflow = (value.flags & 1u32) as u8;
            }
        }
        Err(_) => {}
    }
    font_install();
    j3d_prepare(64u32, 64u32);
    let _ = rumble_stop(0u32, 1u64);
    0i32
}

pub fn frame_tick() -> TimingSnapshot {
    let mut timing = TimingSnapshot {
        records: 0u32,
        vi: 0u32,
        dac: 0u32,
        ai: 0u32,
        subframe: 0u32,
        overflow: 0u8,
        last_ns: 0u64,
        pcm_peak: 0u16,
    };
    if let Some(cache) = CALLBACKS.try_lock() {
        timing.overflow = cache.overflow;
    }
    match crate::gamepkg::callback_drain(
        CALLBACK_MAX,
        CALLBACK_MAX * CALLBACK_RECORD_BYTES,
    ) {
        Ok(events) => {
            timing.records = events.len() as u32;
            let mut index = 0usize;
            while index < events.len() {
                let event = events[index];
                if event.kind == CALLBACK_VI {
                    timing.vi += 1u32;
                } else if event.kind == CALLBACK_DAC {
                    timing.dac += 1u32;
                } else if event.kind == CALLBACK_AI {
                    timing.ai += 1u32;
                } else if event.kind == CALLBACK_SUBFRAME {
                    timing.subframe += 1u32;
                }
                if event.host_ns > timing.last_ns {
                    timing.last_ns = event.host_ns;
                }
                if event.kind == CALLBACK_DAC && timing.pcm_peak == 0u16 {
                    let capacity = PCM_HEADER_BYTES + PCM_MAX_FRAMES * 4u32;
                    match crate::gamepkg::callback_pcm_read(
                        event.seq as u32,
                        PCM_MAX_FRAMES,
                        capacity,
                    ) {
                        Ok(pcm) => {
                            let mut sample_index = 0usize;
                            while sample_index < pcm.samples.len() {
                                let mv_sample = pcm.samples[sample_index];
                                let magnitude = if mv_sample < 0i16 {
                                    (-(mv_sample as i32)) as u16
                                } else {
                                    mv_sample as u16
                                };
                                if magnitude > timing.pcm_peak {
                                    timing.pcm_peak = magnitude;
                                }
                                sample_index += 1usize;
                            }
                        }
                        Err(_) => {}
                    }
                }
                index += 1usize;
            }
        }
        Err(_) => {}
    }
    timing
}

pub fn movie_wait_host_frame(deadline: u64, generation: u64) -> std::result::Result<u64, i32> {
    if let Ok(events) = crate::gamepkg::callback_drain(
        CALLBACK_MAX,
        CALLBACK_MAX * CALLBACK_RECORD_BYTES,
    ) {
        let mut observed = deadline;
        let mut found = false;
        let mut index = 0usize;
        while index < events.len() {
            let event = events[index];
            if event.kind == CALLBACK_VI && event.host_ns >= deadline && event.host_ns > observed {
                observed = event.host_ns;
                found = true;
            }
            index += 1usize;
        }
        if found {
            return Ok(observed);
        }
    }
    let mut next_generation = generation;
    loop {
        match crate::gamepkg::wait_until(deadline, next_generation) {
            Ok((time, after, _reason)) => {
                if time >= deadline {
                    return Ok(time);
                }
                next_generation = after;
            }
            Err(-4i32) => return Ok(deadline),
            Err(code) => return Err(code),
        }
    }
}

pub fn jaudio_tick(jaudio_time: u64) {
    let _ = crate::gamepkg::jaudio_advance(jaudio_time);
}

pub fn disc_stream_pause(pause: bool, prepared: u32) {
    let _ = crate::gamepkg::jaudio_disc_stream(pause, prepared);
}

pub fn rumble_frame(
    player: u32,
    low: u16,
    high: u16,
    frame: u64,
) -> std::result::Result<(), i32> {
    crate::gamepkg::rumble_frame(player, low, high, frame)
}

pub fn rumble_stop(player: u32, frame: u64) -> std::result::Result<(), i32> {
    crate::gamepkg::rumble_stop(player, frame)
}

pub fn font_set_ink(ink: [u8; 4]) {
    if let Some(mut cache) = FONT_CACHE.try_lock() {
        if cache.ink != ink {
            cache.images.clear();
        }
        cache.ink = ink;
    }
}

pub fn font_text_enabled() -> bool {
    match FONT_CACHE.try_lock() {
        Some(cache) => cache.ready,
        None => false,
    }
}

pub fn font_glyph_image(codepoint: u32, scale: u32) -> Option<(u64, u32, u32)> {
    if scale == 0u32 || scale > 4u32 {
        return None;
    }
    let ink = match FONT_CACHE.try_lock() {
        Some(cache) => cache.ink,
        None => return None,
    };
    let key = (codepoint, scale, ink);
    if let Some(cache) = FONT_CACHE.try_lock() {
        let mut index = 0usize;
        while index < cache.images.len() {
            let entry = cache.images[index];
            if entry.0 == key {
                return Some(entry.1);
            }
            index += 1usize;
        }
    }
    let font = match FONT_CACHE.try_lock() {
        Some(cache) => {
            if !cache.ready || cache.font == 0u64 {
                return None;
            }
            cache.font
        }
        None => return None,
    };
    let width = FONT_GLYPH_W * scale;
    let height = FONT_GLYPH_H * scale;
    let reply_len = (24u32 + width * height * 4u32) as usize;
    let mv_glyph = match crate::gamepkg::font_atlas_glyph(font, codepoint, scale, reply_len) {
        Ok(value) => value,
        Err(_) => return None,
    };
    if mv_glyph.width != width || mv_glyph.height != height {
        return None;
    }
    let mut rgba = mv_glyph.rgba;
    let mut at = 0usize;
    while at + 4usize <= rgba.len() {
        let alpha = rgba[at + 3usize];
        rgba[at] = ink[0];
        rgba[at + 1usize] = ink[1];
        rgba[at + 2usize] = ink[2];
        rgba[at + 3usize] = ((ink[3] as u32) * (alpha as u32) / 255u32) as u8;
        at += 4usize;
    }
    let image = match crate::gamepkg::image_create(width, height, &rgba) {
        Ok(value) => value,
        Err(_) => return None,
    };
    if let Some(mut cache) = FONT_CACHE.try_lock() {
        let at = cache.images.len();
        cache.images.resize(at + 1usize, (key, (image, width, height)));
        cache.images[at] = (key, (image, width, height));
    }
    Some((image, width, height))
}

pub fn font_measure(codepoints: &[u32], flags: u32) -> Option<(u32, u32)> {
    if codepoints.len() > 4096usize {
        return None;
    }
    let font = match FONT_CACHE.try_lock() {
        Some(cache) => cache.font,
        None => return None,
    };
    if font == 0u64 {
        return None;
    }
    match crate::gamepkg::font_atlas_measure(font, codepoints, flags) {
        Ok(value) => Some((value.advance, value.glyph_count)),
        Err(_) => None,
    }
}

pub fn font_shutdown() {
    let mut cache = match FONT_CACHE.try_lock() {
        Some(cache) => cache,
        None => return,
    };
    let mut index = 0usize;
    while index < cache.images.len() {
        let _ = crate::gamepkg::image_release(cache.images[index].1.0);
        index += 1usize;
    }
    cache.images.resize(
        0usize,
        ((0u32, 0u32, [0u8; 4usize]), (0u64, 0u32, 0u32)),
    );
    if cache.font != 0u64 {
        let _ = crate::gamepkg::font_atlas_release(cache.font);
        cache.font = 0u64;
    }
    cache.ready = false;
}

pub fn j3d_prepare(width: u32, height: u32) {
    let state = [0u32; J3D_STATE_V2_WORDS];
    let mut material = 0u64;
    let mut framebuffer = 0u64;
    if let Some(cache) = J3D_CACHE.try_lock() {
        material = cache.material;
        framebuffer = cache.framebuffer;
    }
    if material == 0u64 {
        match crate::gamepkg::j3d_material_identity_v2(0u32, &state) {
            Ok(identity) => {
                match crate::gamepkg::j3d_material_create(&identity) {
                    Ok(value) => material = value,
                    Err(_) => material = 0u64,
                }
            }
            Err(_) => material = 0u64,
        }
    }
    if framebuffer == 0u64 {
        let fb_width = if width > J3D_FRAMEBUFFER_DIM {
            J3D_FRAMEBUFFER_DIM
        } else {
            width.max(1u32)
        };
        let fb_height = if height > J3D_FRAMEBUFFER_DIM {
            J3D_FRAMEBUFFER_DIM
        } else {
            height.max(1u32)
        };
        match crate::gamepkg::j3d_framebuffer_create(fb_width, fb_height, 0u32) {
            Ok(value) => framebuffer = value,
            Err(_) => framebuffer = 0u64,
        }
    }
    if material != 0u64 && framebuffer != 0u64 {
        let _ = crate::gamepkg::j3d_framebuffer_clear(framebuffer, 7u32, 0u32, 1.0f32, 0u32);
        let _ = crate::gamepkg::j3d_profile_v2(material);
    }
    if let Some(mut cache) = J3D_CACHE.try_lock() {
        cache.material = material;
        cache.framebuffer = framebuffer;
    }
}

// Host-owned read-ahead wrapper. Current GamePKG hosts only accept reviewed
// asset (kind 1) grants; disc ROM grants still fall back to guest reads.
pub fn thp_read_collect(
    grant: u64,
    asset_grant: bool,
    start: u64,
    length: u64,
    name: &str,
) -> std::result::Result<Vec<u8>, i32> {
    if !asset_grant || length == 0u64 {
        return Err(-1i32);
    }
    let stream = crate::gamepkg::thp_read_stream_create(
        grant,
        start,
        length,
        THP_CHUNK_BYTES,
        3u32,
        name,
    )?;
    let mut bytes: Vec<u8> = Vec::with_capacity(length as usize);
    loop {
        let chunk = crate::gamepkg::thp_read_chunk(
            stream,
            THP_CHUNK_BYTES,
            THP_CHUNK_HEADER_BYTES + THP_CHUNK_BYTES,
        );
        match chunk {
            Ok(value) => {
                if value.offset != (start + bytes.len() as u64) {
                    let _ = crate::gamepkg::thp_read_release(stream);
                    return Err(-3i32);
                }
                bytes.extend_from_slice(&value.bytes);
            }
            Err(code) => {
                let _ = crate::gamepkg::thp_read_release(stream);
                return Err(code);
            }
        }
        match crate::gamepkg::thp_read_status(stream) {
            Ok(status) => {
                if status.consumed >= status.total && status.flags & 4u32 != 0u32 {
                    break;
                }
            }
            Err(code) => {
                let _ = crate::gamepkg::thp_read_release(stream);
                return Err(code);
            }
        }
    }
    crate::gamepkg::thp_read_release(stream)?;
    Ok(bytes)
}

fn font_shape(value: u8) -> [u8; 7usize] {
    let c = if value >= b'a' && value <= b'z' {
        value - 32u8
    } else {
        value
    };
    let rows = match c {
        b'A' => [2u8, 5u8, 7u8, 5u8, 5u8],
        b'B' => [6u8, 5u8, 6u8, 5u8, 6u8],
        b'C' => [3u8, 4u8, 4u8, 4u8, 3u8],
        b'D' => [6u8, 5u8, 5u8, 5u8, 6u8],
        b'E' => [7u8, 4u8, 6u8, 4u8, 7u8],
        b'F' => [7u8, 4u8, 6u8, 4u8, 4u8],
        b'G' => [3u8, 4u8, 5u8, 5u8, 3u8],
        b'H' => [5u8, 5u8, 7u8, 5u8, 5u8],
        b'I' => [7u8, 2u8, 2u8, 2u8, 7u8],
        b'J' => [1u8, 1u8, 1u8, 5u8, 2u8],
        b'K' => [5u8, 5u8, 6u8, 5u8, 5u8],
        b'L' => [4u8, 4u8, 4u8, 4u8, 7u8],
        b'M' => [5u8, 7u8, 7u8, 5u8, 5u8],
        b'N' => [5u8, 7u8, 7u8, 7u8, 5u8],
        b'O' => [2u8, 5u8, 5u8, 5u8, 2u8],
        b'P' => [6u8, 5u8, 6u8, 4u8, 4u8],
        b'Q' => [2u8, 5u8, 5u8, 7u8, 3u8],
        b'R' => [6u8, 5u8, 6u8, 5u8, 5u8],
        b'S' => [3u8, 4u8, 2u8, 1u8, 6u8],
        b'T' => [7u8, 2u8, 2u8, 2u8, 2u8],
        b'U' => [5u8, 5u8, 5u8, 5u8, 7u8],
        b'V' => [5u8, 5u8, 5u8, 5u8, 2u8],
        b'W' => [5u8, 5u8, 7u8, 7u8, 5u8],
        b'X' => [5u8, 5u8, 2u8, 5u8, 5u8],
        b'Y' => [5u8, 5u8, 2u8, 2u8, 2u8],
        b'Z' => [7u8, 1u8, 2u8, 4u8, 7u8],
        b'0' => [7u8, 5u8, 5u8, 5u8, 7u8],
        b'1' => [2u8, 6u8, 2u8, 2u8, 7u8],
        b'2' => [6u8, 1u8, 2u8, 4u8, 7u8],
        b'3' => [6u8, 1u8, 2u8, 1u8, 6u8],
        b'4' => [5u8, 5u8, 7u8, 1u8, 1u8],
        b'5' => [7u8, 4u8, 6u8, 1u8, 6u8],
        b'6' => [3u8, 4u8, 6u8, 5u8, 2u8],
        b'7' => [7u8, 1u8, 2u8, 2u8, 2u8],
        b'8' => [2u8, 5u8, 2u8, 5u8, 2u8],
        b'9' => [2u8, 5u8, 3u8, 1u8, 6u8],
        b'-' => [0u8, 0u8, 7u8, 0u8, 0u8],
        b'/' => [1u8, 1u8, 2u8, 4u8, 4u8],
        b'.' => [0u8, 0u8, 0u8, 0u8, 2u8],
        b':' => [0u8, 2u8, 0u8, 2u8, 0u8],
        b'!' => [2u8, 2u8, 2u8, 0u8, 2u8],
        _ => [0u8, 0u8, 0u8, 0u8, 0u8],
    };
    [
        rows[0usize],
        rows[1usize],
        rows[2usize],
        rows[3usize],
        rows[4usize],
        0u8,
        0u8,
    ]
}

fn font_install() {
    let codes: &[u8] = b" !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";
    let width = FONT_ATLAS_WIDTH;
    let height = FONT_ATLAS_HEIGHT;
    let mut rgba = [0u8; FONT_ATLAS_RGBA_LEN];
    let mut glyphs = [FONT_EMPTY_GLYPH; FONT_CODES_LEN];
    let kerns: [crate::gamepkg::FontKernRecord; 0usize] = [];
    let mut index = 0usize;
    while index < codes.len() {
        let code = codes[index];
        let shape = font_shape(code);
        let glyph_x = (index as u32) * FONT_GLYPH_ADVANCE;
        let mut row = 0usize;
        while row < FONT_GLYPH_H as usize {
            let bits = shape[row];
            let mut column = 0usize;
            while column < FONT_GLYPH_W as usize {
                if bits & (1u8 << ((FONT_GLYPH_W as usize - 1usize - column) as u32)) != 0u8 {
                    let at = ((row as u32 * width + glyph_x + column as u32) * 4u32) as usize;
                    rgba[at] = 255u8;
                    rgba[at + 1usize] = 255u8;
                    rgba[at + 2usize] = 255u8;
                    rgba[at + 3usize] = 255u8;
                }
                column += 1usize;
            }
            row += 1usize;
        }
        glyphs[index] = crate::gamepkg::FontGlyphRecord {
            codepoint: code as u32,
            x: glyph_x,
            y: 0u32,
            w: FONT_GLYPH_W,
            h: FONT_GLYPH_H,
            advance: FONT_GLYPH_ADVANCE,
            bearing_x: 0i32,
            bearing_y: 0i32,
        };
        index += 1usize;
    }
    let atlas = crate::gamepkg::FontAtlas {
        width: width,
        height: height,
        flags: 0u32,
        reserved: 0u32,
        rgba: &rgba,
        glyphs: &glyphs,
        kerns: &kerns,
    };
    match crate::gamepkg::font_atlas_create(&atlas) {
        Ok(font) => {
            if let Some(mut cache) = FONT_CACHE.try_lock() {
                cache.font = font;
                cache.ready = true;
            }
        }
        Err(_) => {
            if let Some(mut cache) = FONT_CACHE.try_lock() {
                cache.font = 0u64;
                cache.ready = false;
            }
        }
    }
}
