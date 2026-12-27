//! The Tel'tak as the Model Viewer asks for it: told as the jumper is, its wings as its pods, its hatch as its ramp; it has none of the rest.
use forms::jumper::told::Look;
use forms::teltak::moves;

/// How much stronger its lamps are told: the game's eye opens to a room it stands in, this one is used to the day outside, a hundred times as bright.
const ROOM_LIT: f64 = 12.0;

/// How long its hatch and its wings take, and how much of that to get under way, s.
pub fn times() -> [[f64; 2]; 2] {
    [moves::HATCH, moves::WINGS]
}
/// Its look: its hold's lamps and its cockpit's, its wings and its hatch so far out, its floor so high as it flies (none: down, on its keel).
pub fn look([hold, cockpit]: [f64; 2], [wings, hatch]: [f64; 2], flies: Option<f64>) -> Look {
    let lift = flies.unwrap_or_else(|| -moves::stands_lower());
    Look { lift, power: [ROOM_LIT * cockpit, ROOM_LIT * hold], panels: None, dials: None, drive: 0.0, turn: hatch, pods: wings, door: hatch, head: 0.0, weapons: 0.0 }
}
