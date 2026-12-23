//! Our own gate's outer side and its back (today's `tuner/models/gateBack.ts`), for the model viewer: the game never shows them. Along the edge each
//! chevron is two, one behind the other: the front one's red glass, the back one's dark slab, each between its own rails; a pair of shoulder blocks
//! beside them, the collar's maze between the two. The back has no symbols: a slanted panel of bars that bends twice on its way down to the rim, the
//! maze right round the V's foot; of the front's own stone. A ninth of each. Held to today's to the bit: `tests/gate_back.rs`.
pub mod carving;
mod collar;
mod panel;
mod side;

pub use side::{EDGE_CUTS, edge_cut, side_mesh};

use super::build::Build;
use super::layout::{BAND, CHEVRONS, COLLAR, RISE};
use super::{Mesh, chevron, frame, maze, rim, stone};

/// Half a ninth of the gate, degrees.
const HALF: f64 = 180.0 / CHEVRONS as f64;
const SIDES: [f64; 2] = [-1.0, 1.0];

/// The gate's edge under everything on it: how far out, how far from the middle of the gate's depth it goes; how far from that middle a shoulder
/// block, a rail of the wedge's begin.
const CORE: f64 = BAND.outer + 0.004;
const DEEP: f64 = RISE.edge - 0.011;
const BLOCK: f64 = 0.023;
const RAIL: f64 = COLLAR.wide;
/// The half of it towards the back is the back's stone.
fn own(stone: f64, way: f64) -> f64 {
    if way > 0.0 { stone } else { stone + stone::COUNT }
}

/// Its back, as one sees it from behind.
pub fn back_mesh() -> Mesh {
    let mut b = Build::default();
    for side in SIDES {
        frame::frame(&mut b, side);
        chevron::shoulder(&mut b, side);
        chevron::arm(&mut b, side, false);
        chevron::wedge(&mut b, side, false, &panel::back_maze_at);
        panel::panel(&mut b, side);
    }
    maze::plates(&mut b, carving::CROOK_PLATES, &panel::back_maze_at, 1.0);
    chevron::foot(&mut b);
    rim::rim(&mut b, &panel::back_rim_at, true);
    b.done()
}
