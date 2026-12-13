// Sky (r_sky.c).
//
// Contract (fixed so the other renderer modules can call it):
// - `init_sky_map(render)`: R_InitSkyMap — set
//   render.skytexturemid = 100*FRACUNIT.
// - `draw_sky_plane(render, screen, wad, rdata, plane)`:
//   R_DrawSkyPlane — draw the sky visplane `plane` (index
//   into render.visplanes) using the sky texture column
//   (r_data::get_column on render.skytexture) at full
//   brightness. Called from r_plane::draw_planes when a
//   visplane's picnum == render.skyflatnum.
//
// Notes on the C source (r_sky.c / r_plane.c), for the next
// workers:
// - Upstream r_sky.c only defines R_InitSkyMap; the sky
//   drawing itself is inline in R_DrawPlanes (r_plane.c):
//   dc_iscale = pspriteiscale, dc_colormap = colormaps
//   (full bright, table 0 — offset 0 into Video.colormap),
//   dc_texturemid = skytexturemid, and per column the
//   angle (viewangle + xtoviewangle[x]) >> ANGLETOSKYSHIFT
//   selects the sky texture column, drawn with the plain
//   column drawer (whose &127 wrap this guest selects by
//   leaving dc_texheight at 0).
// - get_column masks the column by the sky texture's
//   widthmask, so the 0..1023 angle range wraps over the
//   256-wide SKY1 texture exactly as in C.

use crate::fixed::FRACUNIT;
use crate::r_data::get_column;
use crate::r_defs::{RData, ANGLETOSKYSHIFT};
use crate::r_draw::draw_column;
use crate::r_main::Render;
use crate::video::Video;
use crate::wad::Wad;

// R_InitSkyMap: the sky texture is centred 100 units
// below the view (in fixed point).
pub fn init_sky_map(render: &mut Render) {
    render.skytexturemid = 100 * FRACUNIT;
}

// R_DrawSkyPlane (the sky branch of R_DrawPlanes): draw
// visplane `plane` (index into render.visplanes) as sky.
// Out-of-range plane indices, empty planes, and columns
// outside the screen are skipped, never panicking.
pub fn draw_sky_plane(
    render: &mut Render,
    screen: &mut Video,
    wad: &Wad,
    rdata: &mut RData,
    plane: usize,
) {
    if plane >= render.num_visplanes {
        return;
    }
    let pl = render.visplanes[plane];
    if pl.minx > pl.maxx {
        return;
    }
    // Full bright, psprite scale, sky texture midpoint;
    // dc_texheight 0 selects the vanilla &127 column wrap.
    render.dc_iscale = render.pspriteiscale;
    render.dc_colormap = 0;
    render.dc_texturemid = render.skytexturemid;
    render.dc_texheight = 0;
    let mut x = pl.minx;
    while x <= pl.maxx {
        if x >= 0 && x < 320 {
            let yl = pl.top[x as usize] as i32;
            let yh = pl.bottom[x as usize] as i32;
            if yl <= yh {
                let angle =
                    (render.viewangle.wrapping_add(render.xtoviewangle[x as usize]))
                        >> ANGLETOSKYSHIFT;
                render.dc_x = x;
                render.dc_yl = yl;
                render.dc_yh = yh;
                let column = get_column(rdata, wad, render.skytexture, angle as i32);
                draw_column(render, screen, &column);
            }
        }
        x = x + 1;
    }
}
