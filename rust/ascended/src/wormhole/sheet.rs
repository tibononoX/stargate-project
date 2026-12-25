//! Several moments of a trip on one sheet, from one start (`wormholes`, `desk::driven`): those at the gate's water by day, in low sun and at night, side by side; the
//! tunnel's, that no hour changes, once each. Each is gone to as the bar goes there, waited for till it is seen, and taken; then all is as it was before.
use std::f64::consts::PI;
use std::path::Path;
use std::task::Poll;

use desk::card::Card;
use desk::driven::Shooting;

use super::asked::When;
use super::clock::Clock;
use super::water::{Seen, Water};
use super::{Asked, Wormhole};
use crate::editor::day;
use crate::view::View;

/// When a moment is: so long after one's own eyes go in through the water, or come out of it, s; as all is lines; or as an order has it.
#[derive(Clone, Copy, Debug)]
enum At {
    In(f64),
    Out(f64),
    Lines,
    Of(When),
}
/// Those taken where none is named, and how one is seen then (Game - Wormhole look's choice). One goes in at 3.5 m/s.
const MOMENTS: [(&str, At, Seen); 9] = [
    ("half through the water, from behind", At::In(0.0), Seen::Behind),
    ("the eye 0.3 m before it", At::In(-0.086), Seen::Eyes),
    ("0.3 m past it", At::In(0.086), Seen::Eyes),
    ("led on, 0.5 m past it", At::In(0.143), Seen::Eyes),
    ("all is lines", At::Lines, Seen::Eyes),
    ("out of it, one's outline closing", At::Out(0.3), Seen::Put),
    ("in the tunnel", At::Of(When::At(2.5)), Seen::Eyes),
    ("the stars", At::Of(When::Stars), Seen::Eyes),
    ("the blue bands", At::Of(When::Bands), Seen::Eyes),
];
/// Of these, the tunnel's.
const TUNNEL: usize = 6;
/// The lights; the low sun's height, degrees.
const LIGHTS: [&str; 3] = ["at noon", "in low sun", "at midnight"];
const LOW: f64 = 6.0;
/// How wide a sheet is, px: as many pictures across as there are lights.
const WIDE: u32 = 2400;
/// The most a sheet holds (`Shooting` keeps no more).
const MANY: usize = 36;
/// Frames: an hour's light is told, and seen, so many after; a moment that is there has reached the card, all of it, so many after; the eye is used to it once it stood still for so many, by so little a frame, or has had so many;
/// a moment that never comes is waited for no longer.
const TOLD: u32 = 6;
const SENT: u32 = 3;
const STEADY: (u32, f64) = (20, 4e-4);
const USED: u32 = 60 * 8;
const MOST: u32 = 60 * 90;

/// The hour past noon a sun so high at noon and at midnight, degrees, has come down to `LOW`: a day's goes round a circle. One never so low, or never so high: when it
/// is nearest.
fn low(noon: f64, midnight: f64) -> f64 {
    let [n, m, low] = [noon, midnight, LOW].map(|a| a.to_radians().sin());
    let half = (n - m) / 2.0;
    if half.abs() < 1e-6 { 12.0 } else { (12.0 + 12.0 / PI * ((low - (n + m) / 2.0) / half).clamp(-1.0, 1.0).acos()).min(23.9) }
}

struct Shot {
    name: String,
    at: f64,
    seen: Seen,
    /// None: any hour, it is the same.
    hour: Option<f64>,
}
pub struct Sheet {
    /// Those named; how one is seen in them.
    named: Vec<(String, When)>,
    seen: Seen,
    /// How it was before: the trip, the water, the clock, the hour.
    was: (Asked, Water, Clock, Option<f64>),
    /// How high the sun is at noon and at midnight, degrees, once seen; the lights' hours.
    suns: Vec<f64>,
    hours: Vec<f64>,
    /// In the order they are taken; their names in the sheet's.
    shots: Option<Vec<Shot>>,
    names: Vec<String>,
    next: usize,
    /// The hour it is lit by, whether the eye is used to it; frames since the last was asked for, and since it is there; how long the eye has stood still, and how open it was.
    lit: Option<f64>,
    used: bool,
    frames: u32,
    there: u32,
    still: u32,
    open: f64,
    taken: Shooting,
}
impl Sheet {
    /// Asked by an order's words, `wormhole`'s own, at this hour: as many moments as it names, or `MOMENTS`.
    pub fn of(w: &mut Wormhole, words: &[String], hour: Option<f64>) -> Result<Sheet, String> {
        let was = (w.asked, w.water, w.clock, hour);
        let (named, rest): (Vec<_>, Vec<_>) = words.iter().map(|o| (o.clone(), When::of(&o.trim().to_lowercase()))).partition(|m| m.1.is_some());
        let named = named.into_iter().filter_map(|(n, when)| Some((n, when?))).collect();
        let rest: Vec<String> = rest.into_iter().map(|r| r.0).collect();
        w.ask(&[&rest[..], &["into the water".to_string()]].concat())?;
        // (By one's own eyes till its moments are known: those are when they go through the water.)
        let seen = std::mem::replace(&mut w.water.seen, Seen::Eyes);
        Ok(Sheet { named, seen, was, suns: Vec::new(), hours: Vec::new(), shots: None, names: Vec::new(), next: 0, lit: None, used: false, frames: 0, there: 0, still: 0, open: 0.0, taken: Shooting::default() })
    }
    /// A frame of it, `to` its file; its pictures by themselves in a folder of its name beside it.
    pub fn goes(&mut self, w: &mut Wormhole, world: &View, card: &Card, to: &Path) -> Poll<Result<String, String>> {
        self.frames += 1;
        let went = if self.frames > MOST { Err("it was never drawn: is its view before the others, is its world in?".into()) } else { self.on(w, world, card, to) };
        let went = match went {
            Ok(None) => return Poll::Pending,
            Ok(Some(said)) => Ok(said),
            Err(e) => Err(self.names.get(self.next).map_or(e.clone(), |n| format!("{n}: {e}"))),
        };
        let hour;
        (w.asked, w.water, w.clock, hour) = self.was;
        w.to_hour = hour;
        Poll::Ready(went)
    }
    fn on(&mut self, w: &mut Wormhole, world: &View, card: &Card, to: &Path) -> Result<Option<String>, String> {
        let open = world.flown.moment.adapt.max(1e-9).ln();
        self.still = if (open - self.open).abs() < STEADY.1 { self.still + 1 } else { 0 };
        self.open = open;
        self.there = if w.settled() { self.there + 1 } else { 0 };
        if self.frames < TOLD || self.there < SENT {
            return Ok(None);
        }
        if self.shots.is_none() {
            // (The gate's day gone through first: how high its sun is at its two ends.)
            if w.gate && w.hour.is_some() && self.suns.len() < 2 {
                if self.lit.is_some() {
                    self.suns.push(world.flown.over.light.hour.sun.at[1].clamp(-1.0, 1.0).asin().to_degrees());
                }
                if let Some(h) = [12.0, 0.0].get(self.suns.len()) {
                    return self.lights(w, *h);
                }
            }
            if let [noon, midnight] = self.suns[..] {
                self.hours = vec![12.0, low(noon, midnight), 0.0];
            }
            self.shots = Some(self.listed(w)?);
            return self.asks(w);
        }
        let Some(shot) = self.shots.as_ref().and_then(|s| s.get(self.next)) else { return Err("no moment to be taken".into()) };
        if shot.hour.is_some() && !self.used {
            if self.still < STEADY.0 && self.frames < USED {
                return Ok(None);
            }
            self.used = true;
            return self.asks(w);
        }
        let place = self.names.iter().position(|n| *n == shot.name).unwrap_or(self.next);
        self.taken.of_scene(card, world.scene.picture(), &shot.name, &to.with_extension("").join(format!("{:02} {}.png", place + 1, shot.name)))?;
        self.next += 1;
        if self.next < self.names.len() {
            return self.asks(w);
        }
        self.taken.ordered(&self.names);
        let hours: Vec<String> = LIGHTS.iter().zip(&self.hours).map(|(l, h)| format!("{l}, {}", day::told(*h))).collect();
        let wrote = self.taken.sheet(to, [WIDE, LIGHTS.len() as u32])?;
        Ok(Some(format!("{wrote}\neach by itself in {}\n{}", to.with_extension("").display(), hours.join("; "))))
    }
    /// The gate lit by another hour, one at its water till the eye is used to it.
    fn lights(&mut self, w: &mut Wormhole, hour: f64) -> Result<Option<String>, String> {
        (w.to_hour, self.lit, self.used, self.frames, self.still) = (Some(hour), Some(hour), false, 0, 0);
        w.taken_to(When::In).map(|()| None)
    }
    /// The next one gone to, its light first where that is another.
    fn asks(&mut self, w: &mut Wormhole) -> Result<Option<String>, String> {
        self.frames = 0;
        let Some((at, seen, hour)) = self.shots.as_ref().and_then(|s| s.get(self.next)).map(|s| (s.at, s.seen, s.hour)) else { return Err("no moment to be taken".into()) };
        match hour.filter(|_| hour != self.lit) {
            Some(h) => self.lights(w, h),
            None => {
                w.water.seen = seen;
                w.taken_to(When::At(at)).map(|()| None)
            }
        }
    }
    /// What is to be taken, one light after the other, then what no light changes; their names as they are laid out, a moment a row.
    fn listed(&mut self, w: &mut Wormhole) -> Result<Vec<Shot>, String> {
        let was = w.clock;
        let mut at = |when| w.taken_to(when).map(|()| w.clock.at);
        let mut all = Vec::new();
        for (name, when) in &self.named {
            all.push((name.clone(), at(*when)?, self.seen));
        }
        // (None named, its own: on a world with no gate the tunnel's alone, and those that trip has.)
        let own = if !self.named.is_empty() { &[] } else if w.gate { &MOMENTS[..] } else { &MOMENTS[TUNNEL..] };
        let (all_lines, white) = (w.water.lines.all.min(w.water.lines.thin), w.way().moments.white);
        for (name, when, seen) in own {
            let mut at = |when| w.taken_to(when).map(|()| w.clock.at);
            let at = match when {
                At::In(s) => at(When::In).map(|t| t + s),
                At::Out(s) => at(When::Out).map(|t| t + s),
                At::Lines => Ok(all_lines),
                At::Of(when) => at(*when),
            };
            all.extend(at.ok().map(|at| (name.to_string(), at, *seen)));
        }
        w.clock = was;
        let lit = |at: f64| !self.hours.is_empty() && (at < w.water.lines.gone || at > white);
        let (wet, dry): (Vec<_>, Vec<_>) = all.into_iter().partition(|m| lit(m.1));
        let mut shots = Vec::new();
        for (light, hour) in LIGHTS.iter().zip(&self.hours) {
            shots.extend(wet.iter().map(|(name, at, seen)| Shot { name: format!("{name}, {light}"), at: *at, seen: *seen, hour: Some(*hour) }));
        }
        self.names = wet.iter().flat_map(|m| LIGHTS.map(|l| format!("{}, {l}", m.0))).chain(dry.iter().map(|m| m.0.clone())).collect();
        shots.extend(dry.into_iter().map(|(name, at, seen)| Shot { name, at, seen, hour: None }));
        if shots.len() > MANY { Err(format!("{} pictures: {MANY} at the most", shots.len())) } else { Ok(shots) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A day's sun, up as it goes round: at the hour told it is as low as asked, wherever its gate stands; where it never is, at the end that is nearest.
    #[test]
    fn the_low_suns_hour_is_when_it_is_low() {
        for (latitude, turned) in [(0.0_f64, 0.0_f64), (45.0, 20.0), (-30.0, 23.0), (55.0, -15.0)] {
            let high = |hour: f64| {
                let [[sl, cl], [st, ct]] = [latitude, turned].map(|a| [a.to_radians().sin(), a.to_radians().cos()]);
                (sl * st + cl * ct * ((hour - 12.0) * PI / 12.0).cos()).asin().to_degrees()
            };
            let hour = low(high(12.0), high(0.0));
            assert!((12.0..24.0).contains(&hour) && (high(hour) - LOW).abs() < 1e-6, "{latitude} {turned}: {hour} {}", high(hour));
        }
        assert_eq!((low(3.0, -40.0), low(50.0, 10.0), low(30.0, 30.0)), (12.0, 23.9, 12.0), "never so high; never so low; one that stays");
    }

    /// What is named is what is taken: one's own moments, or its own; each at the water by its three lights, the tunnel's once; laid out a moment a row.
    #[test]
    fn a_moment_at_the_water_is_taken_by_each_light() {
        let mut w = Wormhole::default();
        let was = (w.asked, w.water);
        let mut s = Sheet::of(&mut w, &["From behind".into()], None).expect("words of its own");
        (w.gate, w.ways) = (true, [desk::wading::Long { all: 1.5, water: 1.1 }; 2]);
        s.hours = vec![12.0, 18.0, 0.0];
        let shots = s.listed(&mut w).expect("a list");
        let wet = TUNNEL;
        assert_eq!((shots.len(), s.names.len()), (3 * wet + 3, 3 * wet + 3));
        assert_eq!(s.names[..4], ["half through the water, from behind, at noon", "half through the water, from behind, in low sun", "half through the water, from behind, at midnight", "the eye 0.3 m before it, at noon"]);
        assert_eq!((shots[1].name.as_str(), shots[1].hour, shots[3 * wet].hour), ("the eye 0.3 m before it, at noon", Some(12.0), None), "one light after the other");
        assert!((shots[0].at + 0.4).abs() < 1e-9 && (shots[2].at - shots[1].at - 0.172).abs() < 1e-9 && shots[5].at > w.way().moments.white, "each side of the water; out of it");
        assert_eq!((shots[0].seen, shots[1].seen, s.seen), (Seen::Behind, Seen::Eyes, Seen::Behind));
        let mut s = Sheet::of(&mut w, &["-0.4 s".into(), "all white".into(), "0.5".into()], None).expect("moments");
        s.hours = vec![12.0, 18.0, 0.0];
        assert_eq!(s.listed(&mut w).map(|s| s.len()), Ok(3 + 1 + 3));
        assert!(Sheet::of(&mut w, &["Vulcan".into()], None).is_err());
        w.gate = false;
        (w.asked, w.water) = was;
        let mut s = Sheet::of(&mut w, &[], None).expect("none named");
        assert_eq!(s.listed(&mut w).map(|s| s.len()), Ok(3), "no gate: the tunnel alone");
    }
}
