// 320x200 paletted framebuffer (v_video.c, i_video.c).
//
// The engine draws 8-bit palette indices into `frame`; `to_rgba`
// converts them through PLAYPAL palette 0 for presentation.
// PLAYPAL holds 14 palettes of 768 bytes (256*3); only palette 0
// is loaded here. COLORMAP is the 256x34 light-level table the
// renderer indexes later; it is loaded whole.

use crate::wad::Wad;
pub const SCREEN_W: usize = 320;
pub const SCREEN_H: usize = 200;
pub const SCREEN_SIZE: usize = SCREEN_W * SCREEN_H;

// One palette: 256 entries of 3 bytes (R, G, B).
pub const PALETTE_BYTES: usize = 256 * 3;

pub struct Video {
    pub frame: [u8; SCREEN_SIZE],
    pub palette: [u8; 256 * 3],
    // The whole PLAYPAL lump (14 palettes of 768 bytes),
    // kept so set_palette can switch palettes (status-bar
    // damage / bonus / radiation shifts). Empty when the
    // lump was missing or short.
    pub playpal: Vec<u8>,
    pub colormap: Vec<u8>,
}

// Find a lump's bytes by name, reading the WAD directory fields
// directly (the Wad struct's `data` / `lumps` are the source of
// truth; `find_str` / `data` are accessors over the same fields).
// Returns None when the lump is missing or its range runs past
// the end of the WAD image. Reading the fields directly keeps
// this usable against a hand-built Wad in tests while the
// sibling's Wad::open is still a stub.
pub(crate) fn lump_data<'a>(wad: &'a Wad, name: &str) -> Option<&'a [u8]> {
    let mut want = [0u8; 8];
    let bytes = name.as_bytes();
    let mut i: usize = 0;
    while i < bytes.len() && i < 8 {
        want[i] = bytes[i];
        i = i + 1;
    }
    let mut l: usize = 0;
    while l < wad.lumps.len() {
        if wad.lumps[l].name == want {
            let pos = wad.lumps[l].position as usize;
            let size = wad.lumps[l].size as usize;
            if pos > wad.data.len() || size > wad.data.len() - pos {
                return None;
            }
            return Some(&wad.data[pos..pos + size]);
        }
        l = l + 1;
    }
    None
}

impl Video {
    pub fn new() -> Video {
        Video {
            frame: [0u8; SCREEN_SIZE],
            palette: [0u8; 256 * 3],
            playpal: Vec::new(),
            colormap: Vec::new(),
        }
    }

    // Read PLAYPAL palette 0 (the first 768 bytes of the lump)
    // into self.palette, and keep the whole lump in playpal
    // for set_palette. False when the lump is missing or
    // short; the palette is left untouched in that case.
    pub fn load_palette(&mut self, wad: &Wad) -> bool {
        match lump_data(wad, "PLAYPAL") {
            Some(data) if data.len() >= PALETTE_BYTES => {
                let mut i: usize = 0;
                while i < PALETTE_BYTES {
                    self.palette[i] = data[i];
                    i = i + 1;
                }
                self.playpal.clear();
                let mut j: usize = 0;
                while j < data.len() {
                    self.playpal.extend([data[j]]);
                    j = j + 1;
                }
                true
            }
            _ => false,
        }
    }

    // I_SetPalette: select PLAYPAL palette `index` (0..13).
    // A no-op when the lump was never loaded or the index
    // is out of range.
    pub fn set_palette(&mut self, index: i32) {
        if index < 0 || index >= 14 {
            return;
        }
        let base = (index as usize) * PALETTE_BYTES;
        if self.playpal.len() < base + PALETTE_BYTES {
            return;
        }
        let mut i: usize = 0;
        while i < PALETTE_BYTES {
            self.palette[i] = self.playpal[base + i];
            i = i + 1;
        }
    }

    // Read the whole COLORMAP lump into self.colormap. False when
    // the lump is missing; the colormap is left untouched then.
    pub fn load_colormap(&mut self, wad: &Wad) -> bool {
        match lump_data(wad, "COLORMAP") {
            Some(data) => {
                self.colormap.clear();
                let mut i: usize = 0;
                while i < data.len() {
                    self.colormap.extend([data[i]]);
                    i = i + 1;
                }
                true
            }
            None => false,
        }
    }

    pub fn clear(&mut self, color: u8) {
        let mut i: usize = 0;
        while i < SCREEN_SIZE {
            self.frame[i] = color;
            i = i + 1;
        }
    }

    pub fn to_rgba(&self, out: &mut [u8; SCREEN_SIZE * 4]) {
        let mut i: usize = 0;
        while i < SCREEN_SIZE {
            let idx = self.frame[i] as usize;
            out[i * 4] = self.palette[idx * 3];
            out[i * 4 + 1] = self.palette[idx * 3 + 1];
            out[i * 4 + 2] = self.palette[idx * 3 + 2];
            out[i * 4 + 3] = 255;
            i = i + 1;
        }
    }
}

// ---- test-only WAD parsing -------------------------------------------
// Tests read the real WAD from disk (dev-only) and build a Wad
// from its directory, so they do not depend on Wad::open.
