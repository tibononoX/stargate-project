//! A jump: his knees bend a moment, then he is off the ground; asked a little before he lands or a little after an edge, it still counts. How high it goes by how
//! long it is held is gravity's (`tick`, `Moves::cut`).
use super::{Acting, Now};
use crate::foot::MOVES;

/// A jump pressed this long before he lands, or this long after he left an edge, still counts, s.
const EARLY: f64 = 0.12;
const LATE: f64 = 0.09;

pub(super) fn jumps(now: &Now<'_>, was: Acting) -> Acting {
    let Now { m, input, low, dt } = *now;
    let mut a = Acting { wish: if input.jump && !m.held { EARLY } else { (m.wish - dt).max(0.0) }, wind: (m.wind - dt).max(0.0), ..was };
    let mut up = m.wind > 0.0 && a.wind == 0.0;
    if a.wish > 0.0 && a.off < LATE && m.wind == 0.0 && !low {
        // His knees bend; just after an edge, they don't.
        a.wish = 0.0;
        if a.grounded && MOVES.wind > 0.0 {
            a.wind = MOVES.wind;
        } else {
            up = true;
        }
    }
    if up {
        a = Acting { vy: MOVES.jump, grounded: false, leap: true, wish: 0.0, off: LATE, ..a };
    }
    Acting { leap: a.leap && input.jump, ..a }
}
