//! The ship one is in, in the water of the open gate (`sim::flown_through`): gone into it nose first, its pilot's own master and free to back out till all of it is through, when the wormhole
//! takes it; then out of the gate there, carried out of the water the same way, its pilot's again once its tail is clear. How it is seen meanwhile: `crossing.rs`, `draw::through`.
use forms::gate::layout::BAND;
use sim::flown_through::{ends, goes_in, is_out, is_through};
use sim::ship::Body;

use crate::crossing::Crossing;
use crate::flown::Flown;

impl Flown {
    /// A frame of it, once it has moved: `ship`, it by the gate and how high the ring's middle is, `before`, how far before the gate its first end was; `leads`: whether the wormhole takes one.
    /// True: all of it is through, and the wormhole is to take it.
    pub(crate) fn wets(&mut self, ship: Option<(Body, f64)>, before: Option<f64>, leads: bool) -> bool {
        let was = self.crossing.aboard;
        let Some(p) = &mut self.ship else {
            self.crossing.aboard = false;
            return false;
        };
        let Some((b, centre)) = ship else {
            (self.crossing.aboard, p.in_water, p.carried) = (false, false, None);
            return false;
        };
        let [near, far] = ends(&b);
        let on = match (p.carried, was) {
            (Some(_), _) => !is_out(&b),
            (None, true) => near <= 0.0 && leads,
            (None, false) => leads && before.is_some_and(|z| goes_in(z, &b, (centre, BAND.opening * forms::gate::layout::RADIUS))),
        };
        (self.crossing.aboard, p.in_water) = (on, on);
        self.crossing.deep = if p.carried.is_none() && on { -near / (far - near).max(0.1) } else { 0.0 };
        if !on {
            p.carried = None;
        }
        on && p.carried.is_none() && is_through(&b)
    }
    /// It carried out of the gate one has come to, all of it in the water still, at its own speed.
    pub(crate) fn comes_out_wet(&mut self) {
        let Some(p) = &mut self.ship else { return };
        (p.in_water, p.carried) = (true, Some(p.flying.ship.v));
        self.crossing.arrives();
        (self.crossing.within, self.crossing.aboard) = (false, true);
    }
}
impl Crossing {
    /// How much of the ship is through, as it goes in, for what is seen and heard of the wormhole about to take it: nothing till most of it is.
    pub(crate) fn takes_it(&self) -> f64 {
        sim::rig::smooth(0.7, 1.0, self.deep)
    }
}
