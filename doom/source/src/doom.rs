// The DOOM engine state.
//
// All engine state lives here (no `static mut` — it needs unsafe).
// Subsystems are separate modules (wad, zone, random, video, input)
// whose state is owned by this struct; the game core (d_main,
// g_game, m_menu, hu_stuff) is here in phase 2, and gameplay
// (p_*) and the renderer (r_*) land in later phases.
//
// Phase 2: startup (d_iwad / d_main), the game state machine
// (g_game), the menu (m_menu), HUD messages (hu_stuff) and demo
// playback. Boot to the title screen, attract demo playing,
// working menu. The renderer (phase 4) and sound (phase 5)
// are still out.

use crate::d_iwad::{identify_game, GameIdentity};
use crate::g_game::Game;
use crate::hu_stuff::Hu;
use crate::input;
use crate::m_menu::{key_char, Menu};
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
    pub identity: GameIdentity,
    pub game: Game,
    pub menu: Menu,
    pub hu: Hu,
    pub prev_keys: [bool; 256],
}

impl Doom {
    pub fn new(wad_bytes: Vec<u8>) -> Result<Doom, wad::WadError> {
        let wad = wad::Wad::open(wad_bytes)?;
        let mut doom = Doom::from_wad(wad)?;
        doom.start_title();
        Ok(doom)
    }

    // Build without starting the title (the -playdemo path:
    // vanilla calls G_DeferedPlayDemo and D_DoomLoop directly
    // without D_StartTitle, so a demo deferred before the
    // first tic is not clobbered by the attract advance).
    pub fn new_no_title(wad_bytes: Vec<u8>) -> Result<Doom, wad::WadError> {
        let wad = wad::Wad::open(wad_bytes)?;
        Doom::from_wad(wad)
    }

    // The testable half of Doom::new: build from an
    // already-opened WAD. Does not start the title; the
    // caller starts it (Doom::new) or defers a demo instead.
    pub fn from_wad(wad: wad::Wad) -> Result<Doom, wad::WadError> {
        let identity = match identify_game(&wad) {
            Some(id) => id,
            None => return Err(wad::WadError::UnknownIwad),
        };
        let mut video = video::Video::new();
        video.load_palette(&wad);
        video.load_colormap(&wad);
        let mut doom = Doom {
            wad: wad,
            zone: zone::Zone::new(16 * 1024 * 1024),
            random: random::Random::new(),
            video: video,
            keys: input::DoomKeys::new(),
            tic: 0,
            time_ms: 0,
            identity: identity,
            game: Game::new(),
            menu: Menu::new(),
            hu: Hu::new(),
            prev_keys: [false; 256],
        };
        doom.menu_init();
        doom.hu_init();
        Ok(doom)
    }

    // One 35 Hz game tic (d_loop.c TryRunTics + D_Display):
    // events, then the game tic (an attract advance if one
    // was queued, then G_Ticker), then the menu ticker, then
    // the display. The C code builds the ticcmd in
    // TryRunTics for the *next* tic; the guest builds and
    // consumes it in the same tic (see g_game.rs), so live
    // input is one tic fresher. Demo playback is unaffected.
    pub fn tick(&mut self) {
        self.tic = self.tic.wrapping_add(1);
        self.time_ms = self.time_ms.wrapping_add(1000 / 35);
        self.process_events();
        if self.game.advance_demo {
            self.do_advance_demo();
        }
        self.g_ticker();
        self.menu_ticker();
        self.display();
    }

    // D_ProcessEvents (d_loop.c): feed each key-down edge
    // (down now, up last tic) to the menu first, then the
    // game. Edges are scanned in ascending key-code order,
    // so simultaneous keys are deterministic.
    fn process_events(&mut self) {
        let mut key: u16 = 0;
        while key < 256 {
            let k = key as u8;
            let down = self.keys.is_down(k);
            let was = self.prev_keys[key as usize];
            if down && !was {
                let ch = key_char(k);
                if !self.menu_responder(k, ch) {
                    self.g_responder(k, ch);
                }
            }
            key = key + 1;
        }
        self.prev_keys = self.keys.pressed;
    }

    // Draw the TITLEPIC patch at (0, 0) into the framebuffer.
    // TITLEPIC is a full 320x200 patch, so this is the whole
    // title background. Used by --title (the title framehash
    // baseline); the attract loop draws the same patch
    // through D_PageDrawer in tick().
    pub fn render_title(&mut self) {
        if let Some(idx) = self.wad.find_str("TITLEPIC") {
            let patch = self.wad.data(idx);
            v_video::draw_patch(&mut self.video, 0, 0, patch);
        }
    }
}
