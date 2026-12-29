//! Where one goes and the gate: how the gate here leads to its system, whether what one travels by goes through it, a system picked in the address book.
use forms::gate::layout::{BAND, RADIUS};
use rules::address::{RouteKind, route_kind};
use sim::flown_through::fits;
use sim::places::{Place, System};
use sim::way::{By, Route, To, What};

use crate::flown::Flown;

/// How the gate here leads to a system, and its planet in the book.
pub(super) fn route_to(d: &crate::dialled::Dialled, seed: u32) -> (Route, Option<u32>) {
    let Some(planet) = crate::booked::picked(d, seed) else { return (Route::NoAddress, None) };
    let route = match (d.machine.world(planet).is_some_and(|w| w.gone.is_some()), d.machine.planet(d.here).zip(d.machine.planet(planet)).map(|(a, b)| route_kind(a, b))) {
        (true, _) => Route::Gone,
        (_, Some(RouteKind::Unreachable)) => Route::None,
        (_, Some(RouteKind::OneWay)) => Route::OneWay,
        _ => Route::Known,
    };
    (route, Some(planet))
}
/// How one travels now: `aboard`, in a ship.
pub(super) fn by(f: &Flown, aboard: bool) -> By {
    if aboard { By::Ship { gate: fits(f.craft(), BAND.opening * RADIUS) } } else { By::Foot }
}

impl Flown {
    /// A system of the address book picked: where one goes now, or, gone to already, no more.
    pub fn goes_to_system(&mut self, seed: u32) {
        let there = System::Gate(seed);
        let already = self.placed.marks.to.as_ref().is_some_and(|t| t.place.system == there);
        self.goes((!already).then(|| To::new(Place::system(there), What::Spot, &rules::names::gate_world(seed))));
    }
}
