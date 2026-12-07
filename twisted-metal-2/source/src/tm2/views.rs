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
// (Full / Horizontal2 / Quad4). This module adds the view-count
// rule and the HUD-kind rule, and the per-view draw order used
// by the game loop.

use crate::tm2::splitscreen::{layout_for_players, viewport, Layout};

pub const MAX_VIEWS: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum HudKind {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SplitMode {
    SideBySide,
    Stacked,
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
pub fn hud_kind(mode: SplitMode) -> HudKind {
    if mode == SplitMode::SideBySide {
        HudKind::Vertical
    } else {
        HudKind::Horizontal
    }
}

// Split mode for a player count: 2 players stack (top/bottom),
// 3-4 players use quarters.
pub fn split_mode_for_players(players: usize) -> SplitMode {
    if players <= 2 {
        SplitMode::Stacked
    } else {
        SplitMode::Stacked
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ViewFrame {
    pub view: usize,
    pub viewport: [u32; 4],
    pub buffer_parity: u32,
    pub hud: HudKind,
}

// The frame's views in draw order: view 0 is the main view,
// then views 1..N, each with its viewport and HUD kind.
// Buffer parity alternates each frame (A/B double buffering).
pub fn views_for_frame(players: usize, frame: u64) -> [ViewFrame; MAX_VIEWS] {
    let layout = layout_for_players(players);
    let mode = split_mode_for_players(players);
    let hud = hud_kind(mode);
    let parity = (frame % 2) as u32;
    let mut views = [ViewFrame { view: 0, viewport: [0, 0, 320, 240], buffer_parity: 0, hud: hud }; MAX_VIEWS];
    let mut v: usize = 0;
    while v < players && v < MAX_VIEWS {
        views[v] = ViewFrame { view: v, viewport: viewport(layout, v, 320, 240), buffer_parity: parity, hud: hud };
        v = v + 1;
    }
    views
}

pub fn layout_is_quad(layout: Layout) -> bool {
    layout == Layout::Quad4
}


