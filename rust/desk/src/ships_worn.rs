//! What each ship bears of the places it stood in (`world::moment::ship_worn`), told on now and then: what the ground under it lays on it, or nothing, as it flies. Each ship's own,
//! kept with it by its ID (`fleet.rs`). One seen for the first time has stood there for long. The owner, 2026-12-29.
use sim::craft::ShipId;
use world::moment::gate_foot::{Stands, foot_of, stands_at};
use world::moment::gate_worn::{Lain, lain};
use world::moment::ship_aged::Aged;
use world::moment::ship_worn::{Round, goes_on};
use world::numbers::covers::COVERS;
use world::other_world::Which;
use world::sky::seasons::{Now, Year, warmth};
use world::worlds::Ground;

use crate::clocked::now_ms;
use crate::flown::Flown;

/// How often, s; the ground under it read again once it has moved so far, m; it stands on it from so low, m.
const OFTEN: f64 = 0.5;
const MOVED: f64 = 2.0;
const LOW: f64 = 4.0;
/// Its pods are out from so much of their way on: what lies on the hull is laid on them too.
const OUT: f64 = 0.5;
/// How many numbers one has in a file: its hull's, what it keeps for good, its pods' (none before 2026-12-30).
const LAIN: usize = 14;
const NUMBERS: usize = 1 + LAIN + 4 + LAIN;

/// What one bears, and what it keeps for good, as last told: at that moment of the computer's clock, ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bears {
    pub lain: Lain,
    /// On its drive pods and in their bays: laid as they are out alone (the owner, 2026-12-30).
    pub podded: Lain,
    pub aged: Aged,
    pub seen: f64,
}
fn lain_in_file(l: &Lain) -> Vec<f64> {
    [&l.film[..], &[l.filmed], &l.moss, &[l.mossy], &l.dust, &[l.dusty, l.snow, l.rime]].concat().iter().map(|v| (v * 100.0).round() / 100.0).collect()
}
fn lain_read(v: &[f64]) -> Lain {
    let three = |k: usize| [v[k], v[k + 1], v[k + 2]];
    Lain { film: three(0), filmed: v[3], moss: three(4), mossy: v[7], dust: three(8), dusty: v[11], snow: v[12], rime: v[13] }
}
impl Bears {
    /// Its numbers as a file has them: to the minute and to the hundredth (what it keeps, that grows so slowly, to a hundredth of that), so that they are not written anew each time they are told on.
    pub(crate) fn numbers(&self) -> Vec<f64> {
        let kept = self.aged.numbers().map(|v| (v * 10_000.0).round() / 10_000.0);
        [&[(self.seen / 60_000.0).floor()][..], &lain_in_file(&self.lain), &kept, &lain_in_file(&self.podded)].concat()
    }
    /// `id`: whose; those of before 2026-12-29's evening have nothing kept: as one seen for the first time; of before 2026-12-30's, clean pods.
    pub(crate) fn read(id: ShipId, v: &[f64]) -> Option<Bears> {
        if ![NUMBERS, NUMBERS - LAIN, NUMBERS - LAIN - 4].contains(&v.len()) {
            return None;
        }
        let sound = v[1..].iter().all(|v| (0.0..=1.5).contains(v));
        let lain = lain_read(&v[1..=LAIN]);
        let podded = v.get(1 + LAIN + 4..).filter(|p| p.len() == LAIN).map_or_else(Lain::default, lain_read);
        let aged = match v.get(1 + LAIN..1 + LAIN + 4) {
            Some(&[faded, rubbed, stained, scratched]) => Aged { faded, rubbed, stained, scratched },
            _ => Aged::first(own(id), &lain),
        };
        sound.then_some(Bears { lain, podded, aged, seen: v[0] * 60_000.0 })
    }
}
/// What its pods bear `s` seconds on: as its hull while they are out; shut in, nothing is laid on them, and neither rain nor wind gets to what was.
fn pods_go_on(on: &Lain, laid: &Lain, by: &Round, s: f64, out: bool) -> Lain {
    if out { goes_on(on, laid, by, s) } else { goes_on(on, &Lain::default(), &Round { warmth: by.warmth, ..Round::default() }, s) }
}
/// The number its own marks begin by.
fn own(id: ShipId) -> u32 {
    id.home.wrapping_mul(31).wrapping_add(id.craft.number() as u32)
}
/// What reads the ground under them, and what it read; what each had struck as last looked at (`Stops::blows`).
#[derive(Default)]
pub(crate) struct Wearing {
    reader: Option<Ground>,
    of: Option<Which>,
    under: Vec<(ShipId, [f64; 3], Stands)>,
    struck: Vec<(ShipId, f64)>,
    /// What each bears now, as it was worked out, till the fleet is told.
    bears: Vec<(ShipId, Bears)>,
    since: f64,
    /// None of it is drawn, nor on the gate and its DHD (`worn off`, to time it by).
    pub off: bool,
}
impl Wearing {
    /// What one struck since it was last looked at.
    fn blows(&mut self, id: ShipId, now: f64) -> f64 {
        let k = self.struck.iter().position(|s| s.0 == id).unwrap_or_else(|| {
            self.struck.push((id, 0.0));
            self.struck.len() - 1
        });
        let was = core::mem::replace(&mut self.struck[k].1, now);
        // (Made here anew, it has struck nothing yet.)
        if now < was { now } else { now - was }
    }
    /// The ground under one, read anew once it has moved; none: its squares are not at hand.
    fn stands(&mut self, id: ShipId, up: [f64; 3], place: &world::worlds::Placed, squares: &world::worlds::Squares) -> Option<Stands> {
        let near = |a: &[f64; 3]| base::sums::length([0, 1, 2].map(|k| a[k] - up[k])) * place.globe.radius < MOVED;
        let had = self.under.iter().position(|u| u.0 == id);
        if let Some(u) = had.map(|k| &self.under[k]).filter(|u| near(&u.1)) {
            return Some(u.2);
        }
        let reader = self.reader.get_or_insert_with(|| Ground::new(place.mapped.map.size));
        let read = reader.hold(place, up, |k| squares.get(k)).then(|| stands_at(reader, place, up, 0.0))?;
        match had {
            Some(k) => self.under[k] = (id, up, read),
            None => self.under.push((id, up, read)),
        }
        Some(read)
    }
}
impl Flown {
    /// `s` seconds on, for every ship here.
    pub(crate) fn ships_wear(&mut self, s: f64) {
        self.berths.wearing.since += s;
        if self.berths.wearing.since < OFTEN {
            return;
        }
        let mut wearing = core::mem::take(&mut self.berths.wearing);
        wearing.since = 0.0;
        if wearing.of.replace(self.which()) != Some(self.which()) {
            wearing.reader = None;
            wearing.under.clear();
        }
        self.worn_on(&mut wearing);
        // (The fleet itself is not taken out meanwhile: another in its place read every ship's numbers from their files' text, twice a second.)
        for (id, now) in wearing.bears.drain(..) {
            self.fleet.wears(id, now);
        }
        self.berths.wearing = wearing;
    }
    fn worn_on(&self, wearing: &mut Wearing) {
        let Some(squares) = self.made.squares() else { return };
        let (place, light, now, r) = (self.over.place(), &self.over.light, now_ms(), self.over.radius());
        let year = Year::at(light.hour.season, Year::of(place, 0.0).snows);
        let mut tones: Now = [[0.0; 3]; 6 * COVERS.len()];
        light.sky.tones.now(light.hour.season, &mut tones);
        // (How hard it rains on them, 1 some 14 mm/h; no dust blows till weather 11.)
        let (w, storm) = (light.hour.weather, 0.0);
        let rain = (w.falls * (1.0 - w.snow) / 14.0).sqrt().min(1.0);
        for p in self.vessels().map(|v| v.0) {
            let (b, had) = (&p.flying.ship, self.fleet.worn(p.id));
            let ground = if p.flying.aloft.is_some() { None } else { wearing.stands(p.id, p.up, place, squares) };
            let low = b.touching || b.asleep || p.high.is_some_and(|h| h < LOW);
            // (Its ground not at hand yet: told on once it is, for all the time since.)
            if ground.is_none() && (low || had.is_none()) {
                continue;
            }
            let laid = ground.filter(|_| low).map(|g| lain(&g, &foot_of(&g, &tones, &light.sky.colors), year, light.sky.airless(), None));
            let blows = wearing.blows(p.id, p.stops.blows);
            let (lain, podded, aged) = match had {
                None => {
                    let lain = laid.unwrap_or_default();
                    // (It stood with its pods shut.)
                    (lain, Lain::default(), Aged::first(own(p.id), &lain).struck(blows))
                }
                Some(had) => {
                    let sunk = ground.is_some_and(|g| g.here.water > 0.0 && b.at[1] < g.here.bed + g.here.water);
                    let speed = if light.sky.airless() || p.flying.aloft.is_some() { 0.0 } else { base::sums::length(p.goes(r)) };
                    let by = Round { warmth: ground.map_or(0.0, |g| warmth(&g.here, year)), rain, storm, speed, sunk };
                    let s = ((now - had.seen) / 1000.0).max(0.0);
                    let laid = laid.unwrap_or_default();
                    (goes_on(&had.lain, &laid, &by, s), pods_go_on(&had.podded, &laid, &by, s, b.pods.at >= OUT), had.aged.goes_on(&had.lain, &by, s).struck(blows))
                }
            };
            wearing.bears.push((p.id, Bears { lain, podded, aged, seen: now }));
        }
    }
    /// What a ship bears now, as its program is told it: as a viewer asks for it (its pods clean), else its own; on its hull, on its pods; what it keeps for good.
    pub(crate) fn ship_worn(&self, id: ShipId) -> ([[[f32; 4]; 4]; 2], [f32; 4]) {
        let (lain, podded, aged) = match self.posed {
            Some(p) => (p.worn, Lain::default(), p.aged),
            None => self.fleet.worn(id).map_or_else(Default::default, |b| (b.lain, b.podded, b.aged)),
        };
        let from = f64::from(id.home % 97) * 0.37 + id.craft.number() as f64 * 5.3;
        if self.berths.wearing.off {
            return ([Lain::default(); 2].map(|l| crate::weathered::told(&l, 0.0, from)), [0.0; 4]);
        }
        ([lain, podded].map(|l| crate::weathered::told(&l, 0.0, from)), aged.numbers().map(|v| v as f32))
    }
    /// Whether what they bear is drawn, and what the gate and its DHD do (for who works on the game).
    pub(crate) fn bears_shown(&mut self, on: bool) -> String {
        self.berths.wearing.off = !on;
        String::new()
    }
    /// So many minutes on for what they all bear, as if they had stood where they are (for who works on the game); what the one at hand bears then, in words.
    pub(crate) fn ships_later(&mut self, minutes: f64) -> String {
        self.fleet.worn_since(minutes);
        self.berths.wearing.since = OFTEN;
        self.ships_wear(0.0);
        let said = |b: &Bears| {
            let l = b.lain;
            let all = [("a green film", l.filmed), ("moss", l.mossy), ("dust", l.dusty), ("snow", l.snow), ("rime", l.rime)];
            let some: Vec<String> = all.iter().filter(|a| a.1 > 0.0).map(|(name, much)| format!("{name} {much:.2}")).collect();
            let a = b.aged;
            let bears = if some.is_empty() { "nothing".into() } else { some.join(", ") };
            format!("{bears} (faded {:.2}, rubbed {:.2}, stained {:.2}, scratched {:.2})", a.faded, a.rubbed, a.stained, a.scratched)
        };
        let all: Vec<String> = self.vessels().map(|v| format!("{}: {}", v.0.id, self.fleet.worn(v.0.id).map_or("not told yet".into(), said))).collect();
        all.join("; ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The owner, 2026-12-30: "not the environmental ones, unless they're built up in flight with the pods open".
    #[test]
    fn pods_bear_only_what_they_caught_while_out() {
        let (sand, by) = (world::moment::ship_worn::SHOWN[1].1, Round { rain: 1.0, speed: 100.0, ..Round::default() });
        let hour = |on: &Lain, by: &Round, out| pods_go_on(on, &sand, by, 3600.0, out).dusty;
        assert_eq!(hour(&Lain::default(), &Round::default(), false), 0.0);
        assert!(hour(&Lain::default(), &Round::default(), true) > 0.3);
        // (Kept as they are shut in again, whatever the rain and the wind, and gone in time.)
        let left = hour(&sand, &by, false);
        assert!(left > 0.8 && left < 1.0 && goes_on(&sand, &Lain::default(), &by, 3600.0).dusty < 0.1, "{left}");
    }
    #[test]
    fn what_one_bears_is_read_again_as_written() {
        let id = ShipId::own(3000, sim::craft::Craft::Jumper);
        let lain = world::moment::ship_worn::shown(3, 0.5);
        let podded = world::moment::ship_worn::shown(1, 0.3);
        let b = Bears { lain, podded, aged: Aged::first(9, &lain).struck(12.0), seen: 29_700_000.0 * 60_000.0 };
        assert_eq!(Bears::read(id, &b.numbers()).map(|r| r.numbers()), Some(b.numbers()));
        // (Those of before its pods had their own, and before anything was kept for good.)
        assert_eq!(Bears::read(id, &b.numbers()[..19]).map(|r| (r.lain, r.podded, r.aged.numbers()[3] > 0.0)), Some((lain, Lain::default(), true)));
        assert_eq!(Bears::read(id, &b.numbers()[..15]).map(|r| (r.lain, r.aged)), Some((lain, Aged::first(own(id), &lain))));
        assert!([&[f64::NAN; NUMBERS][..], &[-3.0; NUMBERS], &[0.5; 7]].iter().all(|v| Bears::read(id, v).is_none()));
    }
}
