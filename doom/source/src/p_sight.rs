// Line of sight (p_sight.c).
//
// check_sight: reject-matrix fast path, then the sight
// traverser over the collected path_traverse intercepts.
//
// Guest rules: no derive, no unsafe, no closures. Indices,
// never borrowed references; while loops throughout.
//
// The contract specifies the sight traverser as "reject on
// any one-sided line or closed opening" (PTR_SightTraverse).
// The upstream p_sight.c in this tree implements the same
// check through the BSP (P_CrossSubsector), which additionally
// narrows the allowed slope range as it crosses two-sided
// lines with different floor / ceiling heights. This file
// implements the contract's traverser *plus* that slope
// narrowing, using the intercept frac exactly as
// P_CrossSubsector does (slope = FixedDiv(dz, frac), with
// the endpoint slopes as the initial bounds): a line that
// only partly blocks the view (a step, a low ceiling) must
// not blind the check, and the slope form is the upstream
// behaviour the contract's one-line summary abbreviates.
// One-sided lines and fully closed openings (openbottom >=
// opentop) still reject immediately, as specified.

use crate::doom::Doom;
use crate::fixed::{Fixed, fixed_div};
use crate::p_maputl::{line_opening, path_traverse, PT_ADDLINES};

// P_CheckSight: true if a straight line between t1 and t2
// is unobstructed.
pub fn check_sight(doom: &mut Doom, t1: usize, t2: usize) -> bool {
    // Reject-matrix fast path: determine the subsector
    // entries in the REJECT table.
    let s1;
    let s2;
    {
        let ss1 = doom.level.mobjs[t1].subsector;
        let ss2 = doom.level.mobjs[t2].subsector;
        if ss1 >= doom.level.subsectors.len() || ss2 >= doom.level.subsectors.len() {
            return false;
        }
        s1 = doom.level.subsectors[ss1].sector;
        s2 = doom.level.subsectors[ss2].sector;
    }
    let numsectors = doom.level.sectors.len();
    if s1 >= numsectors || s2 >= numsectors {
        return false;
    }
    let pnum = s1 * numsectors + s2;
    let bytenum = pnum >> 3;
    let bitnum = 1u8 << (pnum & 7);
    if bytenum < doom.level.reject.len() && doom.level.reject[bytenum] & bitnum != 0 {
        // Can't possibly be connected.
        return false;
    }
    // An unobstructed LOS is possible. Look from the eyes
    // of t1 to any part of t2.
    let t1x = doom.level.mobjs[t1].x;
    let t1y = doom.level.mobjs[t1].y;
    let t1z = doom.level.mobjs[t1].z;
    let t1height = doom.level.mobjs[t1].height;
    let t2x = doom.level.mobjs[t2].x;
    let t2y = doom.level.mobjs[t2].y;
    let t2z = doom.level.mobjs[t2].z;
    let t2height = doom.level.mobjs[t2].height;
    let sightzstart = t1z + t1height - (t1height >> 2);
    let mut topslope: Fixed = (t2z + t2height) - sightzstart;
    let mut bottomslope: Fixed = t2z - sightzstart;
    let intercepts = path_traverse(doom, t1x, t1y, t2x, t2y, PT_ADDLINES);
    let mut i: usize = 0;
    while i < intercepts.len() {
        let inter = intercepts[i];
        if inter.frac > crate::fixed::FRACUNIT {
            break;
        }
        let li = match inter.line {
            Some(l) => l,
            None => {
                i = i + 1;
                continue;
            }
        };
        // A one-sided line blocks sight outright.
        if doom.level.lines[li].backsector.is_none() {
            return false;
        }
        line_opening(doom, li);
        let opentop = doom.level.opentop;
        let openbottom = doom.level.openbottom;
        // Quick test for totally closed doors.
        if openbottom >= opentop {
            return false;
        }
        let frontsector = doom.level.lines[li].frontsector;
        let backsector = match doom.level.lines[li].backsector {
            Some(b) => b,
            None => return false,
        };
        let front_floor = doom.level.sectors[frontsector].floorheight;
        let front_ceil = doom.level.sectors[frontsector].ceilingheight;
        let back_floor = doom.level.sectors[backsector].floorheight;
        let back_ceil = doom.level.sectors[backsector].ceilingheight;
        if front_floor != back_floor {
            let slope = fixed_div(openbottom - sightzstart, inter.frac);
            if slope > bottomslope {
                bottomslope = slope;
            }
        }
        if front_ceil != back_ceil {
            let slope = fixed_div(opentop - sightzstart, inter.frac);
            if slope < topslope {
                topslope = slope;
            }
        }
        if topslope <= bottomslope {
            return false;
        }
        i = i + 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::d_iwad::Skill;
    use crate::doom::Doom;
    use crate::info::MobjType;
    use crate::p_setup::setup_level;
    use crate::video::{read_test_wad, test_wad_from_bytes};

    fn real_level() -> Option<Doom> {
        let bytes = read_test_wad()?;
        let wad = test_wad_from_bytes(bytes);
        let mut doom = Doom::from_wad(wad).ok()?;
        setup_level(&mut doom, 1, 1, 1, Skill::Medium);
        Some(doom)
    }

    fn player_mobj(doom: &Doom) -> Option<usize> {
        let mut i: usize = 0;
        while i < doom.level.mobjs.len() {
            if !doom.level.mobjs[i].removed
                && doom.level.mobjs[i].mobj_type == MobjType::Player
            {
                return Some(i);
            }
            i = i + 1;
        }
        None
    }

    fn sector_of(doom: &Doom, idx: usize) -> usize {
        let ss = doom.level.mobjs[idx].subsector;
        doom.level.subsectors[ss].sector
    }

    #[test]
    fn sight_to_self_is_open() {
        let mut doom = match real_level() {
            Some(d) => d,
            None => return,
        };
        let player = match player_mobj(&doom) {
            Some(p) => p,
            None => return,
        };
        assert!(check_sight(&mut doom, player, player));
    }

    #[test]
    fn sight_same_sector_is_open() {
        let mut doom = match real_level() {
            Some(d) => d,
            None => return,
        };
        let player = match player_mobj(&doom) {
            Some(p) => p,
            None => return,
        };
        let psector = sector_of(&doom, player);
        // Another mobj in the player's own sector (a pickup
        // or decoration in the start room) must be visible.
        let mut i: usize = 0;
        let mut found = false;
        while i < doom.level.mobjs.len() {
            if i != player
                && !doom.level.mobjs[i].removed
                && sector_of(&doom, i) == psector
            {
                found = true;
                assert!(check_sight(&mut doom, player, i));
                break;
            }
            i = i + 1;
        }
        if !found {
            return;
        }
    }

    #[test]
    fn sight_reject_matrix_blocks() {
        let mut doom = match real_level() {
            Some(d) => d,
            None => return,
        };
        let player = match player_mobj(&doom) {
            Some(p) => p,
            None => return,
        };
        let psector = sector_of(&doom, player);
        let numsectors = doom.level.sectors.len();
        // Find a mobj in a sector the REJECT table says the
        // player's sector cannot see; check_sight must
        // refuse it on the fast path alone.
        let mut i: usize = 0;
        let mut found = false;
        while i < doom.level.mobjs.len() {
            if i != player && !doom.level.mobjs[i].removed {
                let s2 = sector_of(&doom, i);
                let pnum = psector * numsectors + s2;
                let bytenum = pnum >> 3;
                let bitnum = 1u8 << (pnum & 7);
                if bytenum < doom.level.reject.len()
                    && doom.level.reject[bytenum] & bitnum != 0
                {
                    found = true;
                    assert!(!check_sight(&mut doom, player, i));
                    break;
                }
            }
            i = i + 1;
        }
        if !found {
            return;
        }
    }
}
