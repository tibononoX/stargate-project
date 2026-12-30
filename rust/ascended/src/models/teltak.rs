//! The Tel'tak as the Model Viewer asks for it: told as the jumper is, its wings as its pods, its hatch as its ramp, its hold's door as its weapons.
use forms::jumper::told::Look;
use forms::teltak::moves;
pub use forms::teltak::moves::{GEAR, HOOD, goes};

/// How much stronger its lamps are told: the game's eye opens to a room it stands in, this one is used to the day outside, a hundred times as bright.
const ROOM_LIT: f64 = 30.0;

/// How long its hatch, its wings and its hold's door take, and how much of that to get under way, s.
pub fn times() -> [[f64; 2]; 3] {
    [moves::HATCH, moves::WINGS, moves::DOOR]
}
/// Its look: its hold's lamps and its cockpit's, its wings, its landing gear, its hatch, its hold's door and its console's hood so far on their way,
/// its floor so high as it flies (none: down, on its keel).
pub fn look([hold, cockpit]: [f64; 2], [wings, gear, hatch, inner, hood]: [f64; 5], flies: Option<f64>) -> Look {
    let lift = flies.unwrap_or_else(|| -moves::stands_lower());
    Look { lift, power: [ROOM_LIT * cockpit, ROOM_LIT * hold], panels: None, dials: None, groups: None, drive: 0.0, turn: hatch, pods: wings, door: hatch, head: 0.0, weapons: inner, gear, hood, whites: 0.0, low: if flies.is_none() { 1.0 } else { 0.0 } }
}
