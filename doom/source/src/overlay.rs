// Backtick stats overlay (package path only).
//
// Adapted from the TM2 overlay (~/workspace/gamepkg-ports/
// twisted-metal-2/source/src/overlay.rs): the same 3x5 pixel
// font rendered as solid draw_rect calls on the host's 640x480
// tick canvas, after the game's draw_image, so it sits on top.
// There is no host text API in GamePKG 0.1.38 (tick2d.rs offers
// draw_clear / draw_rect / draw_circle / draw_image / draw_clip
// only). One font pixel is a 2x2 canvas rect; a character cell
// is 8 wide, lines are 12 apart. Worst case is 3 lines x 22
// chars x ~9 lit pixels, about 600 rects, well under the host's
// 4096-draw cap.
//
// Lines shown (DOOM's numbers, same units as TM2):
//   "<ms>.<tenths>MS <fps>FPS" frame time from
//                              crate::native_tick::nt_frame_time_us() and
//                              fps = 1e6 / frame us
//   "TIC <tic>"                35 Hz game tic counter
//   "F <frame> <s>X <w>X<h>"   loop frame, render scale, window px
// When the overlay is off, present() queues no extra draws at
// all, so the framebuffer and the framehash are untouched.

pub struct OverlayStats {
    pub frame_ms_tenths: u32,
    pub fps: u32,
    pub tic: u32,
    pub frame: u64,
    pub scale: u32,
    pub win_w: u32,
    pub win_h: u32,
}

const PANEL_X: f32 = 8.0;
const PANEL_Y: f32 = 8.0;
const PANEL_W: f32 = 184.0;
const PANEL_H: f32 = 44.0;
const TEXT_X: f32 = 12.0;
const TEXT_Y: f32 = 12.0;
const CHAR_W: f32 = 8.0;
const LINE_H: f32 = 12.0;
const PIXEL: f32 = 2.0;

const PANEL_RGBA: u32 = 0x000000ff;
const TEXT_RGBA: u32 = 0x00ff00ff;

// 3x5 glyphs, one byte per row, low 3 bits left to right.
// Only the characters the three overlay lines use.
fn glyph_rows(ch: u8) -> [u8; 5] {
    match ch {
        b'0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        b'1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        b'2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        b'3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        b'4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        b'5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        b'6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        b'7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        b'8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        b'9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        b'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        b'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        b'C' => [0b011, 0b100, 0b100, 0b100, 0b011],
        b'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        b'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        b'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        b'G' => [0b011, 0b100, 0b101, 0b101, 0b011],
        b'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        b'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        b'J' => [0b001, 0b001, 0b001, 0b101, 0b010],
        b'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        b'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        b'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        b'N' => [0b101, 0b111, 0b101, 0b101, 0b101],
        b'O' => [0b010, 0b101, 0b101, 0b101, 0b010],
        b'P' => [0b110, 0b101, 0b110, 0b100, 0b100],
        b'Q' => [0b010, 0b101, 0b101, 0b010, 0b001],
        b'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        b'S' => [0b011, 0b100, 0b010, 0b001, 0b110],
        b'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        b'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        b'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        b'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        b'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        b'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        b'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        b'.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        b':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        b'/' => [0b001, 0b001, 0b010, 0b100, 0b100],
        b'-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        b'%' => [0b101, 0b001, 0b010, 0b100, 0b101],
        _ => [0b000, 0b000, 0b000, 0b000, 0b000],
    }
}

// Append a decimal u64 to a stack buffer; returns the new length.
fn push_u64(buf: &mut [u8; 64], mut len: usize, mut value: u64) -> usize {
    let mut digits = [0u8; 20];
    let mut n: usize = 0;
    if value == 0 {
        digits[0] = b'0';
        n = 1;
    } else {
        while value > 0 {
            digits[n] = b'0' + (value % 10) as u8;
            value = value / 10;
            n = n + 1;
        }
    }
    while n > 0 {
        n = n - 1;
        if len < buf.len() {
            buf[len] = digits[n];
            len = len + 1;
        }
    }
    len
}

fn push_str(buf: &mut [u8; 64], mut len: usize, text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() {
        if len < buf.len() {
            buf[len] = bytes[i];
            len = len + 1;
        }
        i = i + 1;
    }
    len
}

// Line 1: "<ms>.<tenths>MS <fps>FPS"
fn build_line1(stats: &OverlayStats, buf: &mut [u8; 64]) -> usize {
    let mut len: usize = 0;
    len = push_u64(buf, len, (stats.frame_ms_tenths / 10) as u64);
    len = push_str(buf, len, ".");
    len = push_u64(buf, len, (stats.frame_ms_tenths % 10) as u64);
    len = push_str(buf, len, "MS ");
    len = push_u64(buf, len, stats.fps as u64);
    len = push_str(buf, len, "FPS");
    len
}

// Line 2: "TIC <tic>"
fn build_line2(stats: &OverlayStats, buf: &mut [u8; 64]) -> usize {
    let mut len: usize = 0;
    len = push_str(buf, len, "TIC ");
    len = push_u64(buf, len, stats.tic as u64);
    len
}

// Line 3: "F <frame> <scale>X <win_w>X<win_h>"
fn build_line3(stats: &OverlayStats, buf: &mut [u8; 64]) -> usize {
    let mut len: usize = 0;
    len = push_str(buf, len, "F ");
    len = push_u64(buf, len, stats.frame);
    len = push_str(buf, len, " ");
    len = push_u64(buf, len, stats.scale as u64);
    len = push_str(buf, len, "X ");
    len = push_u64(buf, len, stats.win_w as u64);
    len = push_str(buf, len, "X");
    len = push_u64(buf, len, stats.win_h as u64);
    len
}

fn draw_text(x: f32, y: f32, text: &[u8]) {
    let mut i: usize = 0;
    while i < text.len() {
        let rows = glyph_rows(text[i]);
        let cx = x + (i as f32) * CHAR_W;
        let mut r: usize = 0;
        while r < 5 {
            let mut c: usize = 0;
            while c < 3 {
                if rows[r] & (0b100 >> c) != 0 {
                    let _ = crate::native_tick::nt_draw_rect(
                        cx + (c as f32) * PIXEL,
                        y + (r as f32) * PIXEL,
                        PIXEL,
                        PIXEL,
                        TEXT_RGBA,
                    );
                }
                c = c + 1;
            }
            r = r + 1;
        }
        i = i + 1;
    }
}

pub fn draw_overlay(stats: &OverlayStats) {
    let _ = crate::native_tick::nt_draw_rect(PANEL_X, PANEL_Y, PANEL_W, PANEL_H, PANEL_RGBA);
    let mut line = [0u8; 64];
    let len = build_line1(stats, &mut line);
    draw_text(TEXT_X, TEXT_Y, &line[..len]);
    let mut line = [0u8; 64];
    let len = build_line2(stats, &mut line);
    draw_text(TEXT_X, TEXT_Y + LINE_H, &line[..len]);
    let mut line = [0u8; 64];
    let len = build_line3(stats, &mut line);
    draw_text(TEXT_X, TEXT_Y + 2.0 * LINE_H, &line[..len]);
}
