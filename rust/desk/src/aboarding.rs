//! Play at the parked jumper (`boarding.rs`): each beat its ramp, door and lamps on; the use key on what one looks at in it (any of its seats sat
//! down in, the ramp or the door sent the other way); sitting down over `SIT` seconds, then seated in it, its pilot only in the cockpit's front
//! two (`flies_from`); up from the seat, standing where one sat.
use forms::jumper::told::Parked;
use sim::beat::{Asked, LEAVE, RAMP, USE};
use sim::foot::turn_to;
use sim::seated::{SIT, Stood, eased, flies_from, pilot_of, seat_of, stood_up};
use sim::ship::STANDS;
use sim::used::{Entry, Event};
use world::moment::At;

use crate::boarding::{Asks, Sitting, Who, parked_of};

/// Farther from its hull than so, m, nothing of it is within reach: its ramp down, one's reach.
const NEAR: f64 = 7.0;
/// One's eyes on the chart and the way they look, as the use key is read.
pub(crate) fn looks(at: &At, chart: &world::moment::Chart, r: f64) -> ([f64; 3], [f64; 3]) {
    let [x, z] = chart.flat(at.up, r);
    ([x, at.y, z], [-at.yaw.sin() * at.pitch.cos(), -at.pitch.sin(), -at.yaw.cos() * at.pitch.cos()])
}

/// The view so much of the way (`k`) from one place and its turn (round, up, over) to another, the body it is of gone `turns` round meanwhile: round the same way as that; `aside`: how far
/// his head is off the straight way there.
fn with_him((at, turn): ([f64; 3], [f64; 3]), (to, turned): ([f64; 3], [f64; 3]), k: f64, turns: f64, aside: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let mix = |a: f64, b: f64| a + (b - a) * k;
    let round = turns + turn_to(turns, turned[0] - turn[0]);
    ([0, 1, 2].map(|i| mix(at[i], to[i]) + aside[i]), [turn[0] + round * k, mix(turn[1], turned[1]), mix(turn[2], turned[2])])
}

impl crate::flown::Flown {
    /// As he is set down into a seat, the view goes down with him, from where it was to the seat's own (`head`: his head turned there) (the owner, 2026-12-29: "When getting in a seat,
    /// camera should follow the body that moves in it instead of instantly teleporting AFTER the body moved").
    pub(crate) fn sits_down(&mut self, head: [f64; 2]) {
        let (chart, r) = (&self.over.under.chart, self.over.radius());
        let (Some(ship), Some(from), Some(s)) = (&self.ship, self.walking.drawn, self.boarding.as_ref().and_then(|b| b.sitting.as_ref())) else { return };
        let to = ship.eye_from(chart, r, head, (s.place, s.eye));
        let k = eased(s.t);
        let now = self.walking.person.as_ref().and_then(|p| p.own_head(sim::bob::EYES));
        let aside = s.heads.zip(now).map_or([0.0; 3], |([a, b], h)| self.walking.way([0, 1, 2].map(|i| h[i] - a[i] - (b[i] - a[i]) * k)));
        let told = |at: &At| (looks(at, chart, r).0, [at.yaw, at.pitch, at.roll]);
        let ([x, y, z], [yaw, pitch, roll]) = with_him(told(&from), told(&to), k, turn_to(s.from.at.facing, s.seat.at.facing), aside);
        let at = At { up: chart.way([x, z], r), y, yaw, pitch, roll };
        (self.at, self.walking.drawn) = (at, Some(at));
    }
    /// Whom one plays from now on, once read: where the other stood, or sat; one's eyes as high as theirs are.
    pub(crate) fn person_comes(&mut self) {
        if let Some(higher) = self.walking.comes() {
            self.stands_as_high(higher);
        }
    }
    /// The eye so much higher, m, another person standing or sitting where one did.
    pub(crate) fn stands_as_high(&mut self, higher: f64) {
        if let Some(s) = self.boarding.as_mut().and_then(|b| b.sitting.as_mut()) {
            // (Posed in it again, and the view from their eyes there.)
            (s.t, s.eye) = (s.t.min(1.0), None);
        } else if self.walks && !self.seated {
            self.at.y += higher;
        }
    }
    /// One's eyes on the chart and the way they look: aboard, by the jumper as it is, tilted or turned since.
    pub(crate) fn looks(&self) -> ([f64; 3], [f64; 3]) {
        let (chart, r) = (&self.over.under.chart, self.over.radius());
        let (mut eye, way) = looks(&self.at, chart, r);
        // (Through his eyes, from where the view is.)
        if let Some(e) = self.walking.sees_from().filter(|_| self.walks && !self.seated) {
            eye = looks(e, chart, r).0;
        }
        // (Seated, the view is told on the chart already: `Piloting::eye_from`.)
        (eye, if self.seated { way } else { self.walking.way(way) })
    }
    /// Where the jumper stands, one's eyes and the way they look, for what of it one uses: aboard on foot in its own frame, whatever the chart does under it as it
    /// flies; else on the chart.
    pub(crate) fn looks_in(&self) -> Option<(Parked, [f64; 3], [f64; 3])> {
        let ship = self.ship.as_ref()?;
        let own = if self.seated { None } else { self.walking.own_looks(looks(&self.at, &self.over.under.chart, self.over.radius()).1) };
        own.or_else(|| Some(self.looks()).map(|(eye, way)| (parked_of(&ship.flying.ship), eye, way)))
    }
    /// Which way round one looks on the chart, as `At::yaw`.
    pub(crate) fn yaw(&self) -> f64 {
        let way = self.looks().1;
        if self.walking.is_aboard() && !self.seated { (-way[0]).atan2(-way[2]) } else { self.at.yaw }
    }
    /// Seated where it is flown from (sat in at once, `sit`: the pilot's seat).
    pub fn pilots(&self) -> bool {
        self.seated && self.boarding.as_ref().and_then(|b| b.sitting.as_ref()).is_none_or(|s| flies_from(self.craft(), s.place))
    }
    /// What of the ship at hand one on foot has there to use (`to_use`): none away from it, or as one sits down.
    pub(crate) fn ship_to_use(&self) -> Option<Entry> {
        let (ship, boarding) = (self.ship.as_ref()?, self.boarding.as_ref()?);
        let near = boarding.sitting.is_none() && crate::berths::off(&ship.flying.ship, self.looks().0) < NEAR;
        near.then(|| boarding.to_use(self.looks_in()?)).flatten()
    }
    /// Whether its ramp waits to be asked for again before it goes down, off the ground; and what to warn of where its HUD does not (on foot, from
    /// outside; from its seat too, of its hatch or its landing gear that stays where it is, but while its own screen says so).
    pub fn ramp_waits(&self) -> bool {
        self.boarding.as_ref().is_some_and(|b| b.waiting() == Some(0))
    }
    pub fn ramp_warned(&self) -> Option<&'static str> {
        let b = self.ship.as_ref().and(self.boarding.as_ref())?;
        if self.hud.up && self.seated && self.chased.is_none() {
            return b.warns().filter(|_| self.hud.displays.deck_there() == 0.0);
        }
        b.warns().or_else(|| b.warning().map(|w| w.1))
    }
    /// The jumper taken by another world, one stands or sits in it as one did (`looked`: one's eye before).
    pub(crate) fn kept_aboard(&mut self, looked: &At) {
        let Some(ship) = &self.ship else { return };
        self.walking.goes_with(&parked_of(&ship.flying.ship), 0.0);
        self.at = self.walking.carried(looked, (&self.over.under.chart, self.over.radius())).filter(|_| !self.seated).unwrap_or(self.at);
    }
    /// A beat of it at the jumper, before one moves: false while one is being set down into its seat (nothing else of one moves).
    pub(crate) fn board(&mut self, a: &Asked, dt: f64) -> bool {
        // (What one walks on in it, made ahead: none of it yet while that is being made.)
        let craft = self.craft();
        if self.ship.is_some() && self.boarding.as_ref().is_none_or(|b| b.craft() != craft) {
            self.boarding = self.berths.inside(craft);
        }
        self.outlined(dt);
        // (What the use key is for, as one looked when it was pressed: the ship's done here, any other kept for the gate and its DHD, `stands.rs`.)
        let presses = a.does & USE != 0 && self.walks && !self.seated;
        let ships = presses.then(|| self.to_use()).flatten().and_then(|e| if let Event::Ship(part) = e.event { Some(part) } else { None });
        self.uses |= presses && ships.is_none();
        let out = self.ship.as_ref().and_then(|p| self.air_there(p.flying.ship.at[1]));
        let (Some(ship), chart, r) = (&self.ship, self.over.under.chart, self.over.radius()) else { return true };
        let way = self.looks().1;
        let b = ship.flying.ship;
        let Some(boarding) = self.boarding.as_mut() else { return true };
        let (under, squares) = (&mut self.over.under, self.made.squares());
        let mut ground = |x: f64, z: f64| {
            let way = chart.way([x, z], r);
            squares.and_then(|s| under.bed(way, s, b.at[1])).unwrap_or_else(|| under.coarse(way))
        };
        let feet = self.walking.feet().unwrap_or([f64::NAN; 3]);
        // (Its desks lit for who is in a seat it is flown from, from as he sits down in it.)
        let pilot_seat = boarding.sitting.as_ref().map_or(self.seated, |s| flies_from(craft, s.place));
        boarding.beats(&b, &Who { feet, flies: pilot_seat, set: ship.switches.set, out }, &mut ground, dt);
        // (Being set down into it: then its pilot.)
        if let Some(s) = boarding.sitting.as_mut().filter(|_| !self.seated) {
            s.t += dt / SIT;
        }
        // (Who sits in it: set down so far, in the seat where it is now.)
        // (Once set down, posed again only as the seat moves: a beat of sitting still asks for no memory.)
        if let Some(s) = &mut boarding.sitting
            && self.walking.person.is_some()
        {
            // (Posed in it as it would stand level, then turned with it: he sat upright in it as it banked, ticket 132.)
            let own = self.walking.aboard(&parked_of(&b)).own;
            let Some(p) = &mut self.walking.person else { return true };
            let seat = seat_of(&craft.seats()[s.place], &own, STANDS, p.size(), [0.0; 2]);
            // (Posed as he stood and as he will sit, before the first beat of it: his eyes as he sits, kept in its own frame, are what the view goes down to, and what it is from there as
            // it flies, as today's; in a craft whose view was settled otherwise, as he looks down at himself.)
            if s.eye.is_none() {
                let mut head = |t: f64| {
                    p.sat(&s.from, &seat, t);
                    p.own_head(sim::bob::EYES)
                };
                s.heads = head(0.0).zip(head(1.0)).map(|(a, b)| [a, b]);
                s.eye = s.heads.map(|[_, h]| forms::jumper::told::into_ship(&own, h, false));
                s.t = s.t.min(1.0);
            }
            if seat != s.seat || s.t < 2.0 {
                s.seat = seat;
                p.sat(&s.from, &s.seat, s.t.min(1.0));
                if s.t >= 1.0 {
                    s.t = 2.0;
                }
            }
        }
        if self.seated {
            if a.does & RAMP != 0 && pilot_seat {
                boarding.sends(0, &b);
            }
            if a.does & LEAVE != 0 {
                // (Up, where one sat: on its floor, facing the way the seat does; looking the way one looked, or that way, seen from outside before.)
                let place = &craft.seats()[boarding.sitting.take().map_or_else(|| pilot_of(craft), |s| s.place)];
                let outside = self.chased.take().is_some();
                (self.seated, self.walks) = (false, true);
                let own = self.walking.stands_up(&parked_of(&b));
                let facing = seat_of(place, &own, STANDS, 1.0, [0.0; 2]).at.facing;
                self.walking.stands_at(stood_up(place, &own, STANDS, place.floor), facing);
                let ([x, y, z], [wx, wy, wz]) = self.walking.stood_eye(if outside { None } else { Some(way) }, facing);
                self.at = At { up: chart.way([x, z], r), y, yaw: (-wx).atan2(-wz), pitch: (-wy).clamp(-1.0, 1.0).asin(), roll: 0.0 };
            }
            return true;
        }
        if let Some(s) = &boarding.sitting {
            if s.t >= 1.0 {
                self.seated = true;
            }
            return false;
        }
        // (Any of its places, as today's.)
        let asks = ships.and_then(|part| boarding.uses(part, &b));
        if let Some(Asks::Sits(k)) = asks {
            let own = self.walking.aboard(&parked_of(&b)).own;
            let seat = seat_of(&craft.seats()[k], &own, STANDS, 1.0, [0.0; 2]);
            let from = self.walking.stood_at().unwrap_or(Stood { at: seat.at, hold: seat.hold, feet: seat.feet });
            boarding.sitting = Some(Sitting { t: 0.0, from, seat, place: k, eye: None, heads: None });
        }
        if asks == Some(Asks::Starts) {
            // (By hand as from its pilot's seat: its engine, whose sound that is, and its lamps with it.)
            self.engine_other();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walking::Walking;
    use base::sums::length;
    use sim::beat::BEAT;
    use sim::craft::Craft;
    use sim::foot::{Ground, Mover};
    use sim::person::holds::Figure;
    use sim::seated::eyes_of;

    /// Down into any seat of either ship, from before it or behind it: the view starts where it was and ends where the seat's is, never leaps, stays by his head all the way, and turns as he does.
    #[test]
    fn the_view_goes_down_with_him() {
        let less = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|i| a[i] - b[i]);
        let own = Parked { at: [0.0; 3], turn: sim::ship::matrix_of([1.0, 0.0, 0.0, 0.0]) };
        let mut w = Walking::of(Figure::Man);
        let p = w.person.as_mut().expect("him");
        for craft in [Craft::Jumper, Craft::Teltak] {
            for (n, place) in craft.seats().iter().enumerate() {
                for off in [0.0, 1.5, 3.1] {
                    let seat = seat_of(place, &own, STANDS, p.size(), [0.0; 2]);
                    let [x, y, z] = stood_up(place, &own, STANDS, place.floor);
                    let ground = Ground { earth: &|_, _| y, solids: &[], blocks: &[] };
                    let m = Mover::standing([x, y, z], seat.at.facing + off);
                    p.drive(&m);
                    p.walk(&m, &ground, BEAT);
                    let from = p.standing(forms::person::pose::Spot { x, y, z, facing: m.facing }).expect("stood");
                    let mut head = |t: f64| {
                        p.sat(&from, &seat, t);
                        p.own_head(sim::bob::EYES).expect("his head")
                    };
                    let (a, b) = (head(0.0), head(1.0));
                    let pi = core::f64::consts::PI;
                    let start = ([a[0], a[1] + 0.05, a[2]], [m.facing + pi, -0.6, 0.0]);
                    let end = (forms::jumper::told::out_of_ship(&own, eyes_of(craft, n)), [seat.at.facing + pi, 0.0, 0.0]);
                    let turns = turn_to(m.facing, seat.at.facing);
                    let far = length(less(start.0, a)).max(length(less(end.0, b)));
                    let (beats, mut was) = ((SIT / BEAT).ceil() as usize, start);
                    for i in 0..=beats {
                        let t = (i as f64 * BEAT / SIT).min(1.0);
                        let (k, h) = (eased(t), head(t));
                        let now = with_him(start, end, k, turns, [0, 1, 2].map(|i| h[i] - a[i] - (b[i] - a[i]) * k));
                        assert!(length(less(now.0, h)) < far + 1e-9, "{craft:?} {n}: {:.2} m from his head, {far:.2} at its ends", length(less(now.0, h)));
                        assert!(length(less(now.0, was.0)) < 0.12 && (now.1[0] - was.1[0]).abs() < 0.2, "{craft:?} {n}: it leaps, {now:?} after {was:?}");
                        assert!((now.1[0] - pi - m.facing - turns * k).abs() < 1e-9, "{craft:?} {n}: it turns as he does");
                        was = now;
                    }
                    assert!(length(less(was.0, end.0)) < 1e-9 && turn_to(was.1[0], end.1[0]).abs() < 1e-9, "{craft:?} {n}: at the seat's own view");
                }
            }
        }
    }
}
