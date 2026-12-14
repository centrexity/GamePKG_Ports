// RDP state: the color-image / framebuffer target.
//
// Source: `hd.c` (`gDPSetColorImage(..., 320, ...)` on the
// double-buffered `D_hd_code_80358050[2]`) and `sched.c`
// (`osViSwapBuffer`). The RDP draws into a 320-wide RGBA16
// framebuffer; the VI displays it. The port reproduces the same
// target and hands the finished frame to the host present path.

// Internal framebuffer width in pixels (VI width).
pub const RDP_WIDTH: u32 = 320;
// Internal framebuffer height in pixels (VI height, NTSC LAN1).
pub const RDP_HEIGHT: u32 = 240;
// Bytes per pixel for RGBA16.
pub const RDP_BYTES_PER_PIXEL: u32 = 2;
// Bytes per framebuffer scanline.
pub const RDP_STRIDE_BYTES: u32 = RDP_WIDTH * RDP_BYTES_PER_PIXEL;
// Bytes per framebuffer (one buffer of the double buffer).
pub const RDP_FRAME_BYTES: u32 = RDP_STRIDE_BYTES * RDP_HEIGHT;

// N64 image formats used by `gDPSetColorImage`.
pub enum ImageFormat {
    RGBA,
    YUV,
    CI,
    IA,
    I,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for ImageFormat {
    fn clone(&self) -> Self {
        match self {
            Self::RGBA => Self::RGBA,
            Self::YUV => Self::YUV,
            Self::CI => Self::CI,
            Self::IA => Self::IA,
            Self::I => Self::I,
        }
    }
}
impl Copy for ImageFormat {}
impl PartialEq for ImageFormat {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::RGBA, Self::RGBA) => true,
            (Self::YUV, Self::YUV) => true,
            (Self::CI, Self::CI) => true,
            (Self::IA, Self::IA) => true,
            (Self::I, Self::I) => true,
            _ => false,
        }
    }
}
impl Eq for ImageFormat {}

// N64 image sizes used by `gDPSetColorImage`.
pub enum ImageSize {
    FOUR_BIT,
    EIGHT_BIT,
    SIXTEEN_BIT,
    THIRTY_TWO_BIT,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for ImageSize {
    fn clone(&self) -> Self {
        match self {
            Self::FOUR_BIT => Self::FOUR_BIT,
            Self::EIGHT_BIT => Self::EIGHT_BIT,
            Self::SIXTEEN_BIT => Self::SIXTEEN_BIT,
            Self::THIRTY_TWO_BIT => Self::THIRTY_TWO_BIT,
        }
    }
}
impl Copy for ImageSize {}
impl PartialEq for ImageSize {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::FOUR_BIT, Self::FOUR_BIT) => true,
            (Self::EIGHT_BIT, Self::EIGHT_BIT) => true,
            (Self::SIXTEEN_BIT, Self::SIXTEEN_BIT) => true,
            (Self::THIRTY_TWO_BIT, Self::THIRTY_TWO_BIT) => true,
            _ => false,
        }
    }
}
impl Eq for ImageSize {}

impl ImageSize {
    pub fn bytes_per_pixel(&self) -> u32 {
        if *self == ImageSize::FOUR_BIT {
            1
        } else if *self == ImageSize::EIGHT_BIT {
            1
        } else if *self == ImageSize::SIXTEEN_BIT {
            2
        } else {
            4
        }
    }
}

// The RDP color-image target: format, size, width, and which of
// the two framebuffers is currently being drawn.
pub struct ColorImage {
    pub format: ImageFormat,
    pub size: ImageSize,
    pub width: u32,
    pub buffer: usize,
}

// Manual trait impls: the GamePKG source scanner rejects
// derive attributes, so these replace the derived impls.
impl Clone for ColorImage {
    fn clone(&self) -> Self {
        Self {
            format: self.format.clone(),
            size: self.size.clone(),
            width: self.width.clone(),
            buffer: self.buffer.clone(),
        }
    }
}
impl Copy for ColorImage {}
impl PartialEq for ColorImage {
    fn eq(&self, other: &Self) -> bool {
        self.format == other.format && self.size == other.size && self.width == other.width && self.buffer == other.buffer
    }
}
impl Eq for ColorImage {}

impl ColorImage {
    // The game's real target: RGBA, 16-bit, 320 wide.
    pub fn game_default(buffer: usize) -> ColorImage {
        ColorImage {
            format: ImageFormat::RGBA,
            size: ImageSize::SIXTEEN_BIT,
            width: RDP_WIDTH,
            buffer: buffer % 2,
        }
    }

    // Bytes for one scanline of this target.
    pub fn stride_bytes(&self) -> u32 {
        self.width * self.size.bytes_per_pixel()
    }
}

// Double-buffer swap: returns the buffer the VI will display
// next (the one just finished) and the buffer the RDP draws next.
pub fn swap_buffers(current: usize) -> (usize, usize) {
    let display = current % 2;
    let draw = (current + 1) % 2;
    (display, draw)
}

