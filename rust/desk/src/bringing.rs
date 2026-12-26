//! The jumper bringing itself in, at the controls (docs/rust-plan/16-flying-better/05-speed-read-and-the-arrival.md): when it begins, what gives the
//! hand back, what the HUD says of it. How it flies there is `sim::bring`; what it gives goes the way of any hand's asks, beat by beat, kept with them.
use sim::beat::{Asked, ENGINE, LEAVE, MODE};
use sim::bring::{ALONE, Bring, LEAST, Sees, Stands, heads};
use sim::ship::V3;

use crate::arriving::Aim;
use crate::displays::go::Of;
use crate::flown::Flown;
use crate::piloting::Piloting;

/// A way is touched moved so far from where it rested; so far from its middle, it does not rest.
const TOUCHED: f64 = 0.04;
/// Whether it may begin is looked at so often, s; how long it is said that it knows no way, s.
const LOOKS: f64 = 0.25;
const SAYS: f64 = 5.0;

/// The pilot's hands at rest: his ways as they rest and for how long, s; the throttle as it was last left.
#[derive(Default)]
struct Rest {
    ways: [f64; 6],
    alone: f64,
    set: f64,
}
impl Rest {
    /// Whether he touches anything this beat: a way moved, or held; the throttle; its mode, its engine, his seat. A device's lever that stands where it
    /// stood is no touch.
    fn touched(&mut self, a: &Asked, set: f64, dt: f64) -> bool {
        let moved = a.fly.iter().zip(&self.ways).any(|(v, r)| (v - r).abs() > TOUCHED) || a.fly[1..].iter().any(|v| v.abs() > TOUCHED);
        let touched = moved || a.does & (MODE | ENGINE | LEAVE) != 0 || (set - self.set).abs() > 1e-6;
        self.set = set;
        (self.alone, self.ways) = if touched { (0.0, a.fly) } else { (self.alone + dt, self.ways) };
        touched
    }
}
#[derive(Default)]
pub struct Bringing {
    /// The player's word: not to do it (a setting; it does at first).
    pub off: bool,
    hand: Option<Bring>,
    /// Come there: it holds still, till something is touched.
    there: bool,
    /// Its mode is changed this beat by it, not by its pilot: to hover, in space too, where it stops over a body.
    pub changes: bool,
    of: Option<Of>,
    rest: Rest,
    wait: f64,
    /// How long ago it took the hand or gave it back, s; how much longer it is said that it knows no way.
    since: f64,
    lost: f64,
}
impl Bringing {
    /// Whether it has the hand.
    pub fn has_it(&self) -> bool {
        self.hand.is_some()
    }
    /// While it brings the jumper in, the throttle it goes by: the one the pilot had set.
    pub fn by(&self) -> Option<f64> {
        self.hand.as_ref().filter(|_| !self.there).map(Bring::set)
    }
    /// What the tab says of it: that it brings itself in, or that it knows no way (true: a warning).
    pub fn says(&self) -> Option<(&'static str, bool)> {
        if self.by().is_some() { Some(("BRINGING IN", false)) } else { (self.lost > 0.0).then_some(("NO WAY IN", true)) }
    }
    /// Whether it has the hand.
    pub fn has(&self) -> bool {
        self.hand.is_some()
    }
    /// How long ago it took the hand or gave it back, s.
    pub fn since(&self) -> Option<f64> {
        (self.of.is_some() || self.lost > 0.0).then_some(self.since)
    }
    /// The hand given back.
    pub fn let_go(&mut self) {
        if self.hand.take().is_some() && !self.there {
            self.since = 0.0;
        }
        self.there = false;
    }
    /// What the player asks this beat (`a`; the throttle's setting, the planet's radius), and what it asks in his place while it brings the jumper to
    /// `aim`, over the land there is (`ground`: how high on a way): the throttle it leaves set.
    pub fn beat(&mut self, a: &mut Asked, (p, ground): (&Piloting, &dyn Fn(V3) -> f64), aim: Option<Aim>, (set, radius): (f64, f64), dt: f64) -> Option<f64> {
        (self.since, self.lost, self.wait) = (self.since + dt, (self.lost - dt).max(0.0), self.wait - dt);
        let b = &p.flying.ship;
        let touched = self.rest.touched(a, set, dt);
        let aim = aim.filter(|_| !self.off && b.on);
        let of = aim.map(|a| a.of);
        if touched || of != self.of {
            self.let_go();
        }
        self.of = of;
        let aim = aim?;
        if self.hand.is_none() {
            if !b.flies || self.rest.alone < ALONE || set <= 0.0 || self.wait > 0.0 {
                return None;
            }
            self.wait = LOOKS;
            if !p.left_to(&aim, (set, radius)).is_some_and(|l| l > LEAST) || !p.sees(&aim, (set, radius), ground, heads)? {
                return None;
            }
            (self.hand, self.there, self.since) = (Some(Bring::new(set)), false, 0.0);
        }
        let hand = self.hand.as_mut()?;
        let (gives, stands) = p.sees(&aim, (set, radius), ground, |s| hand.beat(s, dt))?;
        let k = &gives.ask;
        a.fly = [k.throttle, k.strafe, k.lift, k.yaw, k.pitch, k.roll];
        (a.throttle, self.rest.set) = (gives.throttle, gives.throttle);
        a.does |= if gives.mode { MODE } else { 0 };
        if stands == Stands::There && !self.there {
            (self.there, self.since) = (true, 0.0);
        }
        if stands == Stands::Lost {
            self.let_go();
            self.lost = SAYS;
        }
        Some(gives.throttle)
    }
}
impl Piloting {
    /// What a hand that brings it to a place sees now.
    fn sees<T>(&self, aim: &Aim, (set, radius): (f64, f64), ground: &dyn Fn(V3) -> f64, then: impl FnOnce(&Sees) -> T) -> Option<T> {
        let here = self.here()?;
        let rules = self.rules(aim, (set, radius))?;
        let [at, v] = self.from_middle(radius);
        let high = self.high.unwrap_or(self.flying.ship.at[1] - here.sea);
        Some(then(&Sees { flying: &self.flying, at, v, frame: self.chart.frame(self.up), high, ground, rules: &rules, to: &self.to(aim, &rules)? }))
    }
}
impl Flown {
    /// What is asked this beat, or what it asks in the pilot's place while it brings itself in.
    pub(crate) fn brought(&mut self, a: &mut Asked, dt: f64) {
        let (pilots, radius) = (self.pilots(), self.over.radius());
        let arriving = &mut self.hud.modes.arriving;
        let Some((p, squares)) = self.ship.as_ref().filter(|_| pilots).zip(self.made.squares()) else { return arriving.bringing.let_go() };
        let under = core::cell::RefCell::new(&mut self.over.under);
        let from = p.flying.ship.at[1];
        let ground = |way: V3| {
            let mut under = under.borrow_mut();
            let bed = under.bed(way, squares, from).unwrap_or_else(|| under.coarse(way));
            under.sea().map_or(bed, |s| bed.max(s))
        };
        let by_hand = a.does & MODE != 0;
        let set = arriving.bringing.beat(a, (p, &ground), arriving.target, (self.controls.throttle(), radius), dt);
        arriving.bringing.changes = !by_hand && a.does & MODE != 0;
        if let Some(set) = set {
            self.controls.throttle_set(set);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Left alone, a device's lever where it stands counts as no touch; a way moved or held, the throttle, the mode do, and it is alone anew from there.
    #[test]
    fn any_touch_is_known() {
        let mut r = Rest::default();
        let lever = Asked { fly: [0.6, 0.0, 0.0, 0.0, 0.0, 0.0], ..Asked::default() };
        assert!(r.touched(&lever, 0.8, 0.5), "taken there");
        for _ in 0..5 {
            assert!(!r.touched(&lever, 0.8, 0.5));
        }
        assert_eq!(r.alone, 2.5);
        let yaws = Asked { fly: [0.6, 0.0, 0.0, 0.2, 0.0, 0.0], ..Asked::default() };
        assert!(r.touched(&yaws, 0.8, 0.5) && r.touched(&yaws, 0.8, 0.5), "held, it is no rest");
        assert!(r.touched(&lever, 0.8, 0.5) && !r.touched(&lever, 0.8, 0.5));
        assert!(r.touched(&lever, 0.7, 0.5), "the throttle");
        assert!(r.touched(&Asked { does: MODE, ..lever }, 0.7, 0.5), "its mode");
        assert!(!r.touched(&lever, 0.7, 0.5) && r.alone == 0.5);
    }
}
