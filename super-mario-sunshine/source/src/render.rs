const MAX_DRAWS: usize = 4096;
const SCENE_LIMIT_W: u32 = 1280;
const SCENE_LIMIT_H: u32 = 720;
const SCENE_MAX_W: u32 = 4096;
const SCENE_MAX_H: u32 = 2304;

pub struct Palette {
    pub sky: u64,
    pub sea: u64,
    pub foam: u64,
    pub panel: u64,
    pub ink: u64,
    pub gold: u64,
    pub red: u64,
    pub dirt: u64,
    pub water: u64,
    pub black: u64,
}

pub struct Frame {
    pub draws: Vec<crate::gamepkg::ImageDraw>,
    pub used: usize,
}

pub struct SceneLayer {
    pub target: u64,
    pub image: u64,
    pub ticket: u64,
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub image_ready: bool,
    pub ticket_live: bool,
    pub target_ready: bool,
}

fn solid(red: u8, green: u8, blue: u8) -> std::result::Result<u64, i32> {
    let rgba = [red, green, blue, 255];
    crate::gamepkg::image_create(1, 1, &rgba)
}

pub fn create() -> std::result::Result<Palette, i32> {
    crate::host_v2::font_set_ink([236u8, 244u8, 248u8, 255u8]);
    Ok(Palette {
        sky: solid(24, 56, 88)?,
        sea: solid(20, 112, 156)?,
        foam: solid(104, 208, 224)?,
        panel: solid(8, 24, 40)?,
        ink: solid(236, 244, 248)?,
        gold: solid(255, 208, 72)?,
        red: solid(232, 72, 64)?,
        dirt: solid(120, 80, 48)?,
        water: solid(96, 224, 248)?,
        black: solid(0, 0, 0)?,
    })
}

pub fn release(palette: &Palette) {
    crate::host_v2::font_shutdown();
    let _ = crate::gamepkg::image_release(palette.sky);
    let _ = crate::gamepkg::image_release(palette.sea);
    let _ = crate::gamepkg::image_release(palette.foam);
    let _ = crate::gamepkg::image_release(palette.panel);
    let _ = crate::gamepkg::image_release(palette.ink);
    let _ = crate::gamepkg::image_release(palette.gold);
    let _ = crate::gamepkg::image_release(palette.red);
    let _ = crate::gamepkg::image_release(palette.dirt);
    let _ = crate::gamepkg::image_release(palette.water);
    let _ = crate::gamepkg::image_release(palette.black);
}

pub fn begin() -> Frame {
    let blank = crate::gamepkg::ImageDraw {
        image: 0,
        rect: [0.0, 0.0, 0.0, 0.0],
        linear: false,
        shader: None,
    };
    let mut draws = Vec::with_capacity(MAX_DRAWS);
    draws.resize(MAX_DRAWS, blank);
    Frame { draws, used: 0 }
}

pub fn rect(frame: &mut Frame, image: u64, x: i32, y: i32, width: i32, height: i32) {
    if width <= 0 || height <= 0 || frame.used >= frame.draws.len() {
        return;
    }
    let area = [x as f32, y as f32, width as f32, height as f32];
    frame.draws[frame.used] = crate::gamepkg::ImageDraw {
        image,
        rect: area,
        linear: false,
        shader: None,
    };
    frame.used += 1;
}

pub fn present(frame: &Frame) -> std::result::Result<(), i32> {
    crate::gamepkg::present(0xff101820, &frame.draws[..frame.used])
}

fn scene_size(window_width: u32, window_height: u32, render_scale: u8) -> (u32, u32) {
    let mut base_width = window_width;
    let mut base_height = window_height;
    if base_width > SCENE_LIMIT_W {
        base_width = SCENE_LIMIT_W;
    }
    if base_height > SCENE_LIMIT_H {
        base_height = SCENE_LIMIT_H;
    }
    let mut scale = render_scale as u32;
    if scale < 1u32 {
        scale = 1u32;
    }
    if scale > 4u32 {
        scale = 4u32;
    }
    if base_width != 0u32 && scale > SCENE_MAX_W / base_width {
        scale = SCENE_MAX_W / base_width;
    }
    if base_height != 0u32 && scale > SCENE_MAX_H / base_height {
        scale = SCENE_MAX_H / base_height;
    }
    if scale < 1u32 {
        scale = 1u32;
    }
    (base_width.saturating_mul(scale), base_height.saturating_mul(scale))
}

pub fn scene_create() -> SceneLayer {
    SceneLayer {
        target: 0,
        image: 0,
        ticket: 0,
        pixels: Vec::new(),
        width: 0,
        height: 0,
        image_ready: false,
        ticket_live: false,
        target_ready: false,
    }
}

pub fn scene_cancel(layer: &mut SceneLayer) {
    if layer.ticket_live && layer.ticket != 0 {
        let _ = crate::gamepkg::gpu_release(layer.ticket);
    }
    layer.ticket = 0;
    layer.ticket_live = false;
    if layer.image != 0 {
        let _ = crate::gamepkg::image_release(layer.image);
    }
    layer.image = 0;
    layer.image_ready = false;
    if layer.target != 0 {
        let _ = crate::gamepkg::gpu_release(layer.target);
    }
    layer.target = 0;
    layer.target_ready = false;
}

pub fn scene_release(layer: &mut SceneLayer) {
    scene_cancel(layer);
    layer.pixels.clear();
}

pub fn scene_sync(layer: &mut SceneLayer, window_width: u32, window_height: u32, render_scale: u8) {
    let (scene_width, scene_height) = scene_size(window_width, window_height, render_scale);
    crate::host_v2::j3d_prepare(scene_width, scene_height);
    if layer.width == scene_width && layer.height == scene_height {
        return;
    }
    scene_cancel(layer);
    layer.width = scene_width;
    layer.height = scene_height;
    if scene_width == 0 || scene_height == 0 {
        return;
    }
    let expected = (scene_width as usize).saturating_mul(scene_height as usize).saturating_mul(4usize);
    layer.pixels.clear();
    layer.pixels.resize(expected, 0u8);
    match crate::gamepkg::target_create(scene_width, scene_height) {
        Ok(value) => {
            layer.target = value;
            layer.target_ready = true;
        }
        Err(_) => {
            layer.target = 0;
            layer.target_ready = false;
        }
    }
}

pub fn scene_poll(layer: &mut SceneLayer) {
    if !layer.ticket_live || layer.ticket == 0 {
        return;
    }
    let expected = layer.pixels.len();
    match crate::gamepkg::readback_poll(layer.ticket, &mut layer.pixels) {
        Ok(bytes) => {
            layer.ticket = 0;
            layer.ticket_live = false;
            if bytes != expected || expected == 0 {
                return;
            }
        }
        Err(-2) => {
            return;
        }
        Err(_) => {
            let _ = crate::gamepkg::gpu_release(layer.ticket);
            layer.ticket = 0;
            layer.ticket_live = false;
            return;
        }
    }
    let mut offset = 3usize;
    while offset < layer.pixels.len() {
        layer.pixels[offset] = 255u8;
        offset += 4usize;
    }
    match crate::gamepkg::image_create(layer.width, layer.height, &layer.pixels) {
        Ok(value) => {
            if layer.image != 0 {
                let _ = crate::gamepkg::image_release(layer.image);
            }
            layer.image = value;
            layer.image_ready = true;
        }
        Err(_) => {
            layer.image_ready = false;
        }
    }
}

pub fn scene_readback_start(layer: &mut SceneLayer) -> bool {
    if !layer.target_ready
        || layer.target == 0
        || layer.ticket_live
        || layer.width == 0
        || layer.height == 0
    {
        return false;
    }
    match crate::gamepkg::surface_readback(layer.target, [0u32, 0u32, layer.width, layer.height]) {
        Ok(value) => {
            layer.ticket = value;
            layer.ticket_live = true;
            true
        }
        Err(_) => false,
    }
}

pub fn scene_base(frame: &mut Frame, layer: &SceneLayer, width: i32, height: i32) {
    if !layer.image_ready || layer.image == 0 {
        return;
    }
    rect(frame, layer.image, 0, 0, width, height);
}

fn glyph(value: u8) -> [u8; 5] {
    let c = if value >= b'a' && value <= b'z' {
        value - 32
    } else {
        value
    };
    match c {
        b'A' => [2, 5, 7, 5, 5],
        b'B' => [6, 5, 6, 5, 6],
        b'C' => [3, 4, 4, 4, 3],
        b'D' => [6, 5, 5, 5, 6],
        b'E' => [7, 4, 6, 4, 7],
        b'F' => [7, 4, 6, 4, 4],
        b'G' => [3, 4, 5, 5, 3],
        b'H' => [5, 5, 7, 5, 5],
        b'I' => [7, 2, 2, 2, 7],
        b'J' => [1, 1, 1, 5, 2],
        b'K' => [5, 5, 6, 5, 5],
        b'L' => [4, 4, 4, 4, 7],
        b'M' => [5, 7, 7, 5, 5],
        b'N' => [5, 7, 7, 7, 5],
        b'O' => [2, 5, 5, 5, 2],
        b'P' => [6, 5, 6, 4, 4],
        b'Q' => [2, 5, 5, 7, 3],
        b'R' => [6, 5, 6, 5, 5],
        b'S' => [3, 4, 2, 1, 6],
        b'T' => [7, 2, 2, 2, 2],
        b'U' => [5, 5, 5, 5, 7],
        b'V' => [5, 5, 5, 5, 2],
        b'W' => [5, 5, 7, 7, 5],
        b'X' => [5, 5, 2, 5, 5],
        b'Y' => [5, 5, 2, 2, 2],
        b'Z' => [7, 1, 2, 4, 7],
        b'0' => [7, 5, 5, 5, 7],
        b'1' => [2, 6, 2, 2, 7],
        b'2' => [6, 1, 2, 4, 7],
        b'3' => [6, 1, 2, 1, 6],
        b'4' => [5, 5, 7, 1, 1],
        b'5' => [7, 4, 6, 1, 6],
        b'6' => [3, 4, 6, 5, 2],
        b'7' => [7, 1, 2, 2, 2],
        b'8' => [2, 5, 2, 5, 2],
        b'9' => [2, 5, 3, 1, 6],
        b'-' => [0, 0, 7, 0, 0],
        b'/' => [1, 1, 2, 4, 4],
        b'.' => [0, 0, 0, 0, 2],
        b':' => [0, 2, 0, 2, 0],
        b'!' => [2, 2, 2, 0, 2],
        _ => [0, 0, 0, 0, 0],
    }
}

fn atlas_text(frame: &mut Frame, x: i32, y: i32, scale: i32, bytes: &[u8]) -> bool {
    if scale <= 0i32 || !crate::host_v2::font_text_enabled() {
        return false;
    }
    if scale > 4i32 {
        return false;
    }
    let mut codepoints: Vec<u32> = Vec::new();
    codepoints.resize(bytes.len(), 0u32);
    let mut index = 0usize;
    while index < bytes.len() {
        let value = bytes[index];
        let codepoint = if value >= b'a' && value <= b'z' {
            (value - 32u8) as u32
        } else {
            value as u32
        };
        codepoints[index] = codepoint;
        index += 1usize;
    }
    let measured = crate::host_v2::font_measure(&codepoints, 0u32);
    let mut glyph_advance = 6u32;
    if let Some((measured_advance, measured_count)) = measured {
        if measured_count > 0u32 && measured_count as usize == codepoints.len() {
            glyph_advance = measured_advance / measured_count;
        }
    }
    let mut cursor = x;
    index = 0usize;
    while index < codepoints.len() {
        match crate::host_v2::font_glyph_image(codepoints[index], scale as u32) {
            Some((image, width, height)) => {
                rect(frame, image, cursor, y, width as i32, height as i32);
                cursor += glyph_advance as i32 * scale;
            }
            None => {
                cursor += 4i32 * scale;
            }
        }
        index += 1usize;
    }
    true
}

pub fn text(frame: &mut Frame, ink: u64, x: i32, y: i32, scale: i32, bytes: &[u8]) {
    if atlas_text(frame, x, y, scale, bytes) {
        return;
    }
    let mut cursor = x;
    let mut index = 0usize;
    while index < bytes.len() {
        let shape = glyph(bytes[index]);
        let mut row = 0usize;
        while row < 5 {
            let bits = shape[row];
            let mut column = 0usize;
            while column < 3 {
                if (bits & (1u8 << ((2 - column) as u32))) != 0 {
                    rect(
                        frame,
                        ink,
                        cursor + column as i32 * scale,
                        y + row as i32 * scale,
                        scale,
                        scale,
                    );
                }
                column += 1;
            }
            row += 1;
        }
        cursor += 4 * scale;
        index += 1;
    }
}

pub fn number(buffer: &mut [u8], mut value: u64) -> usize {
    let mut reverse = [0u8; 20];
    let mut digits = 0usize;
    if value == 0 {
        reverse[0] = b'0';
        digits = 1;
    }
    while value > 0 {
        reverse[digits] = (value % 10) as u8 + b'0';
        digits += 1;
        value /= 10;
    }
    let mut index = 0usize;
    while index < digits {
        buffer[index] = reverse[digits - 1 - index];
        index += 1;
    }
    digits
}

pub fn write_number(frame: &mut Frame, ink: u64, x: i32, y: i32, scale: i32, value: u64) {
    let mut buffer = [0u8; 20];
    let length = number(&mut buffer, value);
    text(frame, ink, x, y, scale, &buffer[..length]);
}
