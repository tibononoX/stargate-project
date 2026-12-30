//! The ship one is in, in the water of the open gate (`sim::flown_through`): gone into it nose first, its pilot's own master and free to back out till all of it is through, when the wormhole
//! takes it; then out of the gate there, carried out of the water the same way, its pilot's again once its tail is clear. How it is seen meanwhile: `crossing.rs`, `draw::through`.
use forms::gate::layout::BAND;
use sim::flown_through::{comes_out, ends, goes_in, is_out, is_through, lies_across};
use sim::ship::Body;
use world::moment::{At, Chart};

use crate::crossing::Crossing;
use crate::piloting::Piloting;

/// A ship by the gate, on the gate's own chart, and how high its ring's middle is.
pub(crate) type ByGate = (Body, f64);

impl crate::flown::Flown {
    /// The ship one is in as it is by the gate, on the gate's own chart, and how high the ring's middle is.
    pub(crate) fn ship_by_gate(&self) -> Option<ByGate> {
        self.by_gate()?;
        let p = self.ship.as_ref().filter(|p| (self.seated || self.walking.is_aboard()) && p.flying.aloft.is_none() && p.chart.at_gate)?;
        Some((p.flying.ship, self.gated.as_ref()?.horizon.centre()))
    }
    /// A frame of it, once it has moved: `ship`, it by the gate and how high the ring's middle is, `before`, how far before the gate its first end was; `leads`: whether the wormhole takes one.
    /// True: all of it is through, and the wormhole is to take it.
    pub(crate) fn wets(&mut self, ship: Option<ByGate>, before: Option<f64>, leads: bool) -> bool {
        let was = std::mem::take(&mut self.crossing.aboard);
        self.crossing.across = false;
        let middle = self.gated.as_ref().map(|g| g.horizon.centre()).filter(|_| leads && self.by_gate().is_some());
        let Some(p) = &mut self.ship else { return false };
        let opening = BAND.opening * forms::gate::layout::RADIUS;
        let Some((b, centre)) = ship else {
            // (Nobody aboard: left half through, it stays in the water.)
            let across = p.flying.aloft.is_none() && p.chart.at_gate && middle.is_some_and(|c| lies_across(&p.flying.ship, (c, opening)));
            (self.crossing.across, p.in_water, p.carried) = (across, across, None);
            return false;
        };
        let [near, far] = ends(&b);
        let on = match (p.carried, was) {
            (Some(_), _) => !is_out(&b),
            (None, true) => near <= 0.0 && leads,
            // (Boarded half through, or standing there as the gate opened: in the water as well.)
            (None, false) => leads && (before.is_some_and(|z| goes_in(z, &b, (centre, opening))) || lies_across(&b, (centre, opening))),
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
    /// The ship one went in with, as it was before the gate left (`b`, its ring's middle so high), in the water of the gate here, to be carried out of it (`watered.rs`); whoever is aboard as he was (`looked`).
    pub(crate) fn flown_out(&mut self, b: &Body, centre: f64, looked: &At) {
        let (Some(was), Some(there)) = (self.ship.take(), self.gated.as_ref().map(|g| g.horizon.centre())) else { return };
        let (chart, r) = (Chart::default(), self.over.radius());
        let mut p = Piloting::parked((was.id, was.flying.ship.numbers), &chart, r, &mut |_, _| 0.0);
        p.flying.ship = comes_out(b, centre, there);
        // (Its lights and its power as they were set: they stay with it.)
        p.switches = was.switches;
        let at = p.flying.ship.at;
        p.up = chart.way([at[0], at[2]], r);
        self.at = p.eye(&chart, r, [0.0; 2]);
        self.ship = Some(p);
        self.kept_aboard(looked);
        self.comes_out_wet();
    }
}
impl Crossing {
    /// How much of the ship is through, as it goes in, for what is seen and heard of the wormhole about to take it: nothing till most of it is.
    pub(crate) fn takes_it(&self) -> f64 {
        sim::rig::smooth(0.7, 1.0, self.deep)
    }
}
