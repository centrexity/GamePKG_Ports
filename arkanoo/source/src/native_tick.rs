// Port-local 2D adapter for the native service entry. The host retired its
// game_tick adapter; this module provides the same convenience layer as
// ordinary port source on top of the audited GamePKG client frontend.
// Every host binding is called fully qualified: a `use` name enters the
// package-wide function namespace and can collide with game identifiers.
struct TickFrame {
    clear: u32,
    transform: [f32; 3],
    last_tick_us: u64,
    last_tick_counter: u64,
    draws: Vec<TickDraw>,
    clip: Option<[f32; 4]>,
    events: Vec<InputEvent>,
    pointer: [f32; 2],
    pointer_buttons: u32,
    keyboard: [bool; 512],
    touch: Option<(u64, u64)>,
    window_size: [u32; 2],
}

static TICK_FRAME: crate::gamepkg::GameState<TickFrame> = crate::gamepkg::GameState::new(TickFrame {
    clear: 0x000000ff,
    transform: [0.0, 0.0, 1.0],
    last_tick_us: 0,
    last_tick_counter: 0,
    draws: Vec::new(),
    clip: None,
    events: Vec::new(),
    pointer: [0.0; 2],
    pointer_buttons: 0,
    keyboard: [false; 512],
    touch: None,
    window_size: [640, 480],
});

struct TickDraw {
    cached: bool,
    image: u64,
    solid: bool,
    rect: [f32; 4],
    linear: bool,
    clip: Option<[f32; 4]>,
    circle: bool,
    straight: bool,
}

static ASSET_IMAGES: crate::gamepkg::GameState<Vec<(String, u64)>> =
    crate::gamepkg::GameState::new(Vec::new());

fn nt_tick_window_metrics() -> std::result::Result<([u32; 2], u32), i32> {
    let mut reply = [0; 12];
    if crate::gamepkg::call(11, &[], &mut reply)? != 12 {
        return Err(-3);
    }
    Ok(([nt_u32_at(&reply, 0), nt_u32_at(&reply, 4)], nt_u32_at(&reply, 8)))
}

pub fn nt_tick_window() -> std::result::Result<Option<[u32; 2]>, i32> {
    let (size, flags) = nt_tick_window_metrics()?;
    if flags & 4 != 0 {
        return Ok(None);
    }
    let clock = crate::gamepkg::local_performance_sample()?;
    let seconds = clock.counter / clock.frequency;
    let fraction = (clock.counter % clock.frequency) as f64 / clock.frequency as f64;
    let now_us = seconds
        .saturating_mul(1_000_000)
        .saturating_add((fraction * 1_000_000.0) as u64);
    let scale_value = (size[0] as f32 / 640.0).min(size[1] as f32 / 480.0);
    let mut frame = TICK_FRAME.try_lock().ok_or(-3)?;
    frame.window_size = size;
    frame.last_tick_us = now_us;
    frame.last_tick_counter = clock.counter;
    frame.transform = [
        (size[0] as f32 - 640.0 * scale_value) / 2.0,
        (size[1] as f32 - 480.0 * scale_value) / 2.0,
        scale_value,
    ];
    Ok(Some(size))
}

pub fn nt_frame_time_us() -> u64 {
    match TICK_FRAME.try_lock() {
        Some(frame) => frame.last_tick_us,
        None => 0,
    }
}

pub fn nt_window_size() -> Option<[u32; 2]> {
    let (size, flags) = nt_tick_window_metrics().ok()?;
    if flags & 4 != 0 || size.contains(&0) {
        return None;
    }
    Some(size)
}

pub fn nt_window_fullscreen() -> Option<bool> {
    let (_, flags) = nt_tick_window_metrics().ok()?;
    (flags & 4 == 0).then_some(flags & 1 != 0)
}

pub fn nt_audio_submit_stereo(samples: &[i16]) -> bool {
    samples.len() <= 1600 && crate::gamepkg::audio(samples, 2).is_ok()
}

pub struct InputEvent { pub kind: u32, pub x: f32, pub y: f32, pub code: u32 }
impl Copy for InputEvent {  }
impl Clone for InputEvent { fn clone(&self) -> Self {
        *self }
}

pub fn nt_input_events() -> Option<Vec<InputEvent>> {
    Some(std::mem::take(&mut TICK_FRAME.try_lock()?.events))
}


pub fn nt_tick_frame_end() -> std::result::Result<(), i32> {
    nt_tick_present()?;
    nt_tick_wait()
}

fn nt_tick_all_finite(values: &[f32]) -> bool {
    let mut index = 0;
    while index < values.len() {
        if !values[index].is_finite() {
            return false;
        }
        index += 1;
    }
    true
}

fn nt_tick_pointer(transform: [f32; 3], x: f32, y: f32) -> [f32; 2] {
    let [left_value, top_value, scale_value] = transform;
    [(x - left_value) / scale_value, (y - top_value) / scale_value]
}

fn nt_tick_push(frame: &mut TickFrame, kind: u32, xy: [f32; 2], code: u32) {
    let [x, y] = xy;
    frame.events.extend([InputEvent { kind, x, y, code }]);
}

fn nt_tick_input_event(frame: &mut TickFrame, e: crate::gamepkg::InputEvent) {

    match e.kind {
        0 => {
            frame.pointer_buttons = 0;
            frame.touch = None;
            nt_tick_push(frame, 0, [0.0; 2], 0);
        }
        1 | 2 => {
            nt_tick_push(frame, e.kind + 4, [0.0; 2], e.code);
            let code = match e.code {
                4..=29 => b'a' as u32 + e.code - 4,
                30..=38 => b'1' as u32 + e.code - 30,
                39 => b'0' as u32,
                40 => 13,
                41 => 27,
                42 => 8,
                43 => 9,
                44 => 32,
                76 => 127,
                58..=69 | 73..=75 | 77..=82 => (1 << 30) | e.code,
                _ => 0,
            };
            if code != 0 {
                nt_tick_push(frame, e.kind + 8, [0.0; 2], code);
            }
        }
        3 => {
            frame.pointer = nt_tick_pointer(frame.transform, e.x, e.y);
            let pointer = frame.pointer;
            nt_tick_push(frame, 1, pointer, frame.pointer_buttons);
        }
        5 | 6 => {
            let bit = 1 << e.code.saturating_sub(1).min(4);
            if e.kind == 5 {
                frame.pointer_buttons |= bit;
            } else {
                frame.pointer_buttons &= !bit;
            }
            let code = match e.code {
                2 => 3,
                3 => 2,
                code => code,
            };
            let pointer = frame.pointer;
            nt_tick_push(frame, e.kind - 3, pointer, code);
        }
        7 => nt_tick_push(frame, 4, [e.x, e.y], 0),
        8..=10 => {
            let contact = (e.device, e.contact);
            if e.kind == 8 && frame.touch.is_none() {
                frame.touch = Some(contact);
            }
            if frame.touch == Some(contact) {
                let [w, h] = frame.window_size;
                let xy = nt_tick_pointer(frame.transform, e.x * w as f32, e.y * h as f32);
                if e.kind == 10 {
                    frame.touch = None;
                }
                let kind = match e.kind {
                    8 => 2,
                    9 => 1,
                    _ => 3,
                };
                nt_tick_push(frame, kind, xy, 1);
            }
        }
        17 => nt_tick_push(frame, 7, [0.0; 2], e.code),
        _ => {}
    }
}

fn nt_tick_key_button(code: u32) -> u32 {
    match code {
        80 | 4 => 1,
        79 | 7 => 2,
        82 | 26 => 4,
        81 | 22 => 8,
        29 => 16,
        44 | 27 => 32,
        40 => 64,
        43 => 128,
        6 => 65536,
        25 => 131072,
        20 => 262144,
        8 => 524288,
        _ => 0,
    }
}

fn nt_tick_held(buttons: u32) -> u32 {
    ((buttons & 0xff) << 8) | ((buttons & 0x000f0000) << 4)
}

pub fn nt_tick_input(previous_pad: &mut u32) -> u32 {
    let mut buttons = 0;
    if let (Ok(events), Some(mut frame)) = (crate::gamepkg::input_events(), TICK_FRAME.try_lock()) {
        frame.events.clear();
        for e in events {
            nt_tick_input_event(&mut frame, e);
            if e.kind == 0 {
                frame.keyboard.fill(false);
                buttons = 0;
            }
            if e.kind == 1 || e.kind == 2 {
                if let Some(key) = frame.keyboard.get_mut(e.code as usize) {
                    *key = e.kind == 1;
                }
                if e.kind == 1 {
                    buttons |= nt_tick_key_button(e.code);
                }
            }
        }
        let mut held = 0;
        let mut key = 0;
        while key < frame.keyboard.len() {
            if frame.keyboard[key] {
                held |= nt_tick_key_button(key as u32);
            }
            key += 1;
        }
        buttons |= nt_tick_held(held);
    }
    let pad = crate::gamepkg::gamepad(0).ok();
    let logical_pad = match pad {
        Some(pad) => {
            let b = pad.buttons;
        let left_value = b & 4 != 0 || pad.left_x < -10500;
        let right = b & 8 != 0 || pad.left_x > 10500;
        let up = b & 1 != 0 || pad.left_y > 10500;
        let down = b & 2 != 0 || pad.left_y < -10500;
        u32::from(left_value)
            | (u32::from(right) << 1)
            | (u32::from(up) << 2)
            | (u32::from(down) << 3)
            | ((b >> 9) & (16 | 32))
            | ((b & 0x30) << 2)
            | ((b & (1 << 12)) << 4)
            | ((b & (1 << 15)) << 2)
            | ((b & 0x300) << 10)
        }
        None => 0,
    };
    let pressed = logical_pad & !*previous_pad;
    *previous_pad = logical_pad;
    buttons | pressed | nt_tick_held(logical_pad)
}

pub fn nt_tick_present() -> std::result::Result<(), i32> {
    let (clear, draws) = {
        let mut frame = TICK_FRAME.try_lock().ok_or(-3)?;
        frame.clip = None;
        (frame.clear, std::mem::take(&mut frame.draws))
    };
    let result = nt_tick_submit_frame(clear, &draws);
    let mut released = Ok(());
    for draw_value in &draws {
        if !draw_value.solid && !draw_value.cached {
            released = released.and(crate::gamepkg::image_release(draw_value.image));
        }
    }
    // Only keep textures used by the just-submitted scene. Retire old level
    // assets after presentation so no queued draw references a released image.
    if let Some(mut images) = ASSET_IMAGES.try_lock() {
        let mut index = 0;
        while index < images.len() {
            let mut used = false;
            for item in &draws { if item.cached && item.image == images[index].1 { used = true; } }
            if used { index += 1; } else {
                let (_, image) = images.remove(index);
                released = released.and(crate::gamepkg::image_release(image));
            }
        }
    }
    result.and(released)
}

fn nt_tick_submit_frame(clear: u32, draws: &[TickDraw]) -> std::result::Result<(), i32> {
    let mut request = u32::to_le_bytes(clear).to_vec();
    request.extend(u32::to_le_bytes(draws.len() as u32));
    for draw_value in draws {
        request.extend(u64::to_le_bytes(draw_value.image));
        for value in draw_value.rect {
            request.extend(f32::to_le_bytes(value));
        }
        request.extend(u32::to_le_bytes(u32::from(draw_value.linear)));
        request.extend(u32::to_le_bytes(u32::MAX));
        let flags = u32::from(draw_value.clip.is_some())
            | (u32::from(draw_value.circle) << 1)
            | (u32::from(draw_value.straight) << 2)
            | (u32::from(draw_value.solid) << 3);
        request.extend(u32::to_le_bytes(flags));
        for value in draw_value.clip.unwrap_or([0.0; 4]) {
            request.extend(f32::to_le_bytes(value));
        }
    }
    for _ in 0..128 {
        match crate::gamepkg::call(70, &request, &mut []) {
            Err(-2) => {
                let clock = crate::gamepkg::local_clock_state()?;
                let deadline = clock
                    .sample
                    .counter
                    .saturating_add(clock.sample.frequency.div_ceil(1000));
                crate::gamepkg::local_clock_wait(deadline, clock.sample.frequency, clock.generation)?;
            }
            Ok(_) => return Ok(()),
            Err(code) => return Err(code),
        }
    }
    Err(-2)
}

pub fn nt_tick_wait() -> std::result::Result<(), i32> {
    let mut clock = crate::gamepkg::local_clock_state()?;
    let started = TICK_FRAME.try_lock().ok_or(-3)?.last_tick_counter;
    let deadline = started.saturating_add(clock.sample.frequency.div_ceil(60));
    // Provider wakes are useful to waiters, but must not accelerate a fixed tick.
    while clock.sample.counter < deadline {
        crate::gamepkg::local_clock_wait(deadline, clock.sample.frequency, clock.generation)?;
        clock = crate::gamepkg::local_clock_state()?;
    }
    Ok(())
}

pub fn nt_draw_clear(rgba: u32) -> bool {
    let Some(mut frame) = TICK_FRAME.try_lock() else {
        return false;
    };
    for draw_value in frame.draws.drain(..) {
        if !draw_value.solid && !draw_value.cached && crate::gamepkg::image_release(draw_value.image).is_err() {
            return false;
        }
    }
    frame.clear = rgba;
    true
}

pub fn nt_draw_rect(x: f32, y: f32, w: f32, h: f32, rgba: u32) -> bool {
    nt_tick_draw_solid([x, y, w, h], rgba, false)
}

pub fn nt_draw_image(x: f32, y: f32, w: f32, h: f32, pw: u32, ph: u32, pixels: &[u8]) -> bool {
    nt_tick_draw_image([x, y, w, h], [pw, ph], pixels, false)
}

pub fn nt_draw_image_linear(x: f32, y: f32, w: f32, h: f32, pw: u32, ph: u32, pixels: &[u8]) -> bool {
    nt_tick_draw_image([x, y, w, h], [pw, ph], pixels, true)
}

fn nt_tick_draw_image(
    [x, y, w, h]: [f32; 4],
    [pw, ph]: [u32; 2],
    pixels: &[u8],
    linear: bool,
) -> bool {
    if pw > 512
        || ph > 512
        || !nt_tick_all_finite(&[x, y, w, h])
        || w <= 0.0
        || h <= 0.0
    {
        return false;
    }
    let Some(mut frame) = TICK_FRAME.try_lock() else {
        return false;
    };
    if frame.draws.len() >= 4096 {
        return false;
    }
    let [left_value, top_value, scale_value] = frame.transform;
    let rect = [left_value + x * scale_value, top_value + y * scale_value, w * scale_value, h * scale_value];
    let Ok(image) = crate::gamepkg::image_create(pw, ph, pixels) else {
        return false;
    };
    let clip = frame.clip;
    frame.draws.extend([TickDraw {
        cached: false,
        image,
        solid: false,
        rect,
        linear,
        clip,
        circle: false,
        straight: false,
    }]);
    true
}

fn nt_tick_grant(kind: u32) -> Option<u64> {
    let available = crate::gamepkg::grants().ok()?;
    let mut index = 0;
    while index < available.len() {
        if available[index].kind == kind {
            return Some(available[index].id);
        }
        index += 1;
    }
    None
}

pub fn nt_asset_read(name: &str, offset: u32, out: &mut [u8]) -> Option<u32> {
    if name.is_empty() || name.len() > 1024 || out.len() > 65_536 {
        return None;
    }
    let file = crate::gamepkg::file_open(nt_tick_grant(1)?, false, name).ok()?;
    let len_value = crate::gamepkg::file_read(file, u64::from(offset), out).ok();
    crate::gamepkg::file_close(file).ok()?;
    u32::try_from(len_value?).ok()
}

pub fn nt_draw_asset_image(name: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    nt_tick_draw_asset(name, [x, y, w, h], false, false)
}

pub fn nt_draw_asset_image_linear(name: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    nt_tick_draw_asset(name, [x, y, w, h], true, false)
}

pub fn nt_draw_asset_image_linear_straight(name: &str, x: f32, y: f32, w: f32, h: f32) -> bool {
    nt_tick_draw_asset(name, [x, y, w, h], true, true)
}

pub fn nt_draw_clip(x: f32, y: f32, w: f32, h: f32) -> bool {
    let Some(mut frame) = TICK_FRAME.try_lock() else {
        return false;
    };
    if !nt_tick_all_finite(&[x, y, w, h]) || w < 0.0 || h < 0.0 {
        return false;
    }
    let [left_value, top_value, scale_value] = frame.transform;
    frame.clip = Some([left_value + x * scale_value, top_value + y * scale_value, w * scale_value, h * scale_value]);
    true
}

pub fn nt_draw_clip_reset() -> bool {
    let Some(mut frame) = TICK_FRAME.try_lock() else {
        return false;
    };
    frame.clip = None;
    true
}

pub fn nt_draw_circle(x: f32, y: f32, radius: f32, rgba: u32) -> bool {
    let diameter = radius * 2.0;
    nt_tick_draw_solid([x - radius, y - radius, diameter, diameter], rgba, true)
}

fn nt_tick_draw_solid([x, y, w, h]: [f32; 4], rgba: u32, circle: bool) -> bool {
    if !nt_tick_all_finite(&[x, y, w, h]) || w <= 0.0 || h <= 0.0 {
        return false;
    }
    let Some(mut frame) = TICK_FRAME.try_lock() else {
        return false;
    };
    if frame.draws.len() >= 4096 {
        return false;
    }
    let [left_value, top_value, scale_value] = frame.transform;
    let clip = frame.clip;
    frame.draws.extend([TickDraw {
        cached: false,
        image: u64::from(rgba),
        solid: true,
        rect: [left_value + x * scale_value, top_value + y * scale_value, w * scale_value, h * scale_value],
        linear: false,
        clip,
        circle,
        straight: false,
    }]);
    true
}

fn nt_tick_draw_asset(name: &str, [x, y, w, h]: [f32; 4], linear: bool, straight: bool) -> bool {
    if name.is_empty()
        || name.len() > 1024
        || !nt_tick_all_finite(&[x, y, w, h])
        || w <= 0.0
        || h <= 0.0
    {
        return false;
    }
    let Some(mut frame) = TICK_FRAME.try_lock() else {
        return false;
    };
    if frame.draws.len() >= 4096 {
        return false;
    }
    let Some(mut images) = ASSET_IMAGES.try_lock() else { return false; };
    let mut retained = None;
    for item in &*images { if item.0 == name { retained = Some(item.1); break; } }
    let image = match retained {
        Some(id) => id,
        None => {
            let Some(grant) = nt_tick_grant(1) else { return false; };
            let mut request = u64::to_le_bytes(grant).to_vec();
            request.extend(name.as_bytes());
            let mut reply = [0; 8];
            if crate::gamepkg::call(69, &request, &mut reply) != Ok(8) { return false; }
            let id = u64::from_le_bytes(reply);
            if images.len() < 256 { images.push((String::from(name), id)); }
            id
        }
    };
    let mut cached = false;
    for item in &*images { if item.1 == image { cached = true; break; } }
    let [left_value, top_value, scale_value] = frame.transform;
    let clip = frame.clip;
    frame.draws.extend([TickDraw {
        cached,
        image,
        solid: false,
        rect: [left_value + x * scale_value, top_value + y * scale_value, w * scale_value, h * scale_value],
        linear,
        clip,
        circle: false,
        straight,
    }]);
    true
}



pub fn nt_save_size() -> Option<u32> {
    let grant = nt_tick_grant(2)?;
    if !crate::gamepkg::file_exists(grant, "tick-save").ok()? {
        return Some(0);
    }
    let file = crate::gamepkg::file_open(grant, false, "tick-save").ok()?;
    let size = match crate::gamepkg::file_size(file) {
        Ok(size) => u32::try_from(size).ok(),
        Err(_) => None,
    };
    crate::gamepkg::file_close(file).ok()?;
    size
}

pub fn nt_save_read(offset: u32, out: &mut [u8]) -> Option<u32> {
    let file = crate::gamepkg::file_open(nt_tick_grant(2)?, false, "tick-save").ok()?;
    let size = match crate::gamepkg::file_read(file, u64::from(offset), out) {
        Ok(size) => u32::try_from(size).ok(),
        Err(_) => None,
    };
    crate::gamepkg::file_close(file).ok()?;
    size
}

pub fn nt_save_write(bytes: &[u8]) -> bool {
    if bytes.len() > 1024 * 1024 {
        return false;
    }
    let Some(grant) = nt_tick_grant(2) else {
        return false;
    };
    const TEMP: &str = "tick-save.pending";
    if crate::gamepkg::file_exists(grant, TEMP) == Ok(true) && crate::gamepkg::file_remove(grant, TEMP).is_err() {
        return false;
    }
    let Ok(file) = crate::gamepkg::file_create_new(grant, TEMP) else {
        return false;
    };
    let written = crate::gamepkg::file_write(file, 0, bytes);
    let closed = crate::gamepkg::file_close(file);
    match written.and(closed) {
        Ok(()) => crate::gamepkg::file_replace(grant, TEMP, "tick-save", true).is_ok(),
        Err(_) => false,
    }
}

// Match the tick API's ordered chunk contract. Publish only the complete
// stream through the same capability-relative atomic replacement as save_write.
static TICK_SAVE_STREAM: crate::gamepkg::GameState<Option<(u32, Vec<u8>)>> = crate::gamepkg::GameState::new(None);

pub fn nt_save_chunk(offset: u32, total: u32, bytes: &[u8]) -> bool {
    let Some(mut pending) = TICK_SAVE_STREAM.try_lock() else {
        return false;
    };
    if total > 1024 * 1024
        || bytes.len() > 65_536
        || u64::from(offset) + bytes.len() as u64 > u64::from(total)
    {
        *pending = None;
        return false;
    }
    if offset == 0 {
        *pending = Some((total, Vec::new()));
    }
    let Some((expected, staged)) = pending.as_mut() else {
        return false;
    };
    if *expected != total || staged.len() != offset as usize {
        *pending = None;
        return false;
    }
    staged.extend_from_slice(bytes);
    if staged.len() != total as usize {
        return true;
    }
    let Some((_, completed)) = pending.take() else {
        return false;
    };
    nt_save_write(&completed)
}

pub fn nt_random_u64() -> u64 {
    let mut reply = [0; 8];
    if crate::gamepkg::call(68, &[], &mut reply) == Ok(8) {
        u64::from_le_bytes(reply)
    } else {
        // A failed entropy service must stop this run, never supply a fixed
        // value that can bias gameplay or hang rejection sampling.
        nt_abort()
    }
}

fn nt_tick_words(operation: u32, values: &[u32], payload: &[u8]) -> Option<u32> {
    let mut request = Vec::with_capacity(values.len() * 4 + payload.len());
    for value in values {
        request.extend(u32::to_le_bytes(*value));
    }
    request.extend_from_slice(payload);
    let mut out = [0; 4];
    (crate::gamepkg::call(operation, &request, &mut out).ok()? == 4).then_some(u32::from_le_bytes(out))
}

pub fn nt_window_control(operation: u32, value: u32) -> bool {
    nt_tick_words(71, &[operation, value], &[]) == Some(1)
}

pub fn nt_window_preview_size(w: u32, h: u32) -> bool {
    w <= 65535 && h <= 65535 && nt_window_control(5, w | (h << 16))
}

pub fn nt_window_revert_size() -> bool {
    nt_window_control(6, 0)
}
pub fn nt_window_keep_size() -> bool {
    nt_window_control(7, 0)
}
pub fn nt_window_preview_active() -> bool {
    nt_window_control(8, 0)
}
pub fn nt_achievement_unlock(index: u32) -> bool {
    nt_tick_words(73, &[index], &[]) == Some(1)
}

fn nt_tick_effect_call(operation: u32, name: &str, value: u32) -> bool {
    nt_tick_words(72, &[operation, value], name.as_bytes()) == Some(1)
}

fn nt_tick_file_call(operation: u32, bytes: &[u8], out: &mut [u8]) -> Option<u32> {
    let request = [u32::to_le_bytes(operation).as_slice(), bytes].concat();
    u32::try_from(crate::gamepkg::call(74, &request, out).ok()?).ok()
}

pub fn nt_text_from_utf8_owned(bytes: Vec<u8>) -> std::result::Result<String, Vec<u8>> {
    if crate::gamepkg::text_from_utf8(&bytes).is_err() {
        return Err(bytes);
    }
    // The trusted validator inspected these exact, privately owned bytes.
    match String::from_utf8(bytes) {
        Ok(text_value) => Ok(text_value),
        Err(error) => Err(error.into_bytes()),
    }
}


pub fn nt_abort() -> ! {
    // Game source has no macro-based abort, so an impossible division takes
    // the audited panic path. The divisor is runtime data, never folded.
    let mut reply = [0u8; 8];
    let _ = crate::gamepkg::call(68, &[], &mut reply);
    let value = u32::from_le_bytes([reply[0], reply[1], reply[2], reply[3]]);
    let zero = value.wrapping_sub(value);
    let _ = 1u32 / zero;
    loop {}
}

// The client frontend keeps its fixed-width decoders private.
fn nt_u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]])
}
// Recorded effects use host-owned voices and the signed effects memory share.
pub fn nt_effect_play(path:&str)->bool {path.len()<=1024&&nt_tick_effect_call(0,path,0)}
pub fn nt_effect_volume(volume:u32)->bool {volume<=128&&nt_tick_effect_call(1,"",volume)}
pub fn nt_effect_pause(paused:bool)->bool {nt_tick_effect_call(2,"",u32::from(paused))}
pub fn nt_effect_stop()->bool {nt_tick_effect_call(3,"",0)}

// Music uses the bundled host decoder and the signed music memory share.
pub fn nt_music_play(path:&str)->bool {path.len()<=1024&&nt_tick_effect_call(4,path,0)}
pub fn nt_music_volume(volume:u32)->bool {volume<=128&&nt_tick_effect_call(5,"",volume)}
pub fn nt_music_pause(paused:bool)->bool {nt_tick_effect_call(6,"",u32::from(paused))}
pub fn nt_music_stop()->bool {nt_tick_effect_call(7,"",0)}
pub fn nt_music_finished()->bool {nt_tick_effect_call(8,"",0)}
pub fn nt_music_failed()->bool {nt_tick_effect_call(9,"",0)}

// One player-selected file operation. Status: pending=1, imported=2,
// exported=3, cancelled=4, failed=5. No host paths or directory access.
pub struct UserFileStatus {pub status:u32,pub size:u32,pub name_bytes:u32}
pub fn nt_file_import(index:u32)->Option<u32> {
    let mut out=[0u8;4];let n=nt_tick_file_call(0,&u32::to_le_bytes(index),&mut out)?;
    if n!=4 {None}else{Some(u32::from_le_bytes(out))}
}
pub fn nt_file_export(index:u32,name:&str,bytes:&[u8])->Option<u32> {
    if name.len()>256||bytes.len()>1048576{return None;}
    let mut request=Vec::new();request.extend_from_slice(&u32::to_le_bytes(index));request.extend_from_slice(&u32::to_le_bytes(name.len() as u32));request.extend_from_slice(name.as_bytes());request.extend_from_slice(bytes);
    let mut out=[0u8;4];let n=nt_tick_file_call(1,&request,&mut out)?;if n!=4 {None}else{Some(u32::from_le_bytes(out))}
}
pub fn nt_file_status(handle:u32)->Option<UserFileStatus> {
    let mut out=[0u8;12];if nt_tick_file_call(2,&u32::to_le_bytes(handle),&mut out)?!=12{return None;}
    Some(UserFileStatus{status:u32::from_le_bytes([out[0],out[1],out[2],out[3]]),size:u32::from_le_bytes([out[4],out[5],out[6],out[7]]),name_bytes:u32::from_le_bytes([out[8],out[9],out[10],out[11]])})
}
pub fn nt_file_name(handle:u32,output:&mut[u8])->Option<u32>{nt_tick_file_call(3,&u32::to_le_bytes(handle),output)}
pub fn nt_file_read(handle:u32,offset:u32,output:&mut[u8])->Option<u32>{let mut request=Vec::new();request.extend_from_slice(&u32::to_le_bytes(handle));request.extend_from_slice(&u32::to_le_bytes(offset));nt_tick_file_call(4,&request,output)}
pub fn nt_file_close(handle:u32)->bool{nt_tick_file_call(5,&u32::to_le_bytes(handle),&mut[])==Some(0)}