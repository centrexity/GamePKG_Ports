pub const FRAMES_PER_LOGO: u32 = 50;
pub const LOGO_COUNT: u8 = 2;
pub const NORMAL_FADEOUT: u32 = 37;
pub const FADE_IN_FRAMES: u32 = 12;
pub const FADE_END_FRAMES: u32 = 13;
pub const FADE_COUNT: usize = 26;
pub const HOST_FRAME_NS: u64 = 16666666u64;
pub const LOGO_TICK_NS: u64 = 33333333u64;

pub struct Boot {
    pub nintendo: u64,
    pub dolby: u64,
    pub fades: Vec<u64>,
    pub logo: u8,
    pub frame: u32,
    pub fadeout: u32,
    pub fadeout_len: u32,
    pub fadeout_step: u32,
    pub running: bool,
}

fn apply_tint(
    bt_decoded: &mut crate::bti::Frame,
    bt_red: u8,
    bt_green: u8,
    bt_blue: u8,
) {
    let mut bt_at = 0usize;
    while bt_at < bt_decoded.pixels.len() {
        let bt_source_red = bt_decoded.pixels[bt_at] as u16;
        let bt_source_green = bt_decoded.pixels[bt_at + 1usize] as u16;
        let bt_source_blue = bt_decoded.pixels[bt_at + 2usize] as u16;
        bt_decoded.pixels[bt_at] = ((bt_source_red * bt_red as u16) / 255u16) as u8;
        bt_decoded.pixels[bt_at + 1usize] =
            ((bt_source_green * bt_green as u16) / 255u16) as u8;
        bt_decoded.pixels[bt_at + 2usize] =
            ((bt_source_blue * bt_blue as u16) / 255u16) as u8;
        bt_at += 4usize;
    }
}

fn load_tinted(
    bt_arc: &[u8],
    bt_name: &[u8],
    bt_red: u8,
    bt_green: u8,
    bt_blue: u8,
) -> std::result::Result<u64, i32> {
    let bt_data = match crate::rarc::extract(bt_arc, b"nintendo", bt_name, 1048576usize) {
        Ok(bt_value) => bt_value,
        Err(_) => crate::rarc::extract_named_anywhere(bt_arc, bt_name, 1048576usize)?,
    };
    let mut bt_decoded = crate::bti::decode(&bt_data)?;
    if bt_decoded.width == 0usize || bt_decoded.height == 0usize {
        return Err(-5);
    }
    apply_tint(&mut bt_decoded, bt_red, bt_green, bt_blue);
    crate::gamepkg::image_create(
        bt_decoded.width as u32,
        bt_decoded.height as u32,
        &bt_decoded.pixels,
    )
}

pub fn fade_step_alpha(bt_step: u32) -> u8 {
    if bt_step <= FADE_IN_FRAMES {
        return (255u32 - (bt_step * 255u32) / FADE_END_FRAMES) as u8;
    }
    ((bt_step - FADE_IN_FRAMES) * 255u32 / FADE_END_FRAMES) as u8
}

pub fn create(
    img: &mut crate::image::Image,
    table: &crate::fst::Fst,
) -> std::result::Result<Boot, i32> {
    let bt_packed = crate::assets::read_all(img, table, b"/data/nintendo.szs", 16777216u64)?;
    let bt_arc = match crate::yaz0::decode(&bt_packed, 67108864usize) {
        Ok(bt_value) => bt_value,
        Err(_) => {
            if bt_packed.len() >= 4usize
                && bt_packed[0usize] == b'R'
                && bt_packed[1usize] == b'A'
                && bt_packed[2usize] == b'R'
                && bt_packed[3usize] == b'C'
            {
                bt_packed
            } else {
                return Err(-5);
            }
        }
    };
    let bt_nintendo = load_tinted(
        &bt_arc,
        b"nintendo_376x104.bti",
        220u8,
        0u8,
        0u8,
    )?;
    let bt_dolby = load_tinted(&bt_arc, b"title_dolby_mark.bti", 255u8, 255u8, 255u8)?;
    let mut bt_fades: Vec<u64> = Vec::with_capacity(FADE_COUNT);
    bt_fades.resize(FADE_COUNT, 0u64);
    let mut bt_index = 0usize;
    while bt_index < FADE_COUNT {
        let bt_alpha = fade_step_alpha(bt_index as u32);
        let bt_pixel = [0u8, 0u8, 0u8, bt_alpha];
        bt_fades[bt_index] = crate::gamepkg::image_create(1u32, 1u32, &bt_pixel)?;
        bt_index += 1usize;
    }
    Ok(Boot {
        nintendo: bt_nintendo,
        dolby: bt_dolby,
        fades: bt_fades,
        logo: 0u8,
        frame: 0u32,
        fadeout: NORMAL_FADEOUT,
        fadeout_len: FADE_END_FRAMES,
        fadeout_step: 1u32,
        running: true,
    })
}

pub fn release(bt_boot: &Boot) {
    let _ = crate::gamepkg::image_release(bt_boot.nintendo);
    let _ = crate::gamepkg::image_release(bt_boot.dolby);
    let mut bt_index = 0usize;
    while bt_index < bt_boot.fades.len() {
        let _ = crate::gamepkg::image_release(bt_boot.fades[bt_index]);
        bt_index += 1usize;
    }
}

pub fn fade_image_index(bt_boot: &Boot) -> usize {
    let bt_frame = bt_boot.frame;
    if bt_frame >= bt_boot.fadeout && bt_frame < bt_boot.fadeout + bt_boot.fadeout_len {
        let bt_step = bt_boot.fadeout_step + (bt_frame - bt_boot.fadeout);
        if bt_step > FADE_END_FRAMES {
            return FADE_COUNT - 1usize;
        }
        return FADE_IN_FRAMES as usize + bt_step as usize;
    }
    if bt_frame < FADE_IN_FRAMES {
        return bt_frame as usize;
    }
    FADE_COUNT
}

pub fn alpha_at(bt_boot: &Boot) -> u8 {
    let bt_index = fade_image_index(bt_boot);
    if bt_index >= FADE_COUNT {
        return 0u8;
    }
    fade_step_alpha(bt_index as u32)
}

fn finish_logo(bt_boot: &mut Boot) {
    bt_boot.frame = 0u32;
    bt_boot.fadeout = NORMAL_FADEOUT;
    bt_boot.fadeout_len = FADE_END_FRAMES;
    bt_boot.fadeout_step = 1u32;
    if bt_boot.logo + 1u8 < LOGO_COUNT {
        bt_boot.logo += 1u8;
        return;
    }
    bt_boot.logo = LOGO_COUNT;
    bt_boot.running = false;
}

pub fn tick(bt_boot: &mut Boot) {
    if !bt_boot.running {
        return;
    }
    let bt_next = bt_boot.frame + 1u32;
    if bt_next >= bt_boot.fadeout + bt_boot.fadeout_len {
        finish_logo(bt_boot);
        return;
    }
    bt_boot.frame = bt_next;
}

pub fn request_skip(bt_boot: &mut Boot) {
    if !bt_boot.running {
        return;
    }
    if bt_boot.frame >= bt_boot.fadeout {
        return;
    }
    if bt_boot.frame < FADE_IN_FRAMES {
        bt_boot.fadeout_step = FADE_END_FRAMES - bt_boot.frame;
        bt_boot.fadeout_len = bt_boot.frame + 1u32;
    } else {
        bt_boot.fadeout_step = 1u32;
        bt_boot.fadeout_len = FADE_END_FRAMES;
    }
    bt_boot.fadeout = bt_boot.frame;
}

fn any_pushed(bt_actions: &crate::controls::Actions) -> bool {
    bt_actions.left
        || bt_actions.right
        || bt_actions.forward
        || bt_actions.back
        || bt_actions.jump
        || bt_actions.action
        || bt_actions.cycle
        || bt_actions.page
        || bt_actions.details
        || bt_actions.pause
        || bt_actions.restart
        || bt_actions.start
        || bt_actions.stats
}

fn logo_rect(
    bt_x: i32,
    bt_y: i32,
    bt_width: i32,
    bt_height: i32,
    bt_view_width: i32,
    bt_view_height: i32,
) -> [i32; 4] {
    let bt_left = bt_x * bt_view_width / 640i32;
    let bt_top = (bt_y + 5i32) * bt_view_height / 490i32;
    let bt_right = (bt_x + bt_width) * bt_view_width / 640i32;
    let bt_bottom = (bt_y + bt_height + 5i32) * bt_view_height / 490i32;
    [
        bt_left,
        bt_top,
        bt_right - bt_left,
        bt_bottom - bt_top,
    ]
}

pub fn draw(
    bt_frame: &mut crate::render::Frame,
    bt_boot: &Boot,
    bt_palette: &crate::render::Palette,
    bt_width: i32,
    bt_height: i32,
) {
    crate::render::rect(bt_frame, bt_palette.black, 0i32, 0i32, bt_width, bt_height);
    let bt_handle = if bt_boot.logo == 0u8 {
        bt_boot.nintendo
    } else if bt_boot.logo == 1u8 {
        bt_boot.dolby
    } else {
        0u64
    };
    if bt_handle != 0u64 {
        let bt_area = if bt_boot.logo == 0u8 {
            logo_rect(133i32, 170i32, 376i32, 104i32, bt_width, bt_height)
        } else {
            logo_rect(254i32, 201i32, 150i32, 70i32, bt_width, bt_height)
        };
        if bt_area[2usize] > 0i32 && bt_area[3usize] > 0i32 {
            crate::render::rect(
                bt_frame,
                bt_handle,
                bt_area[0usize],
                bt_area[1usize],
                bt_area[2usize],
                bt_area[3usize],
            );
        }
    }
    let bt_fade = fade_image_index(bt_boot);
    if bt_fade < bt_boot.fades.len() {
        crate::render::rect(
            bt_frame,
            bt_boot.fades[bt_fade],
            0i32,
            0i32,
            bt_width,
            bt_height,
        );
    }
}

fn wait_host_frame(bt_now: u64, bt_generation: u64) -> std::result::Result<(), i32> {
    let bt_deadline = bt_now + HOST_FRAME_NS;
    let mut bt_observed = bt_generation;
    loop {
        match crate::gamepkg::wait_until(bt_deadline, bt_observed) {
            Ok((bt_time, bt_next_generation, _reason)) => {
                if bt_time >= bt_deadline {
                    return Ok(());
                }
                bt_observed = bt_next_generation;
            }
            Err(-4) => return Ok(()),
            Err(bt_code) => return Err(bt_code),
        }
    }
}

pub fn play(
    bt_boot: &mut Boot,
    bt_controls: &mut crate::controls::Controls,
    bt_sfx: &mut crate::sound::Sfx,
    bt_palette: &crate::render::Palette,
) -> i32 {
    let mut bt_started = false;
    let mut bt_chime = false;
    let mut bt_tick_deadline = 0u64;
    loop {
        let bt_state = match crate::gamepkg::window_state() {
            Ok(bt_value) => bt_value,
            Err(-4) => return -4,
            Err(bt_code) => return bt_code,
        };
        if bt_state.closed {
            return -4;
        }
        let (bt_now, bt_generation) = match crate::gamepkg::monotonic() {
            Ok(bt_value) => bt_value,
            Err(bt_code) => return bt_code,
        };
        if !bt_started {
            bt_tick_deadline = bt_now + LOGO_TICK_NS;
            bt_started = true;
        }
        let bt_actions = match crate::controls::sample(
            bt_controls,
            bt_state.width,
            bt_state.height,
        ) {
            Ok(bt_value) => bt_value,
            Err(-4) => return -4,
            Err(bt_code) => return bt_code,
        };
        if bt_actions.fullscreen {
            let _ = crate::gamepkg::fullscreen(!bt_state.fullscreen);
        }
        if bt_actions.exit {
            return -4;
        }
        if !bt_chime
            && bt_boot.logo == 0u8
            && bt_boot.frame == FADE_END_FRAMES + 1u32
            && bt_boot.fadeout == NORMAL_FADEOUT
        {
            crate::sound::sfx_trigger(bt_sfx, crate::sound::SFX_MV_CHAO);
            bt_chime = true;
        }
        crate::sound::sfx_tick(bt_sfx);
        if any_pushed(&bt_actions) {
            request_skip(bt_boot);
        }
        let mut bt_frame = crate::render::begin();
        draw(
            &mut bt_frame,
            bt_boot,
            bt_palette,
            bt_state.width as i32,
            bt_state.height as i32,
        );
        if crate::render::present(&bt_frame).is_err() {
            return -3;
        }
        match wait_host_frame(bt_now, bt_generation) {
            Ok(()) => {}
            Err(bt_code) => return bt_code,
        }
        let (bt_after, _generation) = match crate::gamepkg::monotonic() {
            Ok(bt_value) => bt_value,
            Err(bt_code) => return bt_code,
        };
        if bt_after >= bt_tick_deadline {
            tick(bt_boot);
            bt_tick_deadline = bt_after + LOGO_TICK_NS;
            while bt_tick_deadline <= bt_after {
                bt_tick_deadline = bt_after + LOGO_TICK_NS;
                tick(bt_boot);
            }
        }
        if !bt_boot.running {
            return 0;
        }
    }
}
