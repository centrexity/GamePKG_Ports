// Game-specific translation to the host-injected, audited GamePKG SDK.
use super::gamepkg;
struct Frame {
    clear: u32,
    draws: Vec<gamepkg::ImageDraw>,
    failed: bool,
}
static FRAME: gamepkg::GameState<Frame> = gamepkg::GameState::new(Frame {
    clear: 0,
    draws: Vec::new(),
    failed: false,
});
pub fn draw_clear(color: u32) {
    if let Some(mut frame) = FRAME.try_lock() {
        frame.clear = color;
    }
}
pub fn draw_rect(x: f32, y: f32, w: f32, h: f32, color: u32) {
    draw_image(x, y, w, h, 1, 1, &u32::to_be_bytes(color));
}
pub fn draw_image(x: f32, y: f32, w: f32, h: f32, pw: u32, ph: u32, pixels: &[u8]) {
    if let Some(mut frame) = FRAME.try_lock() {
        match gamepkg::image_create(pw, ph, pixels) {
            Ok(image) => frame.draws.push(gamepkg::ImageDraw {
                image,
                rect: [x, y, w, h],
                linear: false,
                shader: None,
            }),
            Err(_) => frame.failed = true,
        }
    }
}
pub fn present(width: u32, height: u32) -> Result<(), i32> {
    let mut frame = FRAME.try_lock().ok_or(-3)?;
    let scale = (width as f32 / 640.0).min(height as f32 / 480.0);
    let left = (width as f32 - 640.0 * scale) / 2.0;
    let top = (height as f32 - 480.0 * scale) / 2.0;
    for item in &mut frame.draws {
        item.rect = [
            left + item.rect[0] * scale,
            top + item.rect[1] * scale,
            item.rect[2] * scale,
            item.rect[3] * scale,
        ];
    }
    let mut result = if frame.failed {
        Err(-3)
    } else {
        gamepkg::present(frame.clear, &frame.draws)
    };
    for item in frame.draws.drain(..) {
        if let Err(error) = gamepkg::image_release(item.image) {
            result = Err(error);
        }
    }
    frame.failed = false;
    result
}
pub fn random_u64() -> u64 {
    let mut bytes = [0; 8];
    // Operation 68 is host-provided entropy; never substitute a fixed seed.
    if gamepkg::call(68, &[], &mut bytes) != Ok(8) {
        if let Some(mut frame) = FRAME.try_lock() {
            frame.failed = true;
        }
        // Complete the bounded rule calculation, then discard the failed frame.
        // save_write and present both deny publication after an entropy failure.
        return u64::MAX;
    }
    u64::from_le_bytes(bytes)
}
fn save_capability() -> Option<u64> {
    for grant in gamepkg::grants().ok()? {
        if grant.kind == 2 {
            return Some(grant.id);
        }
    }
    None
}
pub fn save_size() -> Option<u32> {
    let grant = save_capability()?;
    if !gamepkg::file_exists(grant, "tick-save").ok()? {
        return Some(0);
    }
    let file = gamepkg::file_open_existing(grant, "tick-save").ok()?;
    let size = gamepkg::file_size(file);
    gamepkg::file_close(file).ok()?;
    u32::try_from(size.ok()?).ok()
}
pub fn save_read(offset: u32, out: &mut [u8]) -> Option<u32> {
    let file = gamepkg::file_open_existing(save_capability()?, "tick-save").ok()?;
    let read = gamepkg::file_read(file, u64::from(offset), out);
    gamepkg::file_close(file).ok()?;
    u32::try_from(read.ok()?).ok()
}
pub fn save_write(bytes: &[u8]) -> bool {
    let valid = match FRAME.try_lock() {
        Some(frame) => !frame.failed,
        None => false,
    };
    if !valid {
        return false;
    }
    save_replace(bytes).is_ok()
}
fn save_replace(bytes: &[u8]) -> Result<(), i32> {
    let grant = save_capability().ok_or(-2)?;
    if gamepkg::file_exists(grant, "tick-save.pending")? {
        gamepkg::file_remove(grant, "tick-save.pending")?;
    }
    let file = gamepkg::file_create_new(grant, "tick-save.pending")?;
    let written = gamepkg::file_write(file, 0, bytes);
    let closed = gamepkg::file_close(file);
    written.and(closed)?;
    gamepkg::file_replace(grant, "tick-save.pending", "tick-save", true)
}
fn control_for_key(code: u32) -> u32 {
    match code {
        80 | 4 => 1,
        79 | 7 => 2,
        82 | 26 => 4,
        81 | 22 => 8,
        29 => 16,
        27 => 32,
        40 => 64,
        6 => 65536,
        25 => 131072,
        _ => 0,
    }
}
pub fn poll_controls(previous_pad: &mut u32) -> Result<u32, i32> {
    let mut pressed = 0;
    for event in gamepkg::input_events()? {
        if event.kind == 0 {
            pressed = 0;
        }
        if event.kind == 1 {
            pressed |= control_for_key(event.code);
        }
    }
    let pad = gamepkg::gamepad(0)?;
    let b = pad.buttons;
    let logical = u32::from(b & 4 != 0 || pad.left_x < -10500)
        | (u32::from(b & 8 != 0 || pad.left_x > 10500) << 1)
        | (u32::from(b & 1 != 0 || pad.left_y > 10500) << 2)
        | (u32::from(b & 2 != 0 || pad.left_y < -10500) << 3)
        | ((b >> 9) & (16 | 32))
        | ((b & 0x10) << 2)
        | ((b & (1 << 12)) << 4)
        | ((b & (1 << 15)) << 2);
    pressed |= logical & !*previous_pad;
    *previous_pad = logical;
    Ok(pressed)
}
