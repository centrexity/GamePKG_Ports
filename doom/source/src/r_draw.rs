// Low-level column / span drawing (r_draw.c).
//
// The draw functions take the column / flat bytes as slice
// parameters (the C dc_source / ds_source globals); the
// colormap is the Render.dc_colormap / ds_colormap offset
// into Video.colormap. Destination index is y*320 + x.
// Low-detail variants are not implemented (detailshift is
// always 0; the port has no detail setting).
//
// Contract (fixed so the other renderer modules can call it):
// - `draw_column(render, screen, source)`: draw the column
//   described by render.dc_x/dc_yl/dc_yh/dc_iscale/
//   dc_texturemid/dc_texheight, sampling `source` (a 128-byte
//   texture column, or a sprite patch column), through
//   render.dc_colormap. The texture-mid / iscale math and the
//   fractional error correction (frac += fracstep on the
//   *last* row only, when yl <= yh) follow R_DrawColumn
//   exactly; the sprite-column variant (which uses
//   dc_texturemid - FixedDiv(...) and no texheight wrap) is
//   a separate function, `draw_sprite_column`, because the
//   C code has two different column loops (R_DrawColumn vs
//   the sprite path in R_DrawMaskedColumn / R_DrawPSprite).
// - `draw_fuzz_column(render, screen)`: the spectre fuzz
//   column (R_DrawFuzzColumn), using render.fuzzoffset /
//   fuzzpos and the framebuffer itself as the source.
// - `draw_translated_column(render, screen, source)`: the
//   player-colour translated column (R_DrawTranslatedColumn),
//   using render.translations[render.dc_translation].
// - `draw_span(render, screen, source)`: draw the flat span
//   described by render.ds_y/ds_x1/ds_x2/ds_xfrac/ds_yfrac/
//   ds_xstep/ds_ystep, sampling the 64x64 flat `source`,
//   through render.ds_colormap.
// - `init_buffer(render)`: fill render.fuzzoffset from the
//   C FUZZOFF table (the C R_InitBuffer also sets ylookup /
//   columnofs, which the guest does not keep).
// - `init_translation_tables(render)`: fill
//   render.translations from the three hardcoded C tables
//   in r_draw.c (player colour translations).
// - `fill_back_screen(render, screen, wad, rdata)`: draw the
//   full 320x200 backscreen (flat + patches) into
//   screen.frame. Called once on entering a level; the level
//   render only touches rows 0..167, so the backscreen
//   (rows 168..199, the status-bar area) stays in place.
// - `draw_view_border(render, screen)`: a no-op in the guest:
//   the view is full width (320) and R_FillBackScreen has
//   already drawn the whole screen into screen.frame, so
//   there is no border to copy per frame.
//
// Notes on the C source (r_draw.c / r_things.c), for the
// next workers — read these before calling the functions,
// because the task brief's shorthand differs from the
// upstream code in three places:
// - Upstream R_DrawColumn has no `dc_texheight` global and
//   no `frac %= texheight` step: it indexes the column with
//   `(frac >> FRACBITS) & 127`, which is the wrap for a
//   128-high texture, and it adds fracstep after *every*
//   row (the do/while loop runs yh-yl+1 times), not only
//   on the last row. This guest generalises the mask: when
//   `dc_texheight` is set, it is the texture height in
//   *fixed point* (the same units as Texture.textureheight,
//   i.e. height << FRACBITS, so r_segs can assign
//   `dc_texheight = textureheight[tex]` directly) and the
//   index is `(frac rem_euclid dc_texheight) >> FRACBITS`;
//   when it is 0 (unset) the vanilla `& 127` mask is used.
//   For a 128-high texture both give byte-identical
//   indices, including for negative frac. Tall textures
//   (> 128) therefore draw correctly instead of wrapping
//   at 128 as vanilla does.
// - Upstream has no FixedDiv in the sprite column path
//   either: R_DrawMaskedColumn adjusts dc_texturemid per
//   post with `basetexturemid - (topdelta << FRACBITS)` and
//   then calls the *same* R_DrawColumn loop. The guest
//   splits the loops because the sprite source is a patch
//   column, not a 128-byte texture column: `draw_sprite_column`
//   indexes `frac >> FRACBITS` directly, with no mask and
//   no texheight wrap, and skips rows whose index falls
//   outside the supplied slice. The per-post texturemid
//   adjustment is the caller's job, in
//   r_things::draw_masked_column, exactly as in C; this
//   function takes dc_texturemid as already adjusted.
// - R_FillBackScreen in C returns immediately when the
//   view is full width, and only tiles rows 0..167 of the
//   flat into a separate background buffer. The guest does
//   not take that early return (its header contract is to
//   draw the full 320x200 backscreen into screen.frame, so
//   the status-bar rows 168..199 keep the flat underneath
//   the status bar). The flat is FLOOR7_2 for DOOM and
//   GRNROCK for DOOM II, as in C; the guest picks
//   whichever of the two lumps the WAD actually holds.
//   The border patches are drawn at the C coordinates
//   with viewwindowx = viewwindowy = 0 (full-width view);
//   v_video::draw_patch clips, so the off-screen ones
//   (top / left / right bezels and most corners) draw
//   nothing, and only the bottom bezel strip at
//   y = viewheight is visible.
// - R_DrawFuzzColumn computes frac / fracstep in C but
//   never uses them for indexing (the source pixel comes
//   from the framebuffer at dest +/- 320); this guest
//   does not compute them. The fuzz colormap is colormap
//   table 6 (offset 6*256 into Video.colormap).
// - R_DrawTranslatedColumn in C also indexes the source
//   with `frac >> FRACBITS` directly (no & 127 mask);
//   this guest matches that, with out-of-range rows
//   skipped. dc_translation is an index 0..2 into
//   render.translations (clamped); the C pointer form is
//   translationtables - 256 + offset, which selects one
//   of the same three tables.
// - All draw functions clip to the 320x200 frame instead
//   of the C RANGECHECK error: a column or span partly
//   off screen draws its on-screen part and never
//   panics. A missing or short colormap leaves the
//   affected pixels unwritten instead of reading past
//   the colormap lump.

use crate::fixed::{FRACBITS};
use crate::r_data::flat_num_for_name;
use crate::r_defs::RData;
use crate::r_main::Render;
use crate::v_video;
use crate::video::{Video, SCREEN_H, SCREEN_W};
use crate::wad::Wad;

// FUZZOFF table (r_draw.c): 50 entries, each +320 or
// -320 (one framebuffer row down / up in the same
// column). Copied as data.
const FUZZOFF: [i32; 50] = [
    320, -320, 320, -320, 320, 320, -320, 320, 320, -320, 320, 320, 320, -320, 320, 320, 320, -320,
    -320, -320, -320, 320, -320, -320, 320, 320, 320, 320, -320, 320, -320, 320, 320, -320, -320,
    320, 320, -320, -320, -320, -320, 320, 320, 320, 320, -320, 320, 320, -320, 320,
];

// The colormap entry for a source index, or None when the
// colormap offset runs past the loaded COLORMAP lump.
fn colormap_at(screen: &Video, offset: usize, index: u8) -> Option<u8> {
    match screen.colormap.get(offset + (index as usize)) {
        Some(v) => Some(*v),
        None => None,
    }
}

// The texture-column index for a wall column (see the
// header note): texheight wrap in fixed-point units when
// dc_texheight is set, otherwise the vanilla & 127 mask.
fn wall_index(render: &Render, frac: i32) -> usize {
    if render.dc_texheight > 0 {
        let wrapped = frac.rem_euclid(render.dc_texheight);
        (wrapped >> FRACBITS) as usize
    } else {
        ((frac >> FRACBITS) & 127) as usize
    }
}

// R_DrawColumn: draw one wall column. The loop is the C
// do/while: it runs yh-yl+1 times (yl <= yh), frac
// advances by fracstep after every row including the
// last, and the destination is y*320+x.
pub fn draw_column(render: &mut Render, screen: &mut Video, source: &[u8]) {
    let count = render.dc_yh - render.dc_yl;
    if count < 0 {
        return;
    }
    let fracstep = render.dc_iscale;
    let mut frac = render
        .dc_texturemid
        .wrapping_add((render.dc_yl.wrapping_sub(render.centery)).wrapping_mul(fracstep));
    let x = render.dc_x;
    let colormap = render.dc_colormap;
    let mut y = render.dc_yl;
    while y <= render.dc_yh {
        if x >= 0 && x < (SCREEN_W as i32) && y >= 0 && y < (SCREEN_H as i32) {
            let idx = wall_index(render, frac);
            if idx < source.len() {
                let src = source[idx];
                match colormap_at(screen, colormap, src) {
                    Some(c) => {
                        screen.frame[(y as usize) * SCREEN_W + (x as usize)] = c;
                    }
                    None => {}
                }
            }
        }
        frac = frac.wrapping_add(fracstep);
        y = y + 1;
    }
}

// The sprite column loop (R_DrawMaskedColumn's per-post
// call into R_DrawColumn, split out as its own function
// because the source is a patch column, not a 128-byte
// texture column): same frac start as draw_column, but
// the index is frac >> FRACBITS directly — no mask, no
// texheight wrap — and rows indexing outside the slice
// are skipped. dc_texturemid must already carry the
// per-post adjustment (see the header note).
pub fn draw_sprite_column(render: &mut Render, screen: &mut Video, source: &[u8]) {
    let count = render.dc_yh - render.dc_yl;
    if count < 0 {
        return;
    }
    let fracstep = render.dc_iscale;
    let mut frac = render
        .dc_texturemid
        .wrapping_add((render.dc_yl.wrapping_sub(render.centery)).wrapping_mul(fracstep));
    let x = render.dc_x;
    let colormap = render.dc_colormap;
    let mut y = render.dc_yl;
    while y <= render.dc_yh {
        if x >= 0 && x < (SCREEN_W as i32) && y >= 0 && y < (SCREEN_H as i32) {
            let idx = frac >> FRACBITS;
            if idx >= 0 && (idx as usize) < source.len() {
                let src = source[idx as usize];
                match colormap_at(screen, colormap, src) {
                    Some(c) => {
                        screen.frame[(y as usize) * SCREEN_W + (x as usize)] = c;
                    }
                    None => {}
                }
            }
        }
        frac = frac.wrapping_add(fracstep);
        y = y + 1;
    }
}

// R_DrawFuzzColumn: the spectre / invisibility column.
// Borders are adjusted first (yl 0 -> 1, yh ==
// viewheight-1 -> viewheight-2), then each row copies
// the framebuffer pixel one row above or below (fuzzoffset
// table, advancing fuzzpos, wrapping at 50) through
// colormap table 6.
pub fn draw_fuzz_column(render: &mut Render, screen: &mut Video) {
    if render.dc_yl == 0 {
        render.dc_yl = 1;
    }
    let viewheight = if render.viewheight > 0 {
        render.viewheight
    } else {
        SCREEN_H as i32
    };
    if render.dc_yh == viewheight - 1 {
        render.dc_yh = viewheight - 2;
    }
    let count = render.dc_yh - render.dc_yl;
    if count < 0 {
        return;
    }
    let x = render.dc_x;
    let mut y = render.dc_yl;
    while y <= render.dc_yh {
        if x >= 0 && x < (SCREEN_W as i32) && y >= 0 && y < (SCREEN_H as i32) {
            let dest = (y as usize) * SCREEN_W + (x as usize);
            let off = render.fuzzoffset[render.fuzzpos];
            let src = (dest as i32) + off;
            if src >= 0 && (src as usize) < screen.frame.len() {
                let pixel = screen.frame[src as usize];
                match colormap_at(screen, 6 * 256, pixel) {
                    Some(c) => {
                        screen.frame[dest] = c;
                    }
                    None => {}
                }
            }
            render.fuzzpos = render.fuzzpos + 1;
            if render.fuzzpos >= 50 {
                render.fuzzpos = 0;
            }
        }
        y = y + 1;
    }
}

// R_DrawTranslatedColumn: the player-colour column. The
// source index is frac >> FRACBITS directly (no mask, as
// in C); the source byte is remapped through
// translations[dc_translation] before the colormap.
pub fn draw_translated_column(render: &mut Render, screen: &mut Video, source: &[u8]) {
    let count = render.dc_yh - render.dc_yl;
    if count < 0 {
        return;
    }
    let fracstep = render.dc_iscale;
    let mut frac = render
        .dc_texturemid
        .wrapping_add((render.dc_yl.wrapping_sub(render.centery)).wrapping_mul(fracstep));
    let x = render.dc_x;
    let colormap = render.dc_colormap;
    let table = if render.dc_translation > 2 {
        2
    } else {
        render.dc_translation
    };
    let mut y = render.dc_yl;
    while y <= render.dc_yh {
        if x >= 0 && x < (SCREEN_W as i32) && y >= 0 && y < (SCREEN_H as i32) {
            let idx = frac >> FRACBITS;
            if idx >= 0 && (idx as usize) < source.len() {
                let translated = render.translations[table][source[idx as usize] as usize];
                match colormap_at(screen, colormap, translated) {
                    Some(c) => {
                        screen.frame[(y as usize) * SCREEN_W + (x as usize)] = c;
                    }
                    None => {}
                }
            }
        }
        frac = frac.wrapping_add(fracstep);
        y = y + 1;
    }
}

// R_DrawSpan: draw one 64x64 flat span. position / step
// pack x in the top 16 bits and y in the bottom 16 bits
// (top 6 bits of each 16-bit part are the integer part,
// bottom 10 the fraction), exactly as in C; the spot is
// ((position >> 4) & 0x0fc0) | (position >> 26).
pub fn draw_span(render: &mut Render, screen: &mut Video, source: &[u8]) {
    if render.ds_x2 < render.ds_x1 {
        return;
    }
    let position: u32 = (((render.ds_xfrac as u32) << 10) & 0xffff0000)
        | (((render.ds_yfrac as u32) >> 6) & 0x0000ffff);
    let step: u32 = (((render.ds_xstep as u32) << 10) & 0xffff0000)
        | (((render.ds_ystep as u32) >> 6) & 0x0000ffff);
    let mut pos = position;
    let colormap = render.ds_colormap;
    let y = render.ds_y;
    let mut x = render.ds_x1;
    while x <= render.ds_x2 {
        if x >= 0 && x < (SCREEN_W as i32) && y >= 0 && y < (SCREEN_H as i32) {
            let ytemp = (pos >> 4) & 0x0fc0;
            let xtemp = pos >> 26;
            let spot = (xtemp | ytemp) as usize;
            if spot < source.len() {
                let src = source[spot];
                match colormap_at(screen, colormap, src) {
                    Some(c) => {
                        screen.frame[(y as usize) * SCREEN_W + (x as usize)] = c;
                    }
                    None => {}
                }
            }
        }
        pos = pos.wrapping_add(step);
        x = x + 1;
    }
}

// R_InitBuffer (the part the guest keeps): fill
// fuzzoffset from the FUZZOFF table. ylookup /
// columnofs are not kept by the guest (the draw
// functions compute y*320+x directly).
pub fn init_buffer(render: &mut Render) {
    let mut i: usize = 0;
    while i < 50 {
        render.fuzzoffset[i] = FUZZOFF[i];
        i = i + 1;
    }
}

// R_InitTranslationTables: the three hardcoded tables.
// The green ramp 0x70..0x7f maps to gray (0x60+),
// brown (0x40+) and red (0x20+); every other colour
// maps to itself in all three tables.
pub fn init_translation_tables(render: &mut Render) {
    let mut i: usize = 0;
    while i < 256 {
        if i >= 0x70 && i <= 0x7f {
            render.translations[0][i] = 0x60 + ((i & 0xf) as u8);
            render.translations[1][i] = 0x40 + ((i & 0xf) as u8);
            render.translations[2][i] = 0x20 + ((i & 0xf) as u8);
        } else {
            render.translations[0][i] = i as u8;
            render.translations[1][i] = i as u8;
            render.translations[2][i] = i as u8;
        }
        i = i + 1;
    }
}

// R_FillBackScreen (guest form — see the header note):
// tile the backscreen flat over the whole 320x200 frame,
// then draw the border patches at the C coordinates with
// a full-width view (viewwindowx = viewwindowy = 0).
// A missing flat or patch lump is skipped, leaving
// whatever was in the frame.
pub fn fill_back_screen(render: &mut Render, screen: &mut Video, wad: &Wad, rdata: &RData) {
    let floor72: [u8; 8] = [b'F', b'L', b'O', b'O', b'R', b'7', b'_', b'2'];
    let grnrock: [u8; 8] = [b'G', b'R', b'N', b'R', b'O', b'C', b'K', 0];
    let flat_num = flat_num_for_name(rdata, wad, &floor72);
    let flat_num = if flat_num >= 0 {
        flat_num
    } else {
        flat_num_for_name(rdata, wad, &grnrock)
    };
    if flat_num >= 0 {
        let lump = (rdata.firstflat + flat_num) as usize;
        let flat = wad.lump_bytes(lump);
        if flat.len() >= 4096 {
            let mut y: usize = 0;
            while y < SCREEN_H {
                let row = (y & 63) << 6;
                let mut x: usize = 0;
                while x < SCREEN_W {
                    screen.frame[y * SCREEN_W + x] = flat[row + (x & 63)];
                    x = x + 1;
                }
                y = y + 1;
            }
        }
    }
    let viewwidth = if render.scaledviewwidth > 0 {
        render.scaledviewwidth
    } else {
        SCREEN_W as i32
    };
    let viewheight = if render.viewheight > 0 {
        render.viewheight
    } else {
        168
    };
    // Top and bottom bezels (8-pixel patches, step 8).
    let mut x: i32 = 0;
    while x < viewwidth {
        if let Some(idx) = wad.find_str("BRDR_T") {
            v_video::draw_patch(screen, x, -8, wad.lump_bytes(idx));
        }
        if let Some(idx) = wad.find_str("BRDR_B") {
            v_video::draw_patch(screen, x, viewheight, wad.lump_bytes(idx));
        }
        x = x + 8;
    }
    // Left and right bezels.
    let mut y: i32 = 0;
    while y < viewheight {
        if let Some(idx) = wad.find_str("BRDR_L") {
            v_video::draw_patch(screen, -8, y, wad.lump_bytes(idx));
        }
        if let Some(idx) = wad.find_str("BRDR_R") {
            v_video::draw_patch(screen, viewwidth, y, wad.lump_bytes(idx));
        }
        y = y + 8;
    }
    // Corners.
    if let Some(idx) = wad.find_str("BRDR_TL") {
        v_video::draw_patch(screen, -8, -8, wad.lump_bytes(idx));
    }
    if let Some(idx) = wad.find_str("BRDR_TR") {
        v_video::draw_patch(screen, viewwidth, -8, wad.lump_bytes(idx));
    }
    if let Some(idx) = wad.find_str("BRDR_BL") {
        v_video::draw_patch(screen, -8, viewheight, wad.lump_bytes(idx));
    }
    if let Some(idx) = wad.find_str("BRDR_BR") {
        v_video::draw_patch(screen, viewwidth, viewheight, wad.lump_bytes(idx));
    }
}

// R_DrawViewBorder: a no-op in the guest (see the header
// comment). The parameters are kept so the signature
// matches the other draw entry points.
pub fn draw_view_border(render: &mut Render, screen: &mut Video) {
    let _ = render;
    let _ = screen;
}
