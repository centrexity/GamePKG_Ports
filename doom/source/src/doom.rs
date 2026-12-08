// The DOOM engine state.
//
// All engine state lives here (no `static mut` — it needs unsafe).
// Subsystems are separate modules (wad, zone, random, video, input)
// whose state is owned by this struct; the game core (d_main,
// g_game, p_*, r_*, m_*, s_sound) lands in `doom/` modules in
// later phases and their state joins this struct then.
//
// Phase 1: WAD + palette + title screen (TITLEPIC). The game state
// machine, menu, demo playback and gameplay arrive in phase 2.

use crate::input;
use crate::random;
use crate::v_video;
use crate::video;
use crate::wad;
use crate::zone;

pub struct Doom {
    pub wad: wad::Wad,
    pub zone: zone::Zone,
    pub random: random::Random,
    pub video: video::Video,
    pub keys: input::DoomKeys,
    pub tic: u32,
    pub time_ms: u32,
}

impl Doom {
    pub fn new(wad_bytes: Vec<u8>) -> Result<Doom, wad::WadError> {
        let wad = wad::Wad::open(wad_bytes)?;
        let mut video = video::Video::new();
        video.load_palette(&wad);
        video.load_colormap(&wad);
        Ok(Doom {
            wad: wad,
            zone: zone::Zone::new(16 * 1024 * 1024),
            random: random::Random::new(),
            video: video,
            keys: input::DoomKeys::new(),
            tic: 0,
            time_ms: 0,
        })
    }

    // One 35 Hz game tic. Phase 1 renders the title screen; the
    // game state machine (g_game) replaces this body in phase 2.
    pub fn tick(&mut self) {
        self.tic = self.tic.wrapping_add(1);
        self.time_ms = self.time_ms.wrapping_add(1000 / 35);
        self.render_title();
    }

    // Draw the TITLEPIC patch at (0, 0) into the framebuffer.
    // TITLEPIC is a full 320x200 patch, so this is the whole
    // title background (the menu and demo draw over it in
    // phase 2).
    pub fn render_title(&mut self) {
        if let Some(idx) = self.wad.find_str("TITLEPIC") {
            let patch = self.wad.data(idx);
            v_video::draw_patch(&mut self.video, 0, 0, patch);
        }
    }
}
