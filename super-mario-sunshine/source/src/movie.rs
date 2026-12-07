// Source-side THP playback for retail movie 9 (Entrance) and movie 1
// (openingA). The decoder is pure Rust and presentation uses only the generic
// image and PCM stream services already exposed by GamePKG.

pub const MOVIE_OPENING: u8 = 1u8;
pub const MOVIE_ENTRANCE: u8 = 9u8;

pub const MOVIE_STATE_FADE_IN: u8 = 0u8;
pub const MOVIE_STATE_PLAYING: u8 = 1u8;
pub const MOVIE_STATE_FADE_OUT: u8 = 2u8;

pub const MOVIE_FADE_STEPS: u32 = 30u32;
pub const MOVIE_AUDIO_RATE: u32 = 32000u32;
pub const MOVIE_AUDIO_QUEUE: u32 = 16384u32;
pub const MOVIE_AUDIO_TARGET: u64 = 8192u64;

const MOVIE_HOST_FRAME_NS: u64 = 16666666u64;
const MOVIE_HOST_CATCHUP_TICKS: u64 = 2u64;
const MOVIE_MARK_X: i32 = 160i32;
const MOVIE_MARK_Y: i32 = 205i32;
const MOVIE_MARK_W: i32 = 320i32;
const MOVIE_MARK_H: i32 = 32i32;

const MOVIE_MARK_PATH: [(f32, f32, i32); 27usize] = [
    (49.0f32, 277.0f32, 0i32),
    (20.0f32, 294.0f32, 1i32),
    (22.0f32, 234.0f32, 1i32),
    (50.0f32, 175.0f32, 1i32),
    (110.0f32, 112.0f32, 1i32),
    (128.0f32, 106.0f32, 1i32),
    (138.0f32, 110.0f32, 1i32),
    (134.0f32, 113.0f32, 1i32),
    (135.0f32, 128.0f32, 1i32),
    (117.0f32, 166.0f32, 1i32),
    (119.0f32, 201.0f32, 1i32),
    (129.0f32, 229.0f32, 1i32),
    (140.0f32, 219.0f32, 1i32),
    (149.0f32, 172.0f32, 1i32),
    (178.0f32, 137.0f32, 1i32),
    (192.0f32, 114.0f32, 1i32),
    (216.0f32, 104.0f32, 1i32),
    (227.0f32, 109.0f32, 1i32),
    (224.0f32, 130.0f32, 1i32),
    (183.0f32, 265.0f32, 3i32),
    (161.0f32, 18.0f32, 0i32),
    (161.0f32, 18.01f32, 8i32),
    (141.0f32, 79.0f32, 3i32),
    (255.0f32, 3.0f32, 0i32),
    (255.0f32, 3.01f32, 8i32),
    (220.0f32, 71.0f32, 4i32),
    (-1.0f32, -1.0f32, -1i32),
];

pub struct Movie {
    pub movie: u8,
    pub state: u8,
    pub running: bool,
    pub frame_index: u32,
    pub audio_index: u32,
    pub fade_step: u32,
    pub play_started: bool,
    pub mark_step: u32,
    pub mark_timer: u32,
    pub mark_path: usize,
    pub mark_count: usize,
    pub mark_bx: f32,
    pub mark_by: f32,
    pub mark_alpha: u8,
    pub mark_drawn_alpha: u8,
    pub mark_se_done: bool,
    pub skip_armed: bool,
    pub audio_gain: u32,
    pub audio_track: usize,
    pub audio_submitted: u32,
    pub audio_decoded: u32,
    pub pal: bool,
    pub sound_mode: u8,
    pub next_deadline: u64,
    pub retrace: i32,
    pub previous_count: i32,
    pub image: u64,
    pub mark_handle: u64,
    pub stream: u64,
    pub channels: usize,
    pub mark_pixels: Vec<u8>,
    pub mark_width: u32,
    pub mark_height: u32,
    pub pen_pixels: Vec<u8>,
    pub pen_width: u32,
    pub pen_height: u32,
    pub pen_ink: u64,
    pub fades: Vec<u64>,
    pub data: crate::thp::ThpMovie,
    pub pcm: crate::thp_audio::ThpPcmCursor,
}

pub fn fade_alpha(mv_step: u32, mv_fadeout: bool) -> u8 {
    let mv_denominator = MOVIE_FADE_STEPS + 1u32;
    if mv_step >= MOVIE_FADE_STEPS {
        if mv_fadeout {
            return 255u8;
        }
        return 0u8;
    }
    if mv_fadeout {
        return ((mv_step * 255u32) / mv_denominator) as u8;
    }
    (255u32 - (mv_step * 255u32) / mv_denominator) as u8
}

// Retail PlayControl only pops a video frame when
// curVideoNumber - curAudioNumber <= 1 while audio exists.
pub fn movie_audio_gap_allows_video(mv_video: u32, mv_audio: u32) -> bool {
    mv_video.saturating_sub(mv_audio) <= 1u32
}

fn movie_count_next(mv_current: u32, mv_total: u32) -> u32 {
    if mv_current >= mv_total {
        mv_total
    } else {
        mv_current + 1u32
    }
}

// Keep the host frame baseline instead of restarting the deadline from a
// lagging "now"; only resynchronize after more than the bounded catch-up.
pub fn movie_next_deadline(mv_deadline: u64, mv_now: u64) -> u64 {
    let mv_next = mv_deadline.saturating_add(MOVIE_HOST_FRAME_NS);
    if mv_now > mv_next {
        let mv_late = (mv_now - mv_next) / MOVIE_HOST_FRAME_NS;
        if mv_late > MOVIE_HOST_CATCHUP_TICKS {
            return mv_now.saturating_add(MOVIE_HOST_FRAME_NS);
        }
    }
    mv_next
}

fn movie_has_audio(mv_movie: &Movie) -> bool {
    mv_movie.stream != 0u64
        && mv_movie.channels > 0usize
        && mv_movie.data.header.snd_num_tracks > 0u32
}

fn movie_path(mv_id: u8) -> &'static [u8] {
    if mv_id == MOVIE_ENTRANCE {
        b"/data/Entrance.thp"
    } else {
        b"/data/openingA.thp"
    }
}

fn movie_read(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    mv_id: u8,
) -> std::result::Result<Vec<u8>, i32> {
    let mv_path = movie_path(mv_id);
    let mv_primary = crate::assets::read_all(img, table, mv_path, 268435456u64);
    match mv_primary {
        Ok(mv_value) => Ok(mv_value),
        Err(_) => crate::assets::read_all(
            img,
            table,
            b"/data/EX128x144_q0.thp",
            268435456u64,
        ),
    }
}

fn movie_bti_pixels(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    mv_path: &[u8],
) -> std::result::Result<(Vec<u8>, u32, u32), i32> {
    let mv_packed = crate::assets::read_all(img, table, mv_path, 1048576u64)?;
    let mv_frame = crate::bti::decode(&mv_packed)?;
    Ok((mv_frame.pixels, mv_frame.width as u32, mv_frame.height as u32))
}

fn movie_average_ink(mv_pixels: &[u8]) -> u64 {
    let mut mv_red = 0u32;
    let mut mv_green = 0u32;
    let mut mv_blue = 0u32;
    let mut mv_count = 0u32;
    let mut mv_at = 0usize;
    while mv_at + 3usize < mv_pixels.len() {
        mv_red += mv_pixels[mv_at] as u32;
        mv_green += mv_pixels[mv_at + 1usize] as u32;
        mv_blue += mv_pixels[mv_at + 2usize] as u32;
        mv_count += 1u32;
        mv_at += 4usize;
    }
    if mv_count == 0u32 {
        return crate::gamepkg::image_create(1u32, 1u32, &[232u8, 72u8, 64u8, 255u8])
            .unwrap_or(0u64);
    }
    let mv_r = (mv_red / mv_count) as u8;
    let mv_g = (mv_green / mv_count) as u8;
    let mv_b = (mv_blue / mv_count) as u8;
    crate::gamepkg::image_create(1u32, 1u32, &[mv_r, mv_g, mv_b, 255u8]).unwrap_or(0u64)
}

pub fn create(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    mv_id: u8,
) -> std::result::Result<Movie, i32> {
    movie_create_with_region(img, table, mv_id, false, 0u8)
}

pub fn movie_create_with_region(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
    mv_id: u8,
    mv_pal: bool,
    mv_sound_mode: u8,
) -> std::result::Result<Movie, i32> {
    let mv_bytes = movie_read(img, table, mv_id)?;
    let mv_data = crate::thp::ThpMovie::thp_movie_from_bytes(&mv_bytes)?;
    let mv_audio_track = if mv_data.header.snd_num_tracks >= 2u32 && mv_sound_mode == 2u8 {
        1usize
    } else {
        0usize
    };
    let mut mv_fades: Vec<u64> = Vec::with_capacity(64usize);
    let mv_fade_count = MOVIE_FADE_STEPS as usize + 1usize;
    mv_fades.resize(mv_fade_count * 2usize, 0u64);
    let mut mv_index = 0usize;
    while mv_index < mv_fade_count {
        let mv_alpha = fade_alpha(mv_index as u32, false);
        let mv_pixel = [0u8, 0u8, 0u8, mv_alpha];
        mv_fades[mv_index] = crate::gamepkg::image_create(1u32, 1u32, &mv_pixel)?;
        mv_index += 1usize;
    }
    while mv_index < mv_fade_count * 2usize {
        let mv_alpha = fade_alpha((mv_index - mv_fade_count) as u32, true);
        let mv_pixel = [0u8, 0u8, 0u8, mv_alpha];
        mv_fades[mv_index] = crate::gamepkg::image_create(1u32, 1u32, &mv_pixel)?;
        mv_index += 1usize;
    }
    let mut mv_mark_pixels: Vec<u8> = Vec::new();
    let mut mv_mark_width = 0u32;
    let mut mv_mark_height = 0u32;
    let mut mv_pen_pixels: Vec<u8> = Vec::new();
    let mut mv_pen_width = 0u32;
    let mut mv_pen_height = 0u32;
    let mut mv_pen_ink = 0u64;
    if mv_id == MOVIE_ENTRANCE {
        match movie_bti_pixels(img, table, b"/data/title_mini.bti") {
            Ok((mv_pixels, mv_width, mv_height)) => {
                mv_mark_pixels = mv_pixels;
                mv_mark_width = mv_width;
                mv_mark_height = mv_height;
            }
            Err(_) => {}
        }
        match movie_bti_pixels(img, table, b"/data/wipe_m_mark.bti") {
            Ok((mv_pixels, mv_width, mv_height)) => {
                mv_pen_ink = movie_average_ink(&mv_pixels);
                mv_pen_pixels = mv_pixels;
                mv_pen_width = mv_width;
                mv_pen_height = mv_height;
            }
            Err(_) => {
                mv_pen_ink = movie_average_ink(&[]);
            }
        }
    }
    let mv_pcm = crate::thp_audio::ThpPcmCursor::thp_new(mv_data.header.channels);
    Ok(Movie {
        movie: mv_id,
        state: MOVIE_STATE_FADE_IN,
        running: true,
        frame_index: 0u32,
        audio_index: 0u32,
        fade_step: 0u32,
        play_started: false,
        mark_step: 0u32,
        mark_timer: 0u32,
        mark_path: 0usize,
        mark_count: 0usize,
        mark_bx: 0.0f32,
        mark_by: 0.0f32,
        mark_alpha: 0u8,
        mark_drawn_alpha: 255u8,
        mark_se_done: false,
        skip_armed: false,
        audio_gain: 128u32,
        audio_track: mv_audio_track,
        audio_submitted: 0u32,
        audio_decoded: 0u32,
        pal: mv_pal,
        sound_mode: mv_sound_mode,
        next_deadline: 0u64,
        retrace: -1i32,
        previous_count: 0i32,
        image: 0u64,
        mark_handle: 0u64,
        stream: 0u64,
        channels: mv_data.header.channels,
        mark_pixels: mv_mark_pixels,
        mark_width: mv_mark_width,
        mark_height: mv_mark_height,
        pen_pixels: mv_pen_pixels,
        pen_width: mv_pen_width,
        pen_height: mv_pen_height,
        pen_ink: mv_pen_ink,
        fades: mv_fades,
        data: mv_data,
        pcm: mv_pcm,
    })
}

pub fn release(mv_movie: &Movie) {
    crate::host_v2::disc_stream_pause(true, 0u32);
    if mv_movie.image != 0u64 {
        let _ = crate::gamepkg::image_release(mv_movie.image);
    }
    if mv_movie.mark_handle != 0u64 {
        let _ = crate::gamepkg::image_release(mv_movie.mark_handle);
    }
    if mv_movie.pen_ink != 0u64 {
        let _ = crate::gamepkg::image_release(mv_movie.pen_ink);
    }
    if mv_movie.stream != 0u64 {
        let _ = crate::gamepkg::audio_stream_release(mv_movie.stream);
    }
    let mut mv_index = 0usize;
    while mv_index < mv_movie.fades.len() {
        let _ = crate::gamepkg::image_release(mv_movie.fades[mv_index]);
        mv_index += 1usize;
    }
}

fn refresh_mark_image(mv_movie: &mut Movie) {
    if mv_movie.mark_handle != 0u64 {
        let _ = crate::gamepkg::image_release(mv_movie.mark_handle);
        mv_movie.mark_handle = 0u64;
    }
    mv_movie.mark_drawn_alpha = mv_movie.mark_alpha;
    if mv_movie.mark_pixels.len() == 0usize
        || mv_movie.mark_width == 0u32
        || mv_movie.mark_height == 0u32
    {
        return;
    }
    let mut mv_pixels = mv_movie.mark_pixels.clone();
    let mut mv_at = 3usize;
    while mv_at < mv_pixels.len() {
        let mv_scaled = (mv_pixels[mv_at] as u16 * mv_movie.mark_alpha as u16) / 255u16;
        mv_pixels[mv_at] = mv_scaled as u8;
        mv_at += 4usize;
    }
    match crate::gamepkg::image_create(
        mv_movie.mark_width,
        mv_movie.mark_height,
        &mv_pixels,
    ) {
        Ok(mv_handle) => mv_movie.mark_handle = mv_handle,
        Err(_) => {}
    }
}

fn decode_current_image(mv_movie: &mut Movie) {
    match mv_movie.data.thp_rgba_at(mv_movie.frame_index as usize) {
        Ok(mv_rgba) => {
            match crate::gamepkg::image_create(
                mv_movie.data.header.width as u32,
                mv_movie.data.header.height as u32,
                &mv_rgba,
            ) {
                Ok(mv_handle) => {
                    if mv_movie.image != 0u64 {
                        let _ = crate::gamepkg::image_release(mv_movie.image);
                    }
                    mv_movie.image = mv_handle;
                }
                Err(_) => {}
            }
        }
        Err(_) => {}
    }
}

fn start_playback(mv_movie: &mut Movie) {
    if mv_movie.play_started {
        return;
    }
    mv_movie.play_started = true;
    crate::host_v2::disc_stream_pause(false, 0u32);
    mv_movie.state = MOVIE_STATE_FADE_IN;
    mv_movie.fade_step = 0u32;
    mv_movie.frame_index = 0u32;
    mv_movie.audio_index = 0u32;
    mv_movie.skip_armed = false;
    mv_movie.audio_gain = 128u32;
    mv_movie.audio_submitted = 0u32;
    mv_movie.audio_decoded = 0u32;
    mv_movie.next_deadline = 0u64;
    mv_movie.retrace = -1i32;
    mv_movie.previous_count = 0i32;
    decode_current_image(mv_movie);
    let mv_layout = if mv_movie.channels > 1usize { 1u32 } else { 0u32 };
    match crate::gamepkg::audio_stream_create_with_rate(
        MOVIE_AUDIO_RATE,
        mv_layout,
        MOVIE_AUDIO_QUEUE,
    ) {
        Ok(mv_stream) => {
            if crate::gamepkg::audio_stream_control(mv_stream, 1u32).is_ok()
                && crate::gamepkg::audio_stream_gain(mv_stream, 128u32).is_ok()
            {
                mv_movie.stream = mv_stream;
            } else {
                let _ = crate::gamepkg::audio_stream_release(mv_stream);
            }
        }
        Err(_) => {}
    }
    submit_audio(mv_movie);
}

fn mark_advance(mv_movie: &mut Movie) {
    if mv_movie.mark_step == 0u32 {
        mv_movie.mark_step = 1u32;
        mv_movie.mark_timer = 0x100u32;
        mv_movie.mark_path = 0usize;
        mv_movie.mark_count = 0usize;
        mv_movie.mark_alpha = 0u8;
        return;
    }
    if mv_movie.mark_step == 1u32 {
        if mv_movie.mark_timer <= 0xc0u32 {
            mv_movie.mark_alpha = 255u8;
        } else {
            mv_movie.mark_alpha = (((0x100u32 - mv_movie.mark_timer) * 4u32) & 0xfcu32) as u8;
        }
        mv_movie.mark_timer = mv_movie.mark_timer.saturating_sub(4u32);
        if mv_movie.mark_timer == 0u32 {
            mv_movie.mark_step = 2u32;
        }
        return;
    }
    if mv_movie.mark_step == 2u32 {
        if mv_movie.mark_path >= MOVIE_MARK_PATH.len() {
            mv_movie.mark_step = 8u32;
            return;
        }
        let mv_wait = MOVIE_MARK_PATH[mv_movie.mark_path].2;
        if mv_wait == -1i32 {
            mv_movie.mark_step = 4u32;
            return;
        }
        if mv_wait == 0i32 {
            mv_movie.mark_bx = MOVIE_MARK_PATH[mv_movie.mark_path].0;
            mv_movie.mark_by = MOVIE_MARK_PATH[mv_movie.mark_path].1;
            mv_movie.mark_path += 1usize;
            mv_movie.mark_count += 1usize;
        }
        if mv_movie.mark_path < MOVIE_MARK_PATH.len() {
            let mv_next_wait = MOVIE_MARK_PATH[mv_movie.mark_path].2;
            if mv_next_wait > 0i32 {
                mv_movie.mark_timer = mv_next_wait as u32;
            } else {
                mv_movie.mark_timer = 1u32;
            }
        }
        mv_movie.mark_alpha = 255u8;
        mv_movie.mark_step = 3u32;
        return;
    }
    if mv_movie.mark_step == 3u32 {
        mv_movie.mark_timer = mv_movie.mark_timer.saturating_sub(1u32);
        if mv_movie.mark_timer == 0u32 {
            if mv_movie.mark_path < MOVIE_MARK_PATH.len() {
                mv_movie.mark_bx = MOVIE_MARK_PATH[mv_movie.mark_path].0;
                mv_movie.mark_by = MOVIE_MARK_PATH[mv_movie.mark_path].1;
                mv_movie.mark_path += 1usize;
            }
            mv_movie.mark_count += 1usize;
            mv_movie.mark_step = 2u32;
        }
        return;
    }
    if mv_movie.mark_step == 4u32 {
        mv_movie.mark_timer = 5u32;
        mv_movie.mark_step = 5u32;
        return;
    }
    if mv_movie.mark_step == 5u32 {
        mv_movie.mark_timer = mv_movie.mark_timer.saturating_sub(1u32);
        if mv_movie.mark_timer == 0u32 {
            mv_movie.mark_timer = 0xffu32;
            mv_movie.mark_step = 6u32;
        }
        return;
    }
    if mv_movie.mark_step == 6u32 {
        mv_movie.mark_timer = mv_movie.mark_timer.saturating_sub(4u32);
        if mv_movie.mark_timer > 0xc0u32 {
            mv_movie.mark_alpha = 255u8;
        } else {
            let mv_scaled = (mv_movie.mark_timer * 1328u32) / 1000u32;
            mv_movie.mark_alpha = if mv_scaled > 255u32 {
                255u8
            } else {
                mv_scaled as u8
            };
        }
        if mv_movie.mark_timer == 0u32 {
            mv_movie.mark_timer = 25u32;
            mv_movie.mark_step = 7u32;
        }
        return;
    }
    if mv_movie.mark_step == 7u32 {
        mv_movie.mark_timer = mv_movie.mark_timer.saturating_sub(1u32);
        if mv_movie.mark_timer == 0u32 {
            mv_movie.mark_step = 8u32;
        }
    }
}

fn begin_fadeout(mv_movie: &mut Movie) {
    if mv_movie.state == MOVIE_STATE_FADE_OUT {
        return;
    }
    mv_movie.state = MOVIE_STATE_FADE_OUT;
    mv_movie.fade_step = 0u32;
}

fn submit_audio(mv_movie: &mut Movie) {
    if mv_movie.stream == 0u64 || mv_movie.audio_index >= mv_movie.data.header.frame_total {
        return;
    }
    let mv_status = match crate::gamepkg::audio_stream_status(mv_movie.stream) {
        Ok(mv_value) => mv_value,
        Err(_) => return,
    };
    if mv_status[3usize] > MOVIE_AUDIO_TARGET {
        return;
    }
    let mv_packet = match mv_movie
        .data
        .thp_packet_track(mv_movie.audio_index as usize, mv_movie.audio_track)
    {
        Ok(mv_value) => mv_value,
        Err(_) => {
            mv_movie.audio_decoded =
                movie_count_next(mv_movie.audio_decoded, mv_movie.data.header.frame_total);
            mv_movie.audio_submitted =
                movie_count_next(mv_movie.audio_submitted, mv_movie.data.header.frame_total);
            mv_movie.audio_index =
                movie_count_next(mv_movie.audio_index, mv_movie.data.header.frame_total);
            return;
        }
    };
    let mut mv_consumed = false;
    if mv_packet.audio.len() > 0usize {
        match mv_movie.pcm.thp_pcm_packet(&mv_packet.audio) {
            Ok(mv_samples) => {
                mv_movie.audio_decoded =
                    movie_count_next(mv_movie.audio_decoded, mv_movie.data.header.frame_total);
                let mut mv_scaled: Vec<i16> = Vec::with_capacity(mv_samples.len());
                mv_scaled.resize(mv_samples.len(), 0i16);
                let mut mv_at = 0usize;
                while mv_at < mv_samples.len() {
                    let mv_value = mv_samples[mv_at] as i32 * mv_movie.audio_gain as i32 / 128i32;
                    if mv_value < -32768i32 {
                        mv_scaled[mv_at] = -32768i16;
                    } else if mv_value > 32767i32 {
                        mv_scaled[mv_at] = 32767i16;
                    } else {
                        mv_scaled[mv_at] = mv_value as i16;
                    }
                    mv_at += 1usize;
                }
                let _ = crate::gamepkg::audio_stream_submit(mv_movie.stream, &mv_scaled);
                mv_movie.audio_submitted =
                    movie_count_next(mv_movie.audio_submitted, mv_movie.data.header.frame_total);
                mv_consumed = true;
            }
            Err(_) => {}
        }
    } else {
        mv_movie.audio_decoded =
            movie_count_next(mv_movie.audio_decoded, mv_movie.data.header.frame_total);
        mv_movie.audio_submitted =
            movie_count_next(mv_movie.audio_submitted, mv_movie.data.header.frame_total);
        mv_consumed = true;
    }
    if mv_consumed {
        mv_movie.audio_index = movie_count_next(mv_movie.audio_index, mv_movie.data.header.frame_total);
    }
}

fn advance_video(mv_movie: &mut Movie) {
    mv_movie.retrace += 1i32;
    let mv_count = mv_movie
        .data
        .header
        .thp_frame_advance_count(mv_movie.retrace, mv_movie.pal);
    if mv_count == mv_movie.previous_count {
        return;
    }
    mv_movie.previous_count = mv_count;
    if movie_has_audio(mv_movie)
        && !movie_audio_gap_allows_video(mv_movie.frame_index, mv_movie.audio_submitted)
    {
        submit_audio(mv_movie);
        return;
    }
    mv_movie.frame_index += 1u32;
    if mv_movie.frame_index >= mv_movie.data.header.frame_total {
        begin_fadeout(mv_movie);
        return;
    }
    decode_current_image(mv_movie);
    submit_audio(mv_movie);
}

fn movie_pushed(mv_actions: &crate::controls::Actions) -> bool {
    mv_actions.left
        || mv_actions.right
        || mv_actions.forward
        || mv_actions.back
        || mv_actions.jump
        || mv_actions.action
        || mv_actions.cycle
        || mv_actions.page
        || mv_actions.details
        || mv_actions.pause
        || mv_actions.restart
        || mv_actions.start
}

pub fn tick(
    mv_movie: &mut Movie,
    mv_actions: &crate::controls::Actions,
    mv_sfx: &mut crate::sound::Sfx,
) -> i32 {
    if !mv_movie.running {
        return 0i32;
    }
    if movie_pushed(mv_actions) {
        if mv_movie.skip_armed {
            begin_fadeout(mv_movie);
        }
    } else {
        mv_movie.skip_armed = true;
    }
    if mv_movie.movie == MOVIE_ENTRANCE && !mv_movie.play_started {
        mark_advance(mv_movie);
        if !mv_movie.mark_se_done && mv_movie.mark_step >= 2u32 && mv_movie.mark_step <= 5u32 {
            mv_movie.mark_se_done = true;
            crate::sound::sfx_trigger(mv_sfx, crate::sound::SFX_TITLE_M);
        }
        if mv_movie.mark_step > 6u32
            || (mv_movie.mark_step == 6u32 && mv_movie.mark_timer <= 0xc0u32)
        {
            start_playback(mv_movie);
        }
        if mv_movie.mark_alpha != mv_movie.mark_drawn_alpha {
            refresh_mark_image(mv_movie);
        }
        return 0i32;
    }
    if mv_movie.state == MOVIE_STATE_FADE_IN && mv_movie.play_started {
        mv_movie.fade_step += 1u32;
        if mv_movie.fade_step > MOVIE_FADE_STEPS {
            mv_movie.state = MOVIE_STATE_PLAYING;
        }
        return 0i32;
    }
    if mv_movie.state == MOVIE_STATE_PLAYING {
        advance_video(mv_movie);
        return 0i32;
    }
    if mv_movie.state == MOVIE_STATE_FADE_OUT {
        mv_movie.fade_step += 1u32;
        mv_movie.audio_gain = if mv_movie.fade_step >= MOVIE_FADE_STEPS {
            0u32
        } else {
            128u32 - (mv_movie.fade_step * 128u32) / (MOVIE_FADE_STEPS + 1u32)
        };
        if mv_movie.fade_step > MOVIE_FADE_STEPS {
            mv_movie.running = false;
        }
    }
    0i32
}

fn movie_mark_rect(mv_width: i32, mv_height: i32) -> [i32; 4] {
    let mv_left = MOVIE_MARK_X * mv_width / 640i32;
    let mv_top = MOVIE_MARK_Y * mv_height / 480i32;
    let mv_right = (MOVIE_MARK_X + MOVIE_MARK_W) * mv_width / 640i32;
    let mv_bottom = (MOVIE_MARK_Y + MOVIE_MARK_H) * mv_height / 480i32;
    [mv_left, mv_top, mv_right - mv_left, mv_bottom - mv_top]
}

fn movie_pen_extent(mv_movie: &Movie) -> (f32, f32) {
    let mv_width = if mv_movie.pen_width == 0u32 { 128u32 } else { mv_movie.pen_width };
    let mv_height = if mv_movie.pen_height == 0u32 { 128u32 } else { mv_movie.pen_height };
    (mv_width as f32 / 1.9230769f32, mv_height as f32 / 1.924138f32)
}

fn movie_pen_screen(
    mv_movie: &Movie,
    mv_x: f32,
    mv_y: f32,
    mv_width: i32,
    mv_height: i32,
) -> (i32, i32) {
    let mv_extent = movie_pen_extent(mv_movie);
    let mv_ox = 320.0f32 - mv_extent.0 / 2.0f32;
    let mv_oy = 240.0f32 - mv_extent.1 / 2.0f32 - 32.0f32;
    let mv_lx = (mv_x + mv_ox) * mv_width as f32 / 640.0f32;
    let mv_ly = (mv_y + mv_oy) * mv_height as f32 / 480.0f32;
    (mv_lx as i32, mv_ly as i32)
}

fn movie_pen_segment(
    mv_frame: &mut crate::render::Frame,
    mv_movie: &Movie,
    mv_palette: &crate::render::Palette,
    mv_x1: f32,
    mv_y1: f32,
    mv_x2: f32,
    mv_y2: f32,
    mv_width: i32,
    mv_height: i32,
) {
    if mv_movie.pen_ink == 0u64 || mv_movie.mark_alpha == 0u8 {
        return;
    }
    let mv_dx = mv_x2 - mv_x1;
    let mv_dy = mv_y2 - mv_y1;
    let mv_len_sq = mv_dx * mv_dx + mv_dy * mv_dy;
    if mv_len_sq <= 0.0001f32 {
        return;
    }
    let mv_len = std::primitive::f32::sqrt(mv_len_sq);
    let mv_extent = movie_pen_extent(mv_movie);
    let mv_size = ((mv_extent.0 * 0.16f32 * mv_width as f32 / 640.0f32) as i32) + 1i32;
    let mv_steps = (mv_len / 2.0f32) as i32 + 1i32;
    let mut mv_step = 0i32;
    while mv_step <= mv_steps {
        let mv_t = mv_step as f32 / mv_steps as f32;
        let mv_px = mv_x1 + mv_t * mv_dx;
        let mv_py = mv_y1 + mv_t * mv_dy;
        let mv_point = movie_pen_screen(mv_movie, mv_px, mv_py, mv_width, mv_height);
        crate::render::rect(
            mv_frame,
            mv_movie.pen_ink,
            mv_point.0 - mv_size / 2i32,
            mv_point.1 - mv_size / 2i32,
            mv_size,
            mv_size,
        );
        mv_step += 1i32;
    }
    let _ = mv_palette;
}

fn movie_draw_pen(
    mv_frame: &mut crate::render::Frame,
    mv_movie: &Movie,
    mv_palette: &crate::render::Palette,
    mv_width: i32,
    mv_height: i32,
) {
    let mut mv_index = 0usize;
    while mv_index + 1usize < mv_movie.mark_path && mv_index + 1usize < MOVIE_MARK_PATH.len() {
        let mv_wait = MOVIE_MARK_PATH[mv_index + 1usize].2;
        if mv_wait > 0i32 {
            let mv_dx = MOVIE_MARK_PATH[mv_index + 1usize].0 - MOVIE_MARK_PATH[mv_index].0;
            let mv_dy = MOVIE_MARK_PATH[mv_index + 1usize].1 - MOVIE_MARK_PATH[mv_index].1;
            let mv_len = std::primitive::f32::sqrt(mv_dx * mv_dx + mv_dy * mv_dy);
            if mv_len > 0.0001f32 {
                let mv_nx = mv_dx / mv_len * 6.0f32;
                let mv_ny = mv_dy / mv_len * 6.0f32;
                movie_pen_segment(
                    mv_frame,
                    mv_movie,
                    mv_palette,
                    MOVIE_MARK_PATH[mv_index].0 - mv_nx,
                    MOVIE_MARK_PATH[mv_index].1 - mv_ny,
                    MOVIE_MARK_PATH[mv_index + 1usize].0 + mv_nx,
                    MOVIE_MARK_PATH[mv_index + 1usize].1 + mv_ny,
                    mv_width,
                    mv_height,
                );
            }
        }
        mv_index += 1usize;
    }
    if mv_movie.mark_step == 3u32 && mv_movie.mark_path < MOVIE_MARK_PATH.len() {
        let mv_target = MOVIE_MARK_PATH[mv_movie.mark_path];
        let mv_wait = mv_target.2;
        if mv_wait > 0i32 {
            let mv_t = (mv_wait as f32 - mv_movie.mark_timer as f32) / mv_wait as f32;
            movie_pen_segment(
                mv_frame,
                mv_movie,
                mv_palette,
                mv_movie.mark_bx,
                mv_movie.mark_by,
                mv_movie.mark_bx + mv_t * (mv_target.0 - mv_movie.mark_bx),
                mv_movie.mark_by + mv_t * (mv_target.1 - mv_movie.mark_by),
                mv_width,
                mv_height,
            );
        }
    }
}

pub fn draw(
    mv_frame: &mut crate::render::Frame,
    mv_movie: &Movie,
    mv_palette: &crate::render::Palette,
    mv_width: i32,
    mv_height: i32,
) {
    crate::render::rect(mv_frame, mv_palette.black, 0i32, 0i32, mv_width, mv_height);
    if !mv_movie.play_started && mv_movie.movie == MOVIE_ENTRANCE {
        if mv_movie.mark_handle != 0u64 {
            let mv_area = movie_mark_rect(mv_width, mv_height);
            if mv_area[2usize] > 0i32 && mv_area[3usize] > 0i32 {
                crate::render::rect(
                    mv_frame,
                    mv_movie.mark_handle,
                    mv_area[0usize],
                    mv_area[1usize],
                    mv_area[2usize],
                    mv_area[3usize],
                );
            }
        }
        return;
    }
    if mv_movie.image != 0u64 {
        let mv_left = (mv_width - mv_movie.data.header.width as i32) / 2i32;
        let mv_top = (mv_height - mv_movie.data.header.height as i32) / 2i32;
        crate::render::rect(
            mv_frame,
            mv_movie.image,
            mv_left,
            mv_top,
            mv_movie.data.header.width as i32,
            mv_movie.data.header.height as i32,
        );
    }
    let mv_fade_index = if mv_movie.state == MOVIE_STATE_FADE_OUT {
        let mv_step = mv_movie.fade_step as usize;
        let mv_cap = MOVIE_FADE_STEPS as usize;
        movie_fade_len() + if mv_step > mv_cap { mv_cap } else { mv_step }
    } else if mv_movie.state == MOVIE_STATE_FADE_IN && mv_movie.play_started {
        let mv_step = mv_movie.fade_step as usize;
        let mv_cap = MOVIE_FADE_STEPS as usize;
        if mv_step > mv_cap { mv_cap } else { mv_step }
    } else {
        mv_movie.fades.len()
    };
    if mv_fade_index < mv_movie.fades.len() {
        crate::render::rect(
            mv_frame,
            mv_movie.fades[mv_fade_index],
            0i32,
            0i32,
            mv_width,
            mv_height,
        );
    }
}

fn movie_fade_len() -> usize {
    MOVIE_FADE_STEPS as usize + 1usize
}

fn movie_wait_host_frame(mv_deadline: u64, mv_generation: u64) -> std::result::Result<u64, i32> {
    crate::host_v2::movie_wait_host_frame(mv_deadline, mv_generation)
}

pub fn play(
    mv_movie: &mut Movie,
    mv_controls: &mut crate::controls::Controls,
    mv_sfx: &mut crate::sound::Sfx,
    mv_palette: &crate::render::Palette,
) -> i32 {
    if mv_movie.movie != MOVIE_ENTRANCE {
        start_playback(mv_movie);
    }
    loop {
        let mv_state = match crate::gamepkg::window_state() {
            Ok(mv_value) => mv_value,
            Err(-4i32) => return -4i32,
            Err(mv_code) => return mv_code,
        };
        if mv_state.closed {
            return -4i32;
        }
        let (mv_now, mv_generation) = match crate::gamepkg::monotonic() {
            Ok(mv_value) => mv_value,
            Err(mv_code) => return mv_code,
        };
        if mv_movie.next_deadline == 0u64 {
            mv_movie.next_deadline = mv_now.saturating_add(MOVIE_HOST_FRAME_NS);
        }
        let mut mv_actions = match crate::controls::sample(
            mv_controls,
            mv_state.width,
            mv_state.height,
        ) {
            Ok(mv_value) => mv_value,
            Err(-4i32) => return -4i32,
            Err(mv_code) => return mv_code,
        };
        if mv_actions.fullscreen {
            let _ = crate::gamepkg::fullscreen(!mv_state.fullscreen);
        }
        if mv_actions.exit {
            return -4i32;
        }
        mv_actions.stats = false;
        crate::sound::sfx_tick(mv_sfx);
        let mv_tick_code = tick(mv_movie, &mv_actions, mv_sfx);
        if mv_tick_code != 0i32 {
            return mv_tick_code;
        }
        let mut mv_frame = crate::render::begin();
        draw(
            &mut mv_frame,
            mv_movie,
            mv_palette,
            mv_state.width as i32,
            mv_state.height as i32,
        );
        if crate::render::present(&mv_frame).is_err() {
            return -3i32;
        }
        let mv_observed = match movie_wait_host_frame(mv_movie.next_deadline, mv_generation) {
            Ok(mv_value) => mv_value,
            Err(mv_code) => return mv_code,
        };
        mv_movie.next_deadline = movie_next_deadline(mv_movie.next_deadline, mv_observed);
        if !mv_movie.running {
            return 0i32;
        }
    }
}

fn movie_tick_checked(
    mv_movie: &mut Movie,
    mv_actions: &crate::controls::Actions,
    mv_sfx: &mut crate::sound::Sfx,
) -> std::result::Result<(), i32> {
    let mv_code = tick(mv_movie, mv_actions, mv_sfx);
    if mv_code == 0i32 {
        Ok(())
    } else {
        Err(mv_code)
    }
}
