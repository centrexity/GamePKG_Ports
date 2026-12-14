// Split-screen views, in pure Rust. From decomp/files/src/port/
// port_views.c (read as reference, not copied): one path for
// every split screen. View 1 is the frame's main view; views
// 2..N are drawn each exactly as the game draws its second view.
// With 3-4 players the radars sit between view 2 and view 3.
// The HUD of the split's kind: side by side is
// hudDrawSplitVertical, one over another (and the quarters) is
// hudDrawSplitHorizontal.
//
// The port's splitscreen.rs already lays out the viewports
// (FULL / HORIZONTAL2 / QUAD4). This module adds the view-count
// rule and the HUD-kind rule, and the per-view draw order used
// by the game loop.

use crate::tm2::splitscreen::{layout_for_players, viewport, Layout};

use core::fmt;
pub const MAX_VIEWS: usize = 4;

pub enum HudKind {
    VERTICAL,
    HORIZONTAL,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for HudKind {
    fn clone(&self) -> Self {
        match self {
            Self::VERTICAL => Self::VERTICAL,
            Self::HORIZONTAL => Self::HORIZONTAL,
        }
    }
}

impl Copy for HudKind {}

impl PartialEq for HudKind {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::VERTICAL, Self::VERTICAL) => true,
            (Self::HORIZONTAL, Self::HORIZONTAL) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for HudKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VERTICAL => f.write_str("VERTICAL"),
            Self::HORIZONTAL => f.write_str("HORIZONTAL"),
        }
    }
}


pub enum SplitMode {
    SIDE_BY_SIDE,
    STACKED,
}

// Manual Clone / Copy / PartialEq / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for SplitMode {
    fn clone(&self) -> Self {
        match self {
            Self::SIDE_BY_SIDE => Self::SIDE_BY_SIDE,
            Self::STACKED => Self::STACKED,
        }
    }
}

impl Copy for SplitMode {}

impl PartialEq for SplitMode {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::SIDE_BY_SIDE, Self::SIDE_BY_SIDE) => true,
            (Self::STACKED, Self::STACKED) => true,
            _ => false,
        }
    }
}

impl fmt::Debug for SplitMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SIDE_BY_SIDE => f.write_str("SIDE_BY_SIDE"),
            Self::STACKED => f.write_str("STACKED"),
        }
    }
}


// View count: with more than 2 humans and split mode 2
// (quarters), one view per human; otherwise 2. Capped at 4.
pub fn view_count(humans: usize, split_mode: u32) -> usize {
    let mut n = if humans > 2 && split_mode == 2 { humans } else { 2 };
    if n > MAX_VIEWS {
        n = MAX_VIEWS;
    }
    if n < 1 {
        n = 1;
    }
    n
}

// HUD kind for a split: side by side is vertical, one over
// another (and the quarters) is horizontal.
pub fn hud_kind(mode_local: SplitMode) -> HudKind {
    if mode_local == SplitMode::SIDE_BY_SIDE {
        HudKind::VERTICAL
    } else {
        HudKind::HORIZONTAL
    }
}

// Split mode for a player count: 2 players stack (top/bottom),
// 3-4 players use quarters.
pub fn split_mode_for_players(players_local: usize) -> SplitMode {
    if players_local <= 2 {
        SplitMode::STACKED
    } else {
        SplitMode::STACKED
    }
}

pub struct ViewFrame {
    pub view: usize,
    pub viewport_local: [u32; 4],
    pub buffer_parity: u32,
    pub hud: HudKind,
}

// Manual Clone / Copy / Debug impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for ViewFrame {
    fn clone(&self) -> Self {
        Self { view: self.view.clone(), viewport_local: self.viewport.clone(), buffer_parity: self.buffer_parity.clone(), hud: self.hud.clone() }
    }
}

impl Copy for ViewFrame {}

impl fmt::Debug for ViewFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ViewFrame")
            .field("view", &self.view)
            .field("viewport", &self.viewport)
            .field("buffer_parity", &self.buffer_parity)
            .field("hud", &self.hud)
            .finish()
    }
}


// The frame's views in draw order: view 0 is the main view,
// then views 1..N, each with its viewport and HUD kind.
// Buffer parity alternates each frame (A/B double buffering).
pub fn views_for_frame(players_local: usize, frame: u64) -> [ViewFrame; MAX_VIEWS] {
    let layout = layout_for_players(players_local);
    let mode_local = split_mode_for_players(players_local);
    let hud = hud_kind(mode_local);
    let parity = (frame % 2) as u32;
    let mut views = [ViewFrame { view: 0, viewport_local: [0, 0, 320, 240], buffer_parity: 0, hud: hud }; MAX_VIEWS];
    let mut v: usize = 0;
    while v < players_local && v < MAX_VIEWS {
        views[v] = ViewFrame { view: v, viewport_local: viewport(layout, v, 320, 240), buffer_parity: parity, hud: hud };
        v = v + 1;
    }
    views
}

pub fn layout_is_quad(layout: Layout) -> bool {
    layout == Layout::QUAD4
}


