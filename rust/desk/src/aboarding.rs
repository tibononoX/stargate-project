//! Play at the parked jumper (`boarding.rs`): each beat its ramp, door and lamps on; the use key on what one looks at in it (any of its seats sat
//! down in, the ramp or the door sent the other way); sitting down over `SIT` seconds, then seated in it, its pilot only in the cockpit's front
//! two (`flies_from`); up from the seat, standing where one sat.
use sim::beat::{Asked, LEAVE, RAMP, USE};
use sim::seated::{SIT, Stood, flies_from, pilot, places, seat_of, stood_up};
use sim::ship::STANDS;
use world::moment::At;

use crate::boarding::{Boarding, Sitting, parked_of};
use crate::walking::EYES;

/// Farther from its middle than so, m, nothing of it is within reach: its half-length, its ramp down, one's reach.
const NEAR: f64 = 12.0;
/// One's eyes on the chart and the way they look, as the use key is read.
pub(crate) fn looks(at: &At, chart: &world::moment::Chart, r: f64) -> ([f64; 3], [f64; 3]) {
    let [x, z] = chart.flat(at.up, r);
    ([x, at.y, z], [-at.yaw.sin() * at.pitch.cos(), -at.pitch.sin(), -at.yaw.cos() * at.pitch.cos()])
}

impl crate::flown::Flown {
    /// Seated where it is flown from (sat in at once, `sit`: the pilot's seat).
    pub fn pilots(&self) -> bool {
        self.seated && self.boarding.as_ref().and_then(|b| b.sitting.as_ref()).is_none_or(|s| flies_from(s.place))
    }
    /// What the use key would do to what one on foot looks at in the jumper, for the key hints: none away from it, or as one sits down.
    pub fn use_says(&self) -> Option<&'static str> {
        let (ship, boarding) = (self.ship.as_ref()?, self.boarding.as_ref()?);
        let (eye, way) = looks(&self.at, &self.over.under.chart, self.over.radius());
        let near = self.walks && !self.seated && boarding.sitting.is_none() && ship.off([eye[0], eye[2]]) < NEAR;
        near.then(|| boarding.says(&ship.flying.ship, eye, way)).flatten()
    }
    /// Out of it as it is first parked, what one walks on in it kept.
    pub(crate) fn unboard(&mut self) {
        self.boarding = self.boarding.take().map(|b| Boarding::with(b.solid));
    }
    /// A beat of it at the jumper, before one moves: false while one is being set down into its seat (nothing else of one moves).
    pub(crate) fn board(&mut self, a: &Asked, dt: f64) -> bool {
        // (What one walks on in it, made ahead: none of it yet while that is being made.)
        if self.boarding.is_none() && self.ship.is_some() {
            let Some(solid) = self.solid.take() else { return true };
            self.boarding = Some(Boarding::with(solid));
        }
        let (Some(ship), chart, r) = (&self.ship, self.over.under.chart, self.over.radius()) else { return true };
        let b = ship.flying.ship;
        let Some(boarding) = self.boarding.as_mut() else { return true };
        if boarding.lowers() {
            let (under, squares) = (&mut self.over.under, self.made.squares());
            boarding.rests_on(&b, |x, z| {
                let way = chart.way([x, z], r);
                squares.and_then(|s| under.bed(way, s)).unwrap_or_else(|| under.coarse(way))
            });
        }
        let feet = self.walking.feet().unwrap_or([f64::NAN; 3]);
        // (Its desks lit for who is in a seat it is flown from, from as he sits down in it.)
        let pilot_seat = boarding.sitting.as_ref().map_or(self.seated, |s| flies_from(s.place));
        boarding.beat(&b, feet, pilot_seat, dt);
        // (Who sits in it: set down so far, in the seat where it is now.)
        // (Once set down, posed again only as the seat moves: a beat of sitting still asks for no memory.)
        if let (Some(s), Some(p)) = (&mut boarding.sitting, &mut self.walking.person) {
            let seat = seat_of(&places()[s.place], &parked_of(&b), STANDS, 1.0, [0.0; 2]);
            if seat != s.seat || s.t < 2.0 {
                s.seat = seat;
                p.sat(&s.from, &s.seat, s.t.min(1.0));
                if s.t >= 1.0 {
                    s.t = 2.0;
                }
            }
            // (Set down, his eyes as he sits kept in its own frame: the view from the seat is from them as it flies, as today's.)
            if s.t >= 1.0 && s.eye.is_none() {
                s.eye = p.head(sim::bob::EYES).map(|h| forms::jumper::told::into_ship(&parked_of(&b), h, false));
            }
        }
        if self.seated {
            if a.does & RAMP != 0 && pilot_seat {
                boarding.ramp();
            }
            if a.does & LEAVE != 0 {
                // (Up, where one sat: on its floor, facing the way the seat does.)
                let place = boarding.sitting.take().map_or(pilot(), |s| s.place);
                let [x, y, z] = stood_up(&places()[place], &parked_of(&b), STANDS, boarding.solid.floors[0].top0);
                (self.seated, self.walks, self.chased) = (false, true, None);
                self.at = At { up: chart.way([x, z], r), y: y + EYES, roll: 0.0, ..self.at };
                self.walking.stood();
            }
            return true;
        }
        // (Being set down into it: then its pilot.)
        if let Some(s) = &mut boarding.sitting {
            s.t += dt / SIT;
            if s.t >= 1.0 {
                self.seated = true;
            }
            return false;
        }
        if a.does & USE == 0 || !self.walks {
            return true;
        }
        let (eye, way) = looks(&self.at, &chart, r);
        // (Any of its places, as today's.)
        if let Some(k) = boarding.used(&b, eye, way, eye) {
            let seat = seat_of(&places()[k], &parked_of(&b), STANDS, 1.0, [0.0; 2]);
            let from = self.walking.stood_at().unwrap_or(Stood { at: seat.at, hold: seat.hold, feet: seat.feet });
            boarding.sitting = Some(Sitting { t: 0.0, from, seat, place: k, eye: None });
        }
        true
    }
}
