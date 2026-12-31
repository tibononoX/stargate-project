//! How fast the free camera goes: as a ship does (the owner, 2026-12-31: "Make it behave like ships, in terms of accelleration, with mouswheel to multiply
//! it"). How fast a ship may go where it is and how soon it comes to that are the ships' own rules, the jumper's figures; the wheel multiplies both.
use base::sums::{exp, length};

use super::{least, times3, unit3};
use crate::drive::{counted, from_rest, helps_from};
use crate::ship::{FLIGHT, V3, add, closing_at, dot, guard_of};
use crate::space::{Body, CRUISE_TOP, WELL_TIME, allowed_in, held_for};

/// From rest it speeds up so hard, m/s², and by e times in so long at the least, s, however far the wheel is turned.
const SETS_OFF: f64 = 10.0;
const SOONEST: f64 = 0.8;
/// It comes evenly to what is asked in about so long at the last, s; let go, it slows in about so long; asked the other way; faster than it may.
const COMES: f64 = 0.7;
const SLOWS: f64 = 0.4;
const TURNS_BACK: f64 = 0.2;
const BRAKES: f64 = 0.1;
/// Slower than so large a share of what it may, it goes another way at once, or stands still once nothing is asked.
const SLOW: [f64; 2] = [0.02, 1e-3];
/// It is never counted lower over a ground than so, m (one's own eyes' height); nor does it go more than so large a share of its way there a second, from so high at least.
const LEAST: f64 = 1.5;
const MOST: [f64; 2] = [5.0, 20.0];

/// What is asked of it in a beat: which way (a unit long), how much of what it may (0 to 1; none: let go), what a ship may there, m/s, how far the nearest
/// ground is, m, how soon a ship's speed grows there, s (`drive::grows_in`), and how many times all that.
#[derive(Clone, Copy, Debug)]
pub struct Push {
    pub way: V3,
    pub much: f64,
    pub most: f64,
    pub left: f64,
    pub grows: f64,
    pub times: f64,
}
/// How fast it goes, m/s, and which way (a unit long), in the system's ways.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pace {
    speed: f64,
    way: V3,
}
impl Pace {
    /// A beat on, `dt` s: how it goes then, m/s.
    pub fn on(&mut self, a: &Push, dt: f64) -> V3 {
        let most = (a.most * a.times).min(a.left.max(MOST[1]) * MOST[0]);
        let mut on = a.much > 0.0;
        if on && self.speed <= SLOW[0] * most {
            self.way = a.way;
        } else if on && dot(self.way, a.way) > 0.0 {
            // (Its path trails a little, as the jumper's does its nose.)
            self.way = unit3(add(self.way, add(a.way, self.way, -1.0), 1.0 - exp(-dt / FLIGHT.trails)));
        } else {
            on = false;
        }
        let wants = if on { most * a.much.min(1.0) } else { 0.0 };
        if self.speed < wants {
            let more = a.times.max(1.0);
            let by = a.times * SETS_OFF + self.speed.max(from_rest(most)) / (a.grows / more).max(SOONEST);
            self.speed = wants.min(self.speed + by.min((wants - self.speed) * more / COMES) * dt);
        } else {
            let soon = match () {
                () if self.speed > most => BRAKES,
                () if a.much > 0.0 && !on => TURNS_BACK,
                () => SLOWS,
            };
            self.speed = wants + (self.speed - wants) * exp(-dt / soon);
        }
        if wants <= 0.0 && self.speed <= SLOW[1] * most {
            self.speed = 0.0;
        }
        self.speed = self.speed.min(0.9 * a.left / dt);
        times3(self.way, self.speed)
    }
    pub fn rests(&mut self) {
        *self = Pace::default();
    }
    pub fn now(&self) -> f64 {
        self.speed
    }
    /// The way it goes, or went last.
    pub fn way(&self) -> V3 {
        self.way
    }
    pub(super) fn turned(&mut self, by: impl Fn(V3) -> V3) {
        self.way = by(self.way);
    }
}

/// How fast a ship may go there, that way (a unit long), m/s, and how far the nearest ground is, m; `high`: how high it is over the land of the world there,
/// where that is known. As `drive::space_most` has it, its engines' part no less for the air: near a ground what it stops over, then what each body allows.
pub fn allows(bodies: &[Body], at: V3, way: V3, high: Option<f64>) -> [f64; 2] {
    let (mut most, mut left) = (CRUISE_TOP, f64::INFINITY);
    for b in bodies {
        let far = length(add(at, b.at, -1.0));
        let over = if b.at == [0.0; 3] { high.unwrap_or(far - b.radius) } else { far - least(b) }.max(LEAST);
        let drive = allowed_in(b, at, way, WELL_TIME * held_for(b)) * counted(over, helps_from(0.0, b.radius)) / (far - b.radius).max(1.0);
        most = most.min(closing_at(over, guard_of(&FLIGHT)) + drive);
        left = left.min(over);
    }
    [most, left]
}

#[cfg(test)]
mod tests {
    use super::super::tests::{R, system};
    use super::*;
    use crate::drive::grows_in;

    const DT: f64 = 1.0 / 120.0;
    fn push(high: f64, much: f64, times: f64) -> Push {
        let (bodies, at) = (system(), [0.0, R + high, 0.0]);
        let [most, left] = allows(&bodies, at, [0.0, 1.0, 0.0], Some(high));
        Push { way: [0.0, 1.0, 0.0], much, most, left, grows: grows_in(&bodies, at, &FLIGHT), times }
    }
    /// From the gate up into space evenly, in some half a minute, a third of that with Shift, however far the wheel is turned never at once; and a cliff's edge
    /// never has it off.
    #[test]
    fn it_never_shoots_off() {
        let out = |times: f64| {
            let (mut high, mut s, mut pace) = (1.7, 0.0, Pace::default());
            while !super::super::is_out(high, R, false) {
                high += pace.on(&push(high, 1.0, times), DT)[1] * DT;
                s += DT;
            }
            s
        };
        let took = [1.0, 5.0, 200.0].map(out);
        println!("into space, s: {:.1}, with Shift {:.1}, the wheel at its most {:.1}", took[0], took[1], took[2]);
        assert!((18.0..45.0).contains(&took[0]) && (6.0..15.0).contains(&took[1]) && took[2] > 3.0, "{took:?}");
        let mut pace = Pace::default();
        (0..600).for_each(|_| _ = pace.on(&push(20.0, 1.0, 1.0), DT));
        let was = pace.now();
        (0..12).for_each(|_| _ = pace.on(&push(900.0, 1.0, 1.0), DT));
        assert!(pace.now() - was < 0.1 * (SETS_OFF + was) + 0.1, "over a cliff's edge: {was:.0} m/s, a tenth of a second on {:.0}", pace.now());
    }
    /// It speeds up as it is held, slows once let go and then stands still; asked back, it brakes first; the wheel multiplies how fast and how hard.
    #[test]
    fn it_speeds_up_and_slows_as_a_ship_does() {
        let goes = |times: f64, s: f64| {
            let mut pace = Pace::default();
            (0..(s / DT) as usize).for_each(|_| _ = pace.on(&push(100.0, 1.0, times), DT));
            pace
        };
        let at = [0.25, 0.5, 1.0, 2.0].map(|s| goes(1.0, s).now());
        println!("held 0.25, 0.5, 1 and 2 s, 100 m up: {at:.1?} m/s; twice that by the wheel {:.1}", goes(2.0, 1.0).now());
        assert!(at.windows(2).all(|w| w[1] > 1.5 * w[0]) && at[0] < 5.0 && at[3] > 20.0, "{at:?}");
        assert!((1.8..2.6).contains(&(goes(2.0, 0.5).now() / at[1])), "{}", goes(2.0, 0.5).now());
        let (mut let_go, mut back) = (goes(1.0, 4.0), goes(1.0, 4.0));
        let was = let_go.now();
        for k in 1..=600 {
            let v = let_go.on(&push(100.0, 0.0, 1.0), DT);
            let b = back.on(&Push { way: [0.0, -1.0, 0.0], ..push(100.0, 1.0, 1.0) }, DT);
            match k {
                60 => assert!(v[1] > 0.2 * was && v[1] < 0.4 * was, "half a second after: {} of {was}", v[1]),
                12 => assert!(b[1] > 0.4 * was, "it does not turn back at once: {} of {was}", b[1]),
                600 => assert!(v == [0.0; 3] && b[1] < -20.0, "{v:?} {b:?}"),
                _ => {}
            }
        }
    }
}
