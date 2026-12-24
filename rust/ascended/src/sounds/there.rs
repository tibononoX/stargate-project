//! A place told to a hearing for a beat, and what one does in it: one's steps, a gate open, a jumper by it or overhead. The same for the way heard as for
//! the one beside it, and for a place heard with no device (`Kept`): to bring two ways to one loudness, to write a minute of it to a file.
use std::sync::Arc;

use base::glam::Vec3;
use desk::flown::Flown;
use desk::round::{There, boots};
use rules::environment::Biome;
use sound::beds::{Land, Of, Patch, Ring, ring};
use sound::clips::Clips;
use sound::ears::Ears;
use sound::events::{self, GateLoops, GateNow, Jumper, JumperNow};
use sound::foley::Ground;
use sound::hides::Thing;
use sound::layers::Layers;
use sound::life::Moment;
use sound::loudness::{QUIET, Range};
use sound::own::Own;
use sound::place::{Around, Met};
use sound::render::Between;
use sound::score::{Hearing, Listener, World};
use sound::table::{Row, Src};
use sound::wind::Spot;

use super::look::Look;
use super::places::{self, GATE, JUMPER, SEASONS, Set, along, ahead, walk};
use super::stands::{self, HIGH, Sounding, With};

/// s after another place is taken: the ear used to it at once.
pub const TAKEN: f64 = 0.6;
/// s between one's own steps, walking.
const STEP: f64 = 0.55;
/// How hard they fall, of 1: a walk's.
const TREADS: f32 = 0.3;
/// m/s at which the air presses on a jumper the most it does, low down (`sim::felt`).
const FASTEST: f64 = 510.0;
/// A jumper overhead: how high, m, how fast, m/s, how long it is heard, s; it comes from the north.
const OVER: (f64, f64, f64) = (45.0, 90.0, 16.0);

/// All a hearing is told of a place for a beat.
pub struct Told<'a> {
    pub world: World,
    /// All of it heard as a biome, whatever its land; none: by its land, each cover its own.
    pub biome: Option<Biome>,
    pub listener: Listener,
    pub spot: Spot,
    pub moment: Moment,
    pub land: &'a dyn Land,
    pub around: &'a dyn Around,
    /// The ground's height, what the boots meet there; its gate's middle, where the world has one.
    pub high: f64,
    pub underfoot: Ground,
    pub gate: Option<[f64; 3]>,
}
/// What one does there that sounds, for one hearing: kept going from beat to beat.
#[derive(Default)]
pub struct Doing {
    gate: GateLoops,
    jumper: Jumper,
    /// s since one's last step, how many there were.
    walked: (f64, u32),
    /// A jumper flown overhead since so long, s.
    over: Option<f64>,
    /// What was put there.
    put: Sounding,
}
impl Doing {
    /// Another place: what went on in the last one ends.
    pub fn ends(&mut self, h: &mut Hearing) {
        self.gate.stop(h);
        self.put.ends(h);
        self.jumper.set(h, &JumperNow { up: 0.0, aboard: false, at: [0.0; 3], strain: 0.0, press: 0.0 }, 0);
        *self = Doing::default();
    }
    pub fn overhead(&mut self) {
        self.over = Some(0.0);
    }
    /// One beat of it at `now`, `dt` s after the last; the ear used to the place at once while it is just `taken`.
    pub fn beat(&mut self, h: &mut Hearing, (now, dt, taken): (f64, f64, bool), p: &Told<'_>, l: &Look) {
        let [e, n] = l.stands;
        let around = With { around: p.around, things: stands::all(l, p.gate.is_some()).map(|t| t.map(|t| t.moved(-Vec3::new(e, (p.listener.at[1] - p.high) as f32, n)))) };
        h.beat(now, &p.listener, &around, p.land, &p.moment, &p.spot);
        if taken {
            h.ear.used = h.lasting.max(QUIET);
        }
        // (From the place's middle, wherever the ear is on it.)
        let [x, _, z] = p.listener.at;
        let middle = [x - f64::from(l.stands[0]), z + f64::from(l.stands[1])];
        let by = |[east, north]: [f64; 2], up: f64| [middle[0] + east, p.high + up, middle[1] - north];
        let gate = p.gate.unwrap_or(by(GATE, HIGH));
        self.gate.set(h, &GateNow { at: gate, wormhole: l.gate, iris: false, alarm: None, ring: None });
        self.over = self.over.map(|t| t + dt).filter(|t| *t < OVER.2);
        let jumper = match self.over {
            Some(t) => JumperNow { up: 1.0, aboard: false, at: by([12.0, OVER.1 * (0.5 * OVER.2 - t)], OVER.0), strain: 0.3, press: (OVER.1 / FASTEST).powi(2) as f32 },
            None => JumperNow { up: if l.jumper { 1.0 } else { 0.0 }, aboard: false, at: by(JUMPER, 1.2), strain: 0.3, press: 0.0 },
        };
        self.jumper.set(h, &jumper, 77);
        self.put.beat(h, dt, &by, l);
        self.walked.0 += dt;
        if (l.steps || l.walks) && self.walked.0 > STEP {
            self.walked = (0.0, self.walked.1.wrapping_add(1));
            events::stride(h, p.underfoot, TREADS, None, self.walked.1);
        }
    }
    /// One of the game's recordings, once, from where it is heard in the game: the gate, the dialling device, one's own ear.
    pub fn plays(h: &mut Hearing, row: &'static Row, p: &Told<'_>, l: &Look) {
        let Src::Clip(path) = row.src else { return };
        let ([x, y, z], [a, _, c]) = (p.listener.at, p.listener.ahead);
        let gate = p.gate.unwrap_or([x - f64::from(l.stands[0]) + GATE[0], p.high + HIGH, z + f64::from(l.stands[1]) - GATE[1]]);
        let at = match row.name {
            n if n.starts_with("dhd") => Some([x + 0.8 * a, y - 0.5, z + 0.8 * c]),
            n if n.ends_with("alarm") || matches!(n, "through" | "chat" | "auto dial") => None,
            _ => Some(gate),
        };
        let _ = events::clip(h, row.name, path, at, 0.0, false);
    }
}

/// The world opened as it was round the ear at one moment, asked in the ways the sound asks.
pub struct Near {
    ring: Ring,
    world: World,
    listener: Listener,
    spot: Spot,
    moment: Moment,
    high: f64,
    underfoot: Ground,
    gate: Option<[f64; 3]>,
    /// What stood near.
    things: Vec<Thing>,
}
/// (Its hills hide nothing there: nothing of the world is asked any more.)
impl Around for Near {
    fn ray(&self, _: Vec3, _: Vec3, _: f32) -> Option<Met> {
        None
    }
    fn things(&self, each: &mut dyn FnMut(Thing)) {
        self.things.iter().for_each(|t| each(*t));
    }
}
impl Near {
    fn of(p: &Told<'_>) -> Near {
        let mut things = Vec::new();
        p.around.things(&mut |t| things.push(t));
        Near { ring: ring(p.land), world: p.world, listener: p.listener, spot: p.spot, moment: p.moment, high: p.high, underfoot: p.underfoot, gate: p.gate, things }
    }
}
impl Land for Near {
    fn at(&self, east: f32, north: f32) -> Patch {
        *self.ring.nearest(east, north)
    }
}
/// A place kept whole, to be heard again with no device and no world: by any ways, as long as one likes.
pub enum Kept {
    /// One of the covers' own, with the seed of the world opened.
    Cover(Look, u32),
    Opened(Look, Box<Near>),
}
/// By which ears, how far apart its quiet and its loud, what of it is let out.
#[derive(Clone, Copy)]
pub struct By {
    pub ears: Ears,
    pub range: Range,
    pub layers: Layers,
    /// All the ways by one ear (`one_ear`).
    pub one_ear: bool,
}
/// The world opened's own, as its view's eye has it: what the game's sound is told, but for the season, the wind and the seed asked (none asked: its own).
pub fn opened<'a>(l: &Look, t: &'a There<'a>, rises: bool, wind: f32) -> Told<'a> {
    Told {
        world: World { seed: l.seed.unwrap_or(t.world.seed), ..t.world },
        biome: None,
        listener: Listener { ahead: ahead(l.turned), ..t.listener },
        spot: Spot { breeze: l.wind, ..t.spot },
        moment: Moment { season: SEASONS[l.season].1.or(t.season), ..t.moment(rises, wind) },
        land: &t.land,
        around: &t.land,
        high: t.ground,
        underfoot: t.underfoot,
        gate: t.gate,
    }
}
/// What the boots meet in a place: its cover's own ground, or its snow.
pub fn underfoot(s: &Set) -> Ground {
    boots(s.land.of, s.land.frost.snow, s.world.biome)
}
/// One of the covers' own places told, as `l` asks for it, the wind at its ear as it was last.
pub fn placed<T>(l: &Look, seed: u32, wind: f32, then: impl FnOnce(&Told<'_>, (f64, bool)) -> T) -> T {
    let s = places::of(l, seed);
    let (moment, underfoot) = (s.moment(SEASONS[l.season].1, wind), underfoot(&s));
    then(&Told { world: s.world, biome: l.biome, listener: s.listener, spot: s.spot, moment, land: &s.land, around: &s.land, high: 0.0, underfoot, gate: None }, s.sun)
}
/// Which cover the ear is over, by the land; none: it does not say.
pub fn cover_at(p: &Told<'_>) -> Option<usize> {
    if let Of::Cover(k) = p.land.at(0.0, 0.0).of { Some(k.into()) } else { None }
}
impl Kept {
    /// What is heard now, `seed` the world opened's; none while that one is not there yet.
    pub fn of(l: &Look, world: Option<(&Flown, bool)>, seed: u32) -> Option<Kept> {
        let l = Look { stands: if l.cover.is_some() { l.stands } else { [0.0; 2] }, ..*l };
        if l.cover.is_some() {
            return Some(Kept::Cover(l, seed));
        }
        let (f, rises) = world?;
        let t = There::of(f);
        Some(Kept::Opened(l, Box::new(Near::of(&opened(&l, &t, rises, 0.0)))))
    }
    pub fn look(&self) -> &Look {
        match self {
            Kept::Cover(l, _) | Kept::Opened(l, _) => l,
        }
    }
    /// Told to a hearing at a time, the wind at its ear as it was last.
    fn told<T>(&self, now: f64, wind: f32, then: impl FnOnce(&Told<'_>, &Look) -> T) -> T {
        match self {
            Kept::Cover(l, seed) => {
                let l = Look { stands: if l.walks { [along(now, walk(l)), 0.0] } else { l.stands }, ..*l };
                placed(&l, *seed, wind, |p, _| then(p, &l))
            }
            Kept::Opened(l, n) => {
                let moment = Moment { wind, ..n.moment };
                then(&Told { world: n.world, biome: None, listener: n.listener, spot: n.spot, moment, land: &**n, around: &**n, high: n.high, underfoot: n.underfoot, gate: n.gate }, l)
            }
        }
    }
    /// So many seconds of it by each of these ways, in step, its first moments left out (`QUIETS`); each its channels one after another per sample.
    pub fn heard(&self, ways: &[(Own, Arc<Clips>)], by: By, seconds: f32) -> Vec<Vec<f32>> {
        let mut all: Vec<_> = ways
            .iter()
            .map(|(own, clips)| {
                let mut b = Between::new(by.ears, by.range, clips.clone(), sound::RATE);
                (b.hearing.layers, b.hearing.levels.whole, b.hearing.levels.kinds) = (by.layers, self.look().whole, self.look().kinds);
                b.hearing.heard_by(own);
                (b, Doing::default(), Vec::new())
            })
            .collect();
        let (mut last, long) = (None, by.ears.channels() as f64 * f64::from(sound::RATE));
        let whole = f64::from(QUIETS + seconds) * long;
        // (A beat of each, then of each again: what the ear is used to is told from one to the other between them.)
        while all.first().is_some_and(|w| (w.2.len() as f64) < whole) {
            let now = all[0].2.len() as f64 / long;
            let dt = now - last.unwrap_or(now);
            for (b, doing, pcm) in &mut all {
                pcm.extend(b.render(BEAT, |h, _| {
                    let wind = h.wind.speed;
                    self.told(now, wind, |p, l| {
                        if last.is_none() {
                            h.world(&p.world);
                        }
                        doing.beat(h, (now, dt, now < TAKEN), p, l);
                    });
                }));
            }
            if by.one_ear {
                one_ear(all.iter_mut().map(|w| &mut w.0.hearing));
            }
            last = Some(now);
        }
        let from = (QUIETS * sound::RATE) as usize * by.ears.channels();
        all.into_iter().map(|w| w.2[from.min(w.2.len())..whole as usize].to_vec()).collect()
    }
}
/// The ear of each of these used to one thing, the most any of them is used to: what is brought to one loudness is told apart by its sound alone, and all else
/// comes out the same by every one of them.
pub fn one_ear<'a>(each: impl Iterator<Item = &'a mut Hearing>) {
    let mut each: Vec<_> = each.collect();
    let most = each.iter().map(|h| h.ear.used).fold(QUIET, f32::max);
    each.iter_mut().for_each(|h| h.ear.used = most);
}
/// s: how long what is heard with no device goes on between two beats.
const BEAT: f32 = 0.1;
/// s: a place's first moments, as its sounds come in one after another.
pub const QUIETS: f32 = 2.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// A world kept to be heard again has what stood near in it, and hides by it as it did.
    #[test]
    fn what_stood_near_is_kept() {
        let l = Look { between: Some(2), jumper: true, ..Look::default() };
        let near = placed(&l, 1, 0.0, |p, _| Near::of(&Told { around: &With { around: p.around, things: stands::all(&l, false) }, ..*p }));
        let mut told = Vec::new();
        near.things(&mut |t| told.push(t));
        assert_eq!(told, stands::all(&l, false).into_iter().flatten().collect::<Vec<_>>());
        assert_eq!(told.len(), 2);
    }
}
