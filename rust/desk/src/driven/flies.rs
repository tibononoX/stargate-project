//! A ship flown by one order (docs/ascended-editor-plan/13-driving-better.md, DG10): by the keys, the stick and the throttle a hand has, every guard of the flight
//! holding as for the player. To a place far off the game's own hand brings it in (`crate::bringing`), as for who picks it on the star map, opens the throttle
//! and lets go. What is next is asked of the ship as it is each frame.
use std::collections::VecDeque;
use std::task::Poll;

use base::jobs::Pool;
use sim::binds::{self, AxisBind, Press};
use sim::places::{Place, Spot, V3};
use sim::way::{To, What};
use winit::keyboard::KeyCode;

use super::finds::to_there;
use super::goals::{Goal, Going, code};
use super::hand::Held;
use super::over::Over;
use super::sat::pushed;
use super::{Drives, Input, Sat};
use crate::flown::Flown;
use crate::placed::{lat_lon, way_at};

/// What is asked.
#[derive(Clone, Debug, PartialEq)]
pub enum Fly {
    /// Hovering so high over the ground, m.
    High(f64),
    /// To beside a place, then so high over the ground there, m, if that is said.
    To(Whither, Option<f64>),
    /// Down, till it stands on the ground.
    Land,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Whither {
    On([f64; 2]),
    Named(String),
}

/// Nearer than this, m, it is hovered to: the hand that brings it in takes it from farther alone.
const NEAR: f64 = 900.0;
/// It goes off, and hovers on, over what stands about, m: the tallest trees are lower.
const CLEARS: f64 = 60.0;
/// It hovers so high at the end, m, where nothing is said.
const HOVERS: f64 = 30.0;
/// Hovered to, it stops so near, m, and is there within so much.
const BESIDE: [f64; 2] = [25.0, 40.0];
/// Where its climb will have brought it so long after its key is let go of, s.
const COASTS: f64 = 0.9;
/// Hovering to a place, it goes no faster than takes it there in so long, s: higher up it is far quicker, and slows no sooner.
const SLOWS: f64 = 4.0;
/// A key pressed once is down so long, s; what it does is waited for so long.
const TAP: f64 = 0.1;
const HEARD: f64 = 4.0;
/// No nearer in so long, s: it is said.
const STUCK: f64 = 20.0;
/// Lower than this over the ground or the water, m, it comes no nearer.
const AFLOAT: f64 = 0.2;
const FAR_STUCK: f64 = 60.0;
/// Its throttle open is at its notch, where its key stops: as fast as is calm.
const OPEN: f64 = binds::NOTCH - 0.01;
/// The hand that brings it in is waited for so long, s, its nose put right again so many times.
const TAKES: f64 = 7.0;
const TRIES: u32 = 3;
/// Its nose is on the way so near, degrees, turning no faster than so much, degrees a second; put right no longer than so long, s.
const ON: [f64; 2] = [1.5, 1.5];
const TURNS: f64 = 40.0;

/// A part of it, each done before the next.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leg {
    Engine,
    /// Out of flight mode, and slow.
    Hover,
    AtLeast(f64),
    High(f64),
    /// Which way there: by hovering, or brought in.
    Goes,
    Nose,
    /// In flight mode, its throttle open to its notch.
    Opens,
    Brought,
    Near,
    Down,
}
/// The ship as it is this frame.
struct Now {
    on: bool,
    flies: bool,
    touching: bool,
    high: f64,
    rises: f64,
    speed: f64,
    /// How far what is gone to is, m, and which way by the compass; how fast it nears it, m/s.
    to: Option<(f64, f64)>,
    nears: f64,
}
pub struct Flies {
    fly: Fly,
    /// Where it goes, once it is picked: the game lets go of it as one comes near.
    at: Option<V3>,
    legs: VecDeque<Leg>,
    engine: Going,
    /// The keys it holds.
    keys: Vec<KeyCode>,
    /// Since when it is at this leg, and at the whole; the nearest it has come, and when.
    since: Option<f64>,
    began: Option<f64>,
    nearest: (f64, f64),
    /// Since when no key was needed.
    rests: Option<f64>,
    /// Where its nose was a frame before, and when.
    was: Option<([f64; 2], f64)>,
    tries: u32,
    /// What it had struck before; the player's word for the hand that brings it in: not to.
    blows: f64,
    off: bool,
}

impl Flies {
    pub fn new(fly: Fly) -> Flies {
        let legs: &[Leg] = match &fly {
            Fly::High(h) => &[Leg::Engine, Leg::Hover, Leg::High(*h)],
            Fly::To(..) => &[Leg::Engine, Leg::Goes],
            Fly::Land => &[Leg::Hover, Leg::Down],
        };
        let legs = legs.iter().copied().collect();
        let engine = Going::new(Goal::Engine(true));
        Flies { fly, at: None, legs, engine, keys: Vec::new(), since: None, began: None, nearest: (f64::INFINITY, 0.0), rests: None, was: None, tries: 0, blows: 0.0, off: false }
    }
    /// A frame of it: what is to be said, once it is done.
    pub fn beat(&mut self, p: &mut impl Drives, held: &mut Held, now: f64) -> Poll<Result<String, String>> {
        let went = self.goes(p, held, now);
        if went.is_ready() {
            let _ = self.holds(p, held, &[]);
            if let Ok(f) = p.world() {
                f.hud.modes.arriving.bringing.off |= self.off;
                if matches!(self.fly, Fly::To(..)) {
                    f.goes(None);
                }
            }
        }
        went
    }
    fn goes(&mut self, p: &mut impl Drives, held: &mut Held, now: f64) -> Poll<Result<String, String>> {
        let blows = p.world()?.ship.as_ref().map_or(0.0, |s| s.stops.blows);
        if self.at.is_none() && matches!(self.fly, Fly::To(..)) {
            let f = p.world()?;
            self.at = f.placed.marks.to.as_ref().and_then(|to| match to.place.spot {
                Some(Spot::On { lat, lon, .. }) => Some(way_at(f.over.place(), [lat, lon])),
                _ => None,
            });
        }
        let began = *self.began.get_or_insert_with(|| {
            self.blows = blows;
            now
        });
        while let Some(leg) = self.legs.front().copied() {
            let since = *self.since.get_or_insert(now);
            match self.leg(leg, p, held, (now, now - since))? {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(()) => {
                    self.legs.pop_front();
                    (self.since, self.nearest, self.rests, self.was) = (None, (f64::INFINITY, now), None, None);
                    self.holds(p, held, &[]);
                }
            }
        }
        let s = Now::of(p.world()?, self.at)?;
        let how = match self.fly {
            Fly::Land => "it stands on the ground".to_string(),
            _ => format!("{:.0} m over the ground{}", s.high, s.to.map_or(String::new(), |t| format!(", {:.0} m from it", t.0))),
        };
        let struck = if blows > self.blows { format!("; it struck something on its way, {:.1} m/s", blows - self.blows) } else { String::new() };
        Poll::Ready(Ok(format!("{how}, after {:.0} s{struck}", now - began)))
    }

    /// A frame of a leg, `gone` s after its first.
    fn leg(&mut self, leg: Leg, p: &mut impl Drives, held: &mut Held, (now, gone): (f64, f64)) -> Result<Poll<()>, String> {
        if leg == Leg::Engine {
            return Ok(match self.engine.beat(p, held, now) {
                Poll::Pending => Poll::Pending,
                Poll::Ready(done) => Poll::Ready(done.map(|_| ())?),
            });
        }
        let s = Now::of(p.world()?, self.at)?;
        if !s.on && leg != Leg::Down {
            return Err("its engine is off: engine on".into());
        }
        let done = match leg {
            Leg::Engine => true,
            Leg::Hover => {
                self.modes(p, held, (s.flies, false), gone)?;
                self.nears(s.speed, 2.0, (now, STUCK), "it does not slow down")?;
                !s.flies && s.speed < 3.0
            }
            Leg::AtLeast(h) => {
                self.climbs(p, held, if s.high < h { 1.0 } else { 0.0 })?;
                self.nears(h - s.high, 0.5, (now, STUCK), "it climbs no more")?;
                s.high >= h
            }
            Leg::High(h) => {
                let (near, comes) = ((0.02 * h).clamp(0.4, 5.0), s.high + COASTS * s.rises);
                let way = if comes < h - near {
                    1.0
                } else if comes > h + near {
                    -1.0
                } else {
                    0.0
                };
                self.climbs(p, held, way)?;
                self.nears((s.high - h).abs() - 2.0 * near, 0.3, (now, STUCK), &format!("{:.1} m over the ground, and no nearer to {h}", s.high))?;
                self.rested(way == 0.0 && (s.high - h).abs() < 2.0 * near && s.rises.abs() < 0.3, now)
            }
            Leg::Goes => {
                let (far, _) = s.to.ok_or("nowhere to go")?;
                let there: &[Leg] = match (far, s.flies) {
                    (..BESIDE_IT, false) => &[],
                    (..NEAR, _) => &[Leg::Hover, Leg::AtLeast(CLEARS), Leg::Nose, Leg::Near],
                    (_, true) => &[Leg::Nose, Leg::Opens, Leg::Brought],
                    (_, false) => &[Leg::Hover, Leg::AtLeast(CLEARS), Leg::Nose, Leg::Opens, Leg::Brought],
                };
                let end = if let Fly::To(_, Some(high)) = self.fly { high } else { HOVERS };
                self.legs.truncate(1);
                self.legs.extend(there.iter().copied().chain([Leg::High(end)]));
                true
            }
            Leg::Nose => {
                if gone > TURNS {
                    return Err("its nose does not come to the way there".into());
                }
                self.turned(p, held, &s, now)?
            }
            Leg::Opens => {
                self.modes(p, held, (s.flies, true), gone)?;
                let set = p.world()?.controls.throttle();
                if s.flies {
                    let keys = axis(p.world()?, 0)?;
                    self.holds(p, held, if set < OPEN { &keys[1..] } else { &[] });
                }
                if gone > 3.0 * HEARD {
                    return Err(format!("its throttle stays at {:.0} %", 100.0 * set));
                }
                s.flies && set >= OPEN
            }
            Leg::Brought => return self.brought(p, &s, (now, gone)),
            Leg::Near => self.hovers(p, held, &s, now)?,
            Leg::Down => {
                // (Over water it hangs at its top, no height over it and never on the ground: that is no nearer, or it was waited for without end.)
                self.climbs(p, held, if s.touching { 0.0 } else { -1.0 })?;
                self.nears(s.high.max(AFLOAT), 0.1, (now, STUCK), &format!("{:.1} m over the ground, and it comes no lower (water, or what stands under it)", s.high))?;
                self.rested(s.touching, now)
            }
        };
        Ok(if done { Poll::Ready(()) } else { Poll::Pending })
    }

    /// Brought in by the game's own hand: it takes it once nothing is touched for a while, and says itself that it is there.
    fn brought(&mut self, p: &mut impl Drives, s: &Now, (now, gone): (f64, f64)) -> Result<Poll<()>, String> {
        // (Hovering by it, the rest is its own to do: that hand goes by the map's height of a place far off, which may be under the ground there.)
        if !s.flies && gone > HEARD && s.to.is_some_and(|t| t.0 < BESIDE[1]) && s.speed < 3.0 {
            return Ok(Poll::Ready(()));
        }
        let b = &mut p.world()?.hud.modes.arriving.bringing;
        (self.off, b.off) = (self.off | b.off, false);
        if b.says() == Some(true) {
            return Err("the game's own approach knows no way in".into());
        }
        if b.has_it() {
            if b.by().is_none() {
                return Ok(Poll::Ready(()));
            }
            self.rests = Some(now);
            return self.nears(s.to.map_or(0.0, |t| t.0.hypot(s.high)), 5.0, (now, FAR_STUCK), "it comes no nearer").map(|()| Poll::Pending);
        }
        if gone.min(now - self.rests.unwrap_or(f64::NEG_INFINITY)) < TAKES {
            return Ok(Poll::Pending);
        }
        // (Its nose was off the way: put on it once more.)
        self.tries += 1;
        if self.tries >= TRIES {
            return Err("the game's own approach did not take it in hand".into());
        }
        self.legs.insert(1, Leg::Goes);
        Ok(Poll::Ready(()))
    }
    /// Hovered to it, its nose on it, over what stands on the way.
    fn hovers(&mut self, p: &mut impl Drives, held: &mut Held, s: &Now, now: f64) -> Result<bool, String> {
        let (far, _) = s.to.ok_or("nowhere to go")?;
        if far > BESIDE[1] {
            self.turned(p, held, s, now)?;
        } else {
            self.sticks(p, held, ([0.0; 2], [0.0; 2]))?;
        }
        let (go, up) = (axis(p.world()?, 0)?, axis(p.world()?, 2)?);
        let wants = (far - BESIDE[0]) / SLOWS - s.nears;
        let ahead = if wants > 0.5 { Some(go[1]) } else { (wants < -2.0).then_some(go[0]) };
        let rises = (s.high + COASTS * s.rises < 0.6 * CLEARS).then_some(up[1]);
        self.holds(p, held, &[ahead, rises].into_iter().flatten().collect::<Vec<_>>());
        self.nears(far, 1.0, (now, STUCK), &format!("{far:.0} m from it, and it comes no nearer"))?;
        Ok(self.rested(far < BESIDE[1] && s.speed < 1.5, now))
    }

    /// Its nose turned to what it goes to, level; whether it is.
    fn turned(&mut self, p: &mut impl Drives, held: &mut Held, s: &Now, now: f64) -> Result<bool, String> {
        let way = p.facing()?.way;
        let round = |d: f64| (d + 180.0).rem_euclid(360.0) - 180.0;
        let off = [round(s.to.ok_or("nowhere to go")?.1 - way[0]), -way[1]];
        let turns = self.was.map_or([0.0; 2], |(w, at)| [round(way[0] - w[0]), way[1] - w[1]].map(|d| d / (now - at).max(1e-3)));
        let there = self.was.is_some() && (0..2).all(|k| off[k].abs() < ON[0] && turns[k].abs() < ON[1]);
        self.was = Some((way, now));
        self.sticks(p, held, if there { ([0.0; 2], [0.0; 2]) } else { (off, turns) })?;
        Ok(there)
    }
    /// Its stick put where it turns its nose by so much, that turns so fast already.
    fn sticks(&mut self, p: &mut impl Drives, held: &mut Held, (off, turns): ([f64; 2], [f64; 2])) -> Result<(), String> {
        let Some(Sat::Stick(at, most)) = p.facing()?.sat else { return Err("the mouse turns one's head here, not the ship: free view let go of first".into()) };
        held.hears(p, Input::Mouse(pushed(off, turns, (at, most))));
        Ok(())
    }
    /// In flight mode, or out of it: its key tapped, if it is not.
    fn modes(&mut self, p: &mut impl Drives, held: &mut Held, (is, wanted): (bool, bool), gone: f64) -> Result<(), String> {
        if is == wanted {
            self.holds(p, held, &[]);
            return Ok(());
        }
        if gone > HEARD {
            return Err(format!("its mode does not change: {}", if wanted { "flight mode asked for" } else { "hover asked for" }));
        }
        let f = p.world()?;
        let key = f.controls.binds.buttons[binds::MODE].iter().find_map(|b| if let Press::Key(k) = b { Some(k) } else { None });
        let key = code(key.ok_or("no key changes its mode: the player's settings give it none")?)?;
        self.holds(p, held, (gone < TAP).then_some(key).as_slice());
        Ok(())
    }
    fn climbs(&mut self, p: &mut impl Drives, held: &mut Held, way: f64) -> Result<(), String> {
        let [down, up] = axis(p.world()?, 2)?;
        self.holds(p, held, (way != 0.0).then_some(if way > 0.0 { up } else { down }).as_slice());
        Ok(())
    }
    /// These keys down, and none other of its own.
    fn holds(&mut self, p: &mut impl Drives, held: &mut Held, keys: &[KeyCode]) {
        for (code, down) in self.keys.iter().filter(|k| !keys.contains(k)).map(|k| (*k, false)).chain(keys.iter().filter(|k| !self.keys.contains(k)).map(|k| (*k, true))) {
            held.hears(p, Input::Key { code, down, text: None });
        }
        self.keys = keys.to_vec();
    }
    /// Whether it has been so for a while.
    fn rested(&mut self, so: bool, now: f64) -> bool {
        if !so {
            self.rests = None;
            return false;
        }
        now - *self.rests.get_or_insert(now) > 0.4
    }
    /// So much left: wrong, once it has come no nearer by `least` in so long.
    fn nears(&mut self, left: f64, least: f64, (now, most): (f64, f64), why: &str) -> Result<(), String> {
        if left <= 0.0 || left < self.nearest.0 - least {
            self.nearest = (left.max(0.0), now);
        }
        if now - self.nearest.1 > most { Err(why.into()) } else { Ok(()) }
    }
}
/// It is there already, hovered or not.
const BESIDE_IT: f64 = BESIDE[1];

impl Now {
    /// `at`: what is gone to, the way from the planet's middle.
    fn of(f: &Flown, at: Option<V3>) -> Result<Now, String> {
        if !f.pilots() {
            return Err("in no pilot's seat: sit \"the pilot's seat\" first (or be \"the pilot's seat\")".into());
        }
        let s = f.ship.as_ref().ok_or("no ship here")?;
        let b = &s.flying.ship;
        // (Brought in by the game to a place far round the world, it goes out into space and comes down again.)
        let brought = f.hud.modes.arriving.bringing.has_it().then_some(b.at[1]);
        let high = s.high.or(brought).ok_or("too far from the ground of this world: an order flies it over the land alone")?;
        let place = f.over.place();
        let r = place.globe.radius;
        let nears = at.map_or(0.0, |at| {
            let (chart, v) = (f.over.under.chart, s.goes(r));
            let ([x, z], from) = (chart.flat(at, r), chart.flat(s.up, r));
            let to = [x - from[0], z - from[1]];
            (to[0] * v[0] + to[1] * v[2]) / to[0].hypot(to[1]).max(1.0)
        });
        let to = at.map(|at| to_there(place, s.up, at));
        Ok(Now { on: b.on, flies: b.flies, touching: b.touching, high, rises: b.v[1], speed: s.speed(r), to, nears })
    }
}
/// The keys of one of its ways, less and more, as the player has them.
fn axis(f: &Flown, which: usize) -> Result<[KeyCode; 2], String> {
    let of = f.controls.binds.axes[which].iter().find_map(|b| match b {
        AxisBind::Keys(Some(Press::Key(a)), Some(Press::Key(b))) => Some([a, b]),
        _ => None,
    });
    let [a, b] = of.ok_or(format!("no keys for its {}: the player's settings give it none", binds::AXES[which]))?;
    Ok([code(a)?, code(b)?])
}

impl Over {
    /// Where one goes picked, as on the star map: a place of the land, a thing that stands here, or what is so called on this world.
    pub(super) fn picks(&mut self, f: &mut Flown, pool: &Pool, to: &Whither, first: bool) -> Poll<Result<String, String>> {
        Now::of(f, None)?;
        let place = f.over.place().clone();
        let (way, name, said) = match to {
            Whither::On(on) => (way_at(&place, *on), String::new(), String::new()),
            Whither::Named(name) => match self.named(f, pool, name, first)? {
                Some((way, said)) => (way, name.clone(), said),
                None => return Poll::Pending,
            },
        };
        let [lat, lon] = lat_lon(&place, way);
        let world = Place::world(&crate::resume::named(place.mapped.facts.which)).ok_or("no place is kept on this world")?;
        f.goes(Some(To::new(world.on(lat, lon, 0.0), What::Spot, &name)));
        Poll::Ready(Ok(said))
    }
}
