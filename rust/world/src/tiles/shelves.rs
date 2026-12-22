//! A coarser level's shelves as the finest level has them (9b, z; the owner, 2026-12-22, of a shelf whose banks grew some 10 km wider on the way
//! down, at some 250 km: "Could it be possible our different layer that creates the planet's during the generation are just too low resolution?",
//! then "Store it in the levels"). Each level is worked out on its own, its cells a point each, the finer noises only where its cells show them; banks
//! lie where the sea is some 60 to 120 m deep, reefs along 6 to 16 m (`world/rules/shallows.wgsl`), and on world 3000's shelf at 1.16 N, 41.20 W the third
//! level put those depths some 10 km from where the second had them. So a coarser level's sea floor on a shelf is the mean of the finest level's over
//! its cell: what the far land, its bake and the near land then read alike.
use base::num::{M8, Wide};

use super::{CELLS, LEVELS, SIDE, cell_km, finest};
use crate::given::Tile_;
use crate::map::MapPlan;
use crate::map::plates::finer_for;
use crate::tile::eight::State;

/// No deeper than so much, m, is the sea told in a coarser level: the sea's colour is the same from some 260 m down (seaDepth.wgsl `seaOver`), banks
/// grow under 130 m, and a level read smoothly between its cells drew a shelf's brink (some 20 m to 1,000 m within a cell, world 3000's at 1.16 N,
/// 41.20 W) a cell's width into it: some 7 km on the second level, 2 on the third.
pub const DEEPEST: f32 = 300.0;
/// Deeper than so much, m, a cell has no shelf near enough to read for: `DEEPEST` alone.
const OPEN: f32 = 2500.0;
/// The finest level read so many times each way within a cell: the third level's cells, each one of the finest's (its centre).
pub const READS: usize = 4;

/// The tile's settings as its world's finest level has them: its noises as fine, its cells as small (what its coasts' wobble and its marks go by).
pub fn finest_of(plan: &MapPlan, t: &Tile_) -> Option<Tile_> {
    let radius_km = plan.ground.radius_km;
    let last = finest(radius_km).min(LEVELS);
    if t.tile.x as u32 >= last || t.rock.w > 0.0 {
        return None;
    }
    let mut fine = *t;
    let km = cell_km(last, radius_km);
    let f = finer_for(km, radius_km);
    for (k, n) in [f.warp, f.crust, f.interior, f.floor, f.worn, f.swell, f.rough, f.rift].into_iter().enumerate() {
        fine.finer[k].x = n as i32;
    }
    (fine.cellM, fine.cellRad) = ((km * 1000.0) as f32, (km / radius_km) as f32);
    Some(fine)
}

/// Its cells under its sea (`land`: height, m, four numbers a cell; `water`: its surface first, 0 the sea's) made the finest level's mean there, its
/// land as none deep and its sea no deeper than `DEEPEST`, `READS` by `READS` reads of it across the cell; never above the sea: a cell of the sea stays one.
pub fn shelves(t: &Tile_, s: &mut State<'_>, land: &mut [f32], water: &[f32]) {
    let g = t.G;
    let at = [t.tile.z * 64 - 1, t.tile.w * 64 - 1].map(|v| v as f32);
    for c in 0..CELLS {
        if !(land[4 * c] < 0.0 && water[4 * c] == 0.0) {
            continue;
        }
        if land[4 * c] < -OPEN {
            continue;
        }
        let (a, b) = ((c % SIDE) as f32, (c / SIDE) as f32);
        let mut sum = 0.0;
        for half in 0..READS * READS / 8 {
            let k = |n: usize| half * 8 + n;
            let x = f32::lanes(|n| 2.0 * ((at[0] + a + ((k(n) % READS) as f32 + 0.5) / READS as f32) / g) - 1.0);
            let y = f32::lanes(|n| 2.0 * ((at[1] + b + ((k(n) / READS) as f32 + 0.5) / READS as f32) / g) - 1.0);
            let on = M8::all(true);
            let way = s.faceVec(on, i32::lanes(|_| t.tile.y), x, y);
            let d = s.unit(on, way);
            s.groundAt(on, d);
            sum += s.g_h.array().iter().map(|h| h.clamp(-DEEPEST, 0.0)).sum::<f32>();
        }
        let mean = sum / (READS * READS) as f32;
        if mean > -DEEPEST {
            land[4 * c] = ((mean * 10.0).round() / 10.0).min(-0.1);
        }
    }
}
