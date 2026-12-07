//! RDP state: the color-image / framebuffer target.
//!
//! Source: `hd.c` (`gDPSetColorImage(..., 320, ...)` on the
//! double-buffered `D_hd_code_80358050[2]`) and `sched.c`
//! (`osViSwapBuffer`). The RDP draws into a 320-wide RGBA16
//! framebuffer; the VI displays it. The port reproduces the same
//! target and hands the finished frame to the host present path.

/// Internal framebuffer width in pixels (VI width).
pub const RDP_WIDTH: u32 = 320;
/// Internal framebuffer height in pixels (VI height, NTSC LAN1).
pub const RDP_HEIGHT: u32 = 240;
/// Bytes per pixel for RGBA16.
pub const RDP_BYTES_PER_PIXEL: u32 = 2;
/// Bytes per framebuffer scanline.
pub const RDP_STRIDE_BYTES: u32 = RDP_WIDTH * RDP_BYTES_PER_PIXEL;
/// Bytes per framebuffer (one buffer of the double buffer).
pub const RDP_FRAME_BYTES: u32 = RDP_STRIDE_BYTES * RDP_HEIGHT;

/// N64 image formats used by `gDPSetColorImage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    Rgba,
    Yuv,
    Ci,
    Ia,
    I,
}

/// N64 image sizes used by `gDPSetColorImage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageSize {
    FourBit,
    EightBit,
    SixteenBit,
    ThirtyTwoBit,
}

impl ImageSize {
    pub fn bytes_per_pixel(&self) -> u32 {
        if *self == ImageSize::FourBit {
            1
        } else if *self == ImageSize::EightBit {
            1
        } else if *self == ImageSize::SixteenBit {
            2
        } else {
            4
        }
    }
}

/// The RDP color-image target: format, size, width, and which of
/// the two framebuffers is currently being drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorImage {
    pub format: ImageFormat,
    pub size: ImageSize,
    pub width: u32,
    pub buffer: usize,
}

impl ColorImage {
    /// The game's real target: RGBA, 16-bit, 320 wide.
    pub fn game_default(buffer: usize) -> ColorImage {
        ColorImage {
            format: ImageFormat::Rgba,
            size: ImageSize::SixteenBit,
            width: RDP_WIDTH,
            buffer: buffer % 2,
        }
    }

    /// Bytes for one scanline of this target.
    pub fn stride_bytes(&self) -> u32 {
        self.width * self.size.bytes_per_pixel()
    }
}

/// Double-buffer swap: returns the buffer the VI will display
/// next (the one just finished) and the buffer the RDP draws next.
pub fn swap_buffers(current: usize) -> (usize, usize) {
    let display = current % 2;
    let draw = (current + 1) % 2;
    (display, draw)
}

