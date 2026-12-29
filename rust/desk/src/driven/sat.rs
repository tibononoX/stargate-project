//! Turned from a seat (docs/ascended-editor-plan/13-driving-better.md, DG5): by what the mouse does there.
use sim::binds::{self, Press};

use super::{Facing, Sat};
use crate::flown::Flown;

/// Which way one sat looks, and what turns it: from a seat the ship is not flown from, or in free view, the mouse turns one's head (or the view round the ship, from outside); at its controls
/// it is its stick, in the air with its engine on; else nothing, till free view is asked for.
pub fn sat(f: &Flown) -> Facing {
    let c = &f.controls;
    let free = c.look.on || c.cam || !f.pilots();
    let flown = f.ship.as_ref().is_some_and(|p| p.flying.ship.on && !p.flying.ship.touching);
    let key = || {
        let which = if f.chased.as_ref().is_some_and(|c| c.orbit().is_some()) { binds::ORBIT } else { binds::LOOK };
        let of = c.binds.buttons[which].iter().find_map(|b| if let Press::Key(k) = b { super::orders::key(k.code()) } else { None });
        of.unwrap_or(winit::keyboard::KeyCode::AltLeft)
    };
    let sat = (!free).then(|| if flown { Sat::Stick(c.stick(), c.binds.mouse) } else { Sat::Tap(key()) });
    Facing { way: super::over::way(f), each: c.head_by().map(f64::to_degrees), by: None, sat }
}
