//! Turned from a seat (docs/ascended-editor-plan/13-driving-better.md, DG5): by what the mouse does there.
use sim::binds::{self, Press};
use world::moment::At;

use super::{Facing, Sat};
use crate::flown::Flown;

/// Which way one sat looks, and what turns it: from a seat the ship is not flown from, or in free view, the mouse turns one's head (or the view round the ship, from outside); at its controls
/// it is its stick, in the air with its engine on; else nothing, till free view is asked for.
pub fn sat(f: &Flown) -> Facing {
    let (c, free, flown) = (&f.controls, free(f), flown(f));
    let key = || {
        let which = if f.chased.as_ref().is_some_and(|c| c.orbit().is_some()) { binds::ORBIT } else { binds::LOOK };
        let of = c.binds.buttons[which].iter().find_map(|b| if let Press::Key(k) = b { super::orders::key(k.code()) } else { None });
        of.unwrap_or(winit::keyboard::KeyCode::AltLeft)
    };
    let sat = (!free).then(|| if flown { Sat::Stick(c.stick(), c.binds.mouse) } else { Sat::Tap(key()) });
    Facing { way: super::over::way_of(f, &eye(f)), each: c.head_by().map(f64::to_degrees), by: None, sat, open: false }
}
/// Whether the mouse turns one's head there, or the view round the ship; whether the ship is turned by its stick.
fn free(f: &Flown) -> bool {
    f.controls.look.on || f.controls.cam || !f.pilots()
}
fn flown(f: &Flown) -> bool {
    f.ship.as_ref().is_some_and(|p| p.flying.ship.on && !p.flying.ship.touching)
}
/// The mouse that puts a ship's stick where it turns its nose by so much (`off`, degrees right and up): all the way from so many degrees off, less the faster it turns
/// already (`turns`, degrees a second; it goes on turning a while). The stick stands so, and is so many px from its middle to its end.
pub(super) fn pushed(off: [f64; 2], turns: [f64; 2], (at, most): ([f64; 2], f64)) -> [f64; 2] {
    const FULL: f64 = 12.0;
    const AHEAD: f64 = 0.35;
    let to = [0, 1].map(|k| ((off[k] - turns[k] * AHEAD) / FULL).clamp(-1.0, 1.0));
    [(to[0] - at[0]) * most, (-to[1] - at[1]) * most]
}
/// What looks at a thing from there: one's eyes; seen from outside, the ship's nose, as its stick turns it (the eye behind it swings round it, and leans down after it).
pub fn eye(f: &Flown) -> At {
    let Some(p) = f.ship.as_ref().filter(|_| f.seated && f.chased.is_some() && !free(f) && flown(f)) else { return f.at };
    let t = crate::boarding::parked_of(&p.flying.ship).turn;
    At { yaw: (-t[6]).atan2(-t[8]), pitch: -t[7].clamp(-1.0, 1.0).asin(), ..f.at }
}
