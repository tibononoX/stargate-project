//! Play at the parked jumper (`boarding.rs`): each beat its ramp, door and lamps on; the use key on what one looks at in it (a pilot's seat sat
//! down in, the ramp or the door sent the other way); sitting down over `SIT` seconds, then its pilot; up from the seat, standing where one sat.
use sim::beat::{Asked, LEAVE, RAMP, USE};
use sim::seated::{SIT, Stood, pilot, places, seat_of, stood_up};
use sim::ship::STANDS;
use world::moment::At;

use crate::boarding::{Boarding, Sitting, parked_of};
use crate::walking::EYES;

impl crate::flown::Flown {
    /// A beat of it at the jumper, before one moves: false while one is being set down into its seat (nothing else of one moves).
    pub(crate) fn board(&mut self, a: &Asked, dt: f64) -> bool {
        let (Some(ship), chart, r) = (&self.ship, self.over.under.chart, self.over.radius()) else { return true };
        let b = ship.flying.ship;
        let boarding = self.boarding.get_or_insert_with(Boarding::default);
        let feet = self.walking.feet().unwrap_or([f64::NAN; 3]);
        boarding.beat(&b, feet, self.seated, dt);
        // (Who sits in it: set down so far, in the seat where it is now.)
        if let (Some(s), Some(p)) = (&mut boarding.sitting, &mut self.walking.person) {
            s.seat = seat_of(&places()[s.place], &parked_of(&b), STANDS, 1.0, [0.0; 2]);
            p.sat(&s.from, &s.seat, s.t.min(1.0));
        }
        if self.seated {
            if a.does & RAMP != 0 {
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
        let eye = { let [x, z] = chart.flat(self.at.up, r); [x, self.at.y, z] };
        let (yaw, pitch) = (self.at.yaw, self.at.pitch);
        let way = [-yaw.sin() * pitch.cos(), -pitch.sin(), -yaw.cos() * pitch.cos()];
        match boarding.used(&b, eye, way, eye) {
            // (Its pilots' seats: the others are not sat in yet.)
            Some(k) if k == pilot() => {
                let seat = seat_of(&places()[k], &parked_of(&b), STANDS, 1.0, [0.0; 2]);
                let from = self.walking.stood_at().unwrap_or(Stood { at: seat.at, hold: seat.hold, feet: seat.feet });
                boarding.sitting = Some(Sitting { t: 0.0, from, seat, place: k });
            }
            Some(_) => {}
            None => {}
        }
        true
    }
}
