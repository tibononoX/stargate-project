//! What the game says, onto the table: the gate's cues to today's clips (`web/src/lib/sounds.ts`), its loops (the wormhole, the SGC's alarms)
//! and its ring's roll, the jumper's engine and ramp, the body's steps, breath and clothes on their ground, the screens' keys and beeps.
use rules::gate::CueName;

use crate::craft::{Does, Engine, Shot, THROUGH_WALLS};
use crate::foley::{Ground, Hit, HitKind};
use crate::grains::Take;
use crate::treads::{self, Act, tread};
use crate::worn::{self, Breath};
use crate::gates::{Great, Pool, Under};
use crate::made::{ClipPlay, Drive, Gen};
use crate::score::{Hearing, Ticket};

/// Where a cue sounds from: the gate, the DHD (or the SGC's computer that dials), one's own body, or the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Gate,
    Dhd,
    Body,
    Screen,
}
const CHEVRONS: [&str; 7] = ["stargate/chev_usual_1", "stargate/chev_usual_2", "stargate/chev_usual_3", "stargate/chev_usual_4", "stargate/chev_usual_5", "stargate/chev_usual_6", "stargate/chev_usual_7"];
const KEYS: [&str; 7] = ["dhd/dhd_usual_1", "dhd/dhd_usual_2", "dhd/dhd_usual_3", "dhd/dhd_usual_4", "dhd/dhd_usual_5", "dhd/dhd_usual_6", "dhd/dhd_usual_7"];
const THROUGH: [&str; 7] = ["stargate/teleport_1", "stargate/teleport_2", "stargate/teleport_3", "stargate/teleport_4", "stargate/teleport_5", "stargate/teleport_6", "stargate/teleport_7"];
/// Today's chevron number, 1 to 7, as an index.
fn nth(n: Option<usize>) -> usize {
    n.unwrap_or(1).clamp(1, 7) - 1
}
/// A gate cue's row, clip and place, as today. `pick` chooses the way through when the server named none (today's random one).
pub fn of_cue(name: CueName, n: Option<usize>, pick: u32) -> (&'static str, &'static str, From) {
    use CueName::*;
    match name {
        DhdInput => ("dhd key", KEYS[nth(n)], From::Dhd),
        DhdChev => ("chevron", CHEVRONS[nth(n)], From::Gate),
        DhdLock => ("chevron lock", "stargate/chev_usual_7", From::Gate),
        DhdOpen => ("dhd dome", "dhd/dhd_usual_dial", From::Dhd),
        EarthChev => ("earth chevron", "stargate/chev_lock1", From::Gate),
        EarthLock => ("earth lock", "stargate/chev_usual_lock2", From::Gate),
        EarthLockFail => ("earth lock fail", "stargate/chev_usual_lock_fail", From::Gate),
        ChevEnd => ("chevrons off", "stargate/chev_usual_end", From::Gate),
        GateOpen => ("kawoosh", "stargate/gateOpen", From::Gate),
        GateClose => ("shut", "stargate/gateClose", From::Gate),
        DialFail => ("dhd fail", "dhd/dhd_usual_fail", From::Dhd),
        IrisOpen => ("iris open", "stargate/iris_open", From::Gate),
        IrisClose => ("iris shut", "stargate/iris_close", From::Gate),
        IrisHit => ("iris hit", "stargate/iris_hit", From::Gate),
        TravelWormhole => ("through", THROUGH[n.map_or(pick as usize % 7, |n| nth(Some(n)))], From::Body),
        Death => ("death", "stargate/death", From::Gate),
        StartAutoDial => ("auto dial", "ui/startAutoDial", From::Screen),
    }
}
/// A clip of a row played from a place (none: at the ear), from `start` s into it. None if the clip is not there.
pub fn clip(h: &mut Hearing, row: &str, path: &str, at: Option<[f64; 3]>, start: f32, looped: bool) -> Option<Ticket> {
    let clip = h.clips().find(path)?;
    let rate = h.clips().rates[clip];
    let play = ClipPlay { clip, at: f64::from(start.max(0.0) * rate), pitch: 1.0, looped };
    Some(if at.is_none() && from_screen(row) { h.screen(row, Gen::Clip(play)) } else { h.play(row, at, 0.0, Gen::Clip(play), looped) })
}
fn from_screen(row: &str) -> bool {
    crate::table::row(row).is_some_and(|r| r.family == crate::table::Family::Screens && r.ways.air == 0.0 && r.ways.body == 0.0)
}
/// Where a gate and its DHD stand: the middle of its ring, its DHD, the ways to its side (to the right of who looks at its front), up and before it, a metre each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub gate: [f64; 3],
    pub dhd: [f64; 3],
    pub ways: [[f64; 3]; 3],
}
impl Stands {
    /// Upright by the axes of a flat chart: its side x, before it z.
    pub fn upright(gate: [f64; 3], dhd: [f64; 3]) -> Stands {
        Stands { gate, dhd, ways: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] }
    }
    /// So far to its side, over its middle and before it, m.
    fn off(&self, by: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|k| self.gate[k] + (0..3).map(|w| by[w] * self.ways[w][k]).sum::<f64>())
    }
    /// Where a chevron stands on the ring, by the order they lock in: down the right side, down the left... the seventh on top.
    fn chevron(&self, n: usize) -> [f64; 3] {
        let a = [40.0f64, 80.0, 120.0, 240.0, 280.0, 320.0, 0.0][n.min(6)].to_radians();
        self.off([3.0 * base::sums::sin(a), 3.0 * base::sums::cos(a), 0.15])
    }
}
/// A gate cue heard: from the gate, the DHD, the body (the way through), or the interface; under a recording, what it lacks (`gates`).
pub fn cue(h: &mut Hearing, name: CueName, n: Option<usize>, pick: u32, s: &Stands) -> Option<Ticket> {
    let (row, path, from) = of_cue(name, n, pick);
    let at = match from {
        From::Gate => Some(s.gate),
        From::Dhd => Some(s.dhd),
        From::Body | From::Screen => None,
    };
    let of = clip(h, row, path, at, 0.0, false)?;
    under(h, name, n, pick, s);
    Some(of)
}
/// What is made under a cue's recording, each at the recording's own moment (s from its start, measured), dB over its row's.
fn under(h: &mut Hearing, name: CueName, n: Option<usize>, pick: u32, s: &Stands) {
    use CueName::*;
    let mut seed = pick | 1;
    let mut plays = |row: &str, at: [f64; 3], db: f32, of: Under, after: f32, tuned: f32| {
        seed = seed.wrapping_mul(0x9E37_79B9).wrapping_add(1);
        h.play(row, Some(at), db, Gen::Great(Great::new(of, after, tuned, seed)), false);
    };
    let (weight, thrown) = ("gate's weight", "gate's air");
    match name {
        // (A chevron's burst is 0.29 s into its recording; the Earth's, 0.024, its lock's 0.2 and 0.55.)
        DhdChev | DhdLock => {
            let k = if name == DhdLock { 6 } else { nth(n) };
            plays("chevron's clack", s.chevron(k), if k == 6 { 2.0 } else { 0.0 }, Under::Clack, 0.29, 1.0);
            plays(weight, s.gate, if k == 6 { 2.0 } else { 0.0 }, Under::Chevron, 0.29, 1.0);
        }
        EarthChev => {
            plays("chevron's clack", s.chevron(6), 0.0, Under::Clack, 0.024, 1.0);
            plays(weight, s.gate, 0.0, Under::Chevron, 0.024, 1.0);
            plays(weight, s.gate, -2.0, Under::Chevron, 1.195, 1.0);
        }
        EarthLock | EarthLockFail => {
            plays("chevron's clack", s.chevron(6), 1.0, Under::Clack, 0.2, 1.0);
            plays(weight, s.gate, 1.0, Under::Chevron, if name == EarthLock { 0.55 } else { 0.25 }, 1.0);
        }
        ChevEnd => plays(weight, s.gate, -8.0, Under::Chevron, 0.24, 1.0),
        GateOpen => {
            plays(weight, s.gate, 14.0, Under::Blast, 0.0, 1.0);
            // (Thrown before it, and out to each side past one's ears.)
            for (off, db) in [([0.0, 0.0, 5.0], 0.0), ([-6.0, 1.0, 3.0], -3.0), ([6.0, 1.0, 3.0], -3.0)] {
                plays(thrown, s.off(off), db, Under::Thrown, 0.0, 1.0);
            }
        }
        GateClose => {
            plays(weight, s.gate, 4.0, Under::Snap, 0.0, 1.0);
            for side in [-3.5, 3.5] {
                plays(thrown, s.off([side, 0.0, 1.0]), -11.0, Under::Drawn, 0.0, 1.0);
            }
        }
        IrisHit => plays(weight, s.gate, 2.0, Under::Struck, 0.0, 1.0),
        IrisClose | IrisOpen => plays(weight, s.gate, -8.0, Under::Chevron, 0.04, 1.0),
        // (Each key its own note in the glass.)
        DhdInput => plays("dhd's stone", s.dhd, 0.0, Under::Key, 0.0, [1.0, 1.122, 1.189, 1.335, 1.498, 1.587, 1.782][nth(n)]),
        DhdOpen => plays("dhd's stone", s.dhd, 8.0, Under::Dome, 0.0, 1.0),
        DialFail => plays("dhd's stone", s.dhd, 5.0, Under::Refused, 0.0, 1.0),
        TravelWormhole | Death | StartAutoDial => {}
    }
}
/// The SGC's alarms: while it dials out, and while a gate dials in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alarm {
    Dialling,
    Offworld,
}
/// The gate's own sound as one steps out of the wormhole there, one of its seven by the trip's seed; how far into it its burst is, s: where it first is a quarter
/// as loud as it gets.
pub fn through(h: &Hearing, seed: u32) -> Option<(ClipPlay, f32)> {
    let (_, path, _) = of_cue(CueName::TravelWormhole, None, seed);
    let clip = h.clips().find(path)?;
    let pcm = h.clips().pcm.get(clip)?;
    let most = pcm.iter().fold(0.0f32, |a, x| a.max(x.abs()));
    let burst = pcm.iter().position(|x| x.abs() > 0.25 * most)? as f32 / h.clips().rates[clip];
    Some((ClipPlay { clip, at: 0.0, pitch: 1.0, looped: false }, burst))
}
/// A gate's lasting sounds: its wormhole's hum, the alarm, the ring's roll; kept as the gate says.
#[derive(Clone, Copy, Debug, Default)]
pub struct GateLoops {
    /// Its hum, and its pool's shimmer over it.
    wormhole: Option<[Ticket; 2]>,
    alarm: Option<(Alarm, Ticket)>,
    ring: Option<(u64, Ticket)>,
}
/// What a gate wants heard now: its wormhole showing (and the iris shut over it), the alarm, the ring rolling (an id for this roll, back to rest
/// or not, the seconds left of it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateNow {
    pub at: [f64; 3],
    pub wormhole: bool,
    pub iris: bool,
    pub alarm: Option<Alarm>,
    pub ring: Option<(u64, bool, f32)>,
}
/// The iris over the wormhole: its hum some 20 dB down, as through a wall of trinium.
const IRIS_HUSH: f32 = -20.0;
impl GateLoops {
    pub fn set(&mut self, h: &mut Hearing, g: &GateNow) {
        match (g.wormhole, self.wormhole) {
            (true, None) => {
                let hum = clip(h, "wormhole", "stargate/wormholeLoop", Some(g.at), 0.0, true);
                self.wormhole = hum.map(|t| [t, h.play("gate's pool", Some(g.at), 0.0, Gen::Pool(Pool::new(23, crate::RATE)), true)]);
            }
            (false, Some(both)) => {
                for t in both {
                    h.stop(t);
                }
                self.wormhole = None;
            }
            _ => {}
        }
        for (t, hush) in self.wormhole.into_iter().flat_map(|w| w.into_iter().zip([IRIS_HUSH, 2.0 * IRIS_HUSH])) {
            h.louder(t, if g.iris { hush } else { 0.0 });
        }
        if self.alarm.map(|a| a.0) != g.alarm {
            if let Some((_, t)) = self.alarm.take() {
                h.stop(t);
            }
            self.alarm = g.alarm.and_then(|a| {
                let (row, path) = match a {
                    Alarm::Dialling => ("dialling alarm", "alarms/sgc_alarm"),
                    Alarm::Offworld => ("offworld alarm", "alarms/sgc_offworld-alarm"),
                };
                clip(h, row, path, None, 0.0, true).map(|t| (a, t))
            });
        }
        let id = g.ring.map(|r| r.0);
        if self.ring.map(|r| r.0) != id {
            if let Some((_, t)) = self.ring.take() {
                h.stop(t);
            }
            self.ring = g.ring.and_then(|(id, back, left)| {
                let (row, path) = if back { ("ring back", "stargate/ringRollFail") } else { ("ring", "stargate/ringRoll") };
                // (What is left of the roll: its clip from as far in.)
                let long = h.clips().find(path).map_or(0.0, |c| h.clips().seconds(c));
                clip(h, row, path, Some(g.at), long - left, false).map(|t| (id, t))
            });
        }
    }
    /// All its sounds stopped (one has gone from the gate).
    pub fn stop(&mut self, h: &mut Hearing) {
        let [hum, pool] = self.wormhole.take().map_or([None; 2], |w| w.map(Some));
        for t in [hum, pool, self.alarm.take().map(|a| a.1), self.ring.take().map(|r| r.1)].into_iter().flatten() {
            h.stop(t);
        }
    }
}
/// The jumper (`craft`): its two sides from outside, or from its cabin, by how hard it strains and how hard the air presses on it; what it does that is heard once.
#[derive(Clone, Copy, Debug, Default)]
pub struct Jumper {
    sides: Option<(Whence, [Ticket; 2])>,
    more: More,
    /// What it did as it was last told, its ramp's sound on its way.
    did: Option<Does>,
    ramp: [Option<Ticket>; 2],
    /// What of it is heard once from within it, or by who follows it: turned with it as it goes.
    once: [Option<Once>; 8],
}
/// One of those: from where it is heard; to its left, over it, to its nose.
#[derive(Clone, Copy, Debug)]
struct Once {
    ticket: Ticket,
    from: Whence,
    off: [f64; 3],
}
/// What the jumper does now: how far up its engine is wound (0: stopped), heard from its cabin (`aboard`) or outside, where, how hard it strains and how
/// hard the air presses on it (each 0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JumperNow {
    pub up: f32,
    pub aboard: bool,
    pub at: [f64; 3],
    pub strain: f32,
    pub press: f32,
}
/// More of it: the ways to its left and to its nose; how far its pods are out (none: by how the air presses on it), how much it moves about in hover, how far its ramp
/// is down, each 0 to 1; seen from outside by who flies it: it is heard whole then, in space too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct More {
    pub left: [f64; 3],
    pub nose: [f64; 3],
    pub pods: Option<f32>,
    pub moves: f32,
    pub open: f32,
    pub followed: bool,
}
impl Default for More {
    fn default() -> More {
        More { left: [1.0, 0.0, 0.0], nose: [0.0, 0.0, 1.0], pods: None, moves: 0.0, open: 0.0, followed: false }
    }
}
/// From where it is heard: outside, through the air; in its cabin; outside, by who flies it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Whence {
    Outside,
    Within,
    Followed,
}
/// m from its middle to each of its pods; from its middle back to its ramp.
const PODS: f64 = 1.9;
const HINGE: f64 = 3.5;
/// Followed, it is heard so much under what it is at a metre, dB: as some fifteen metres off, wherever the camera is.
const FOLLOWED: f32 = -19.0;
/// Its left side and its right as it lasts: from within, the ways to them; else its pods.
fn sides_off(from: Whence, k: usize) -> [f64; 3] {
    let side = if k == 0 { 1.0 } else { -1.0 };
    if from == Whence::Within { [0.94 * side, 0.0, -0.34] } else { [PODS * side, 0.0, 0.0] }
}
impl Jumper {
    /// More of how it is now, for what is told next.
    pub fn more(&mut self, more: More) {
        self.more = more;
    }
    fn from(&self, j: &JumperNow) -> Whence {
        if self.more.followed {
            Whence::Followed
        } else if j.aboard {
            Whence::Within
        } else {
            Whence::Outside
        }
    }
    pub fn set(&mut self, h: &mut Hearing, j: &JumperNow, seed: u32) {
        let m = self.more;
        // (Its pods, where they are not told: out as it goes fast.)
        let pods = m.pods.unwrap_or(if j.press > 0.02 { 1.0 } else { 0.0 });
        let d = Drive { a: j.strain, b: j.press, c: j.up, d: pods, e: m.moves, f: m.open };
        // (Stopped, till it has wound down; the air over it falling is heard still.)
        let want = (j.up > 0.0 || j.press > 0.01).then(|| self.from(j));
        if self.sides.map(|s| s.0) != want {
            // (Those heard from elsewhere go as these come.)
            let were = self.sides.take();
            self.sides = want.map(|from| {
                let side = |k: usize| {
                    let g = Gen::Engine(Engine::new(h.clips(), k, from == Whence::Within, seed, crate::RATE).as_it_is(d));
                    let way = self.way(h, j, from, sides_off(from, k));
                    match from {
                        Whence::Outside => h.play("engine", Some(way), 0.0, g, true),
                        Whence::Within => h.with_one("cabin", way, (0.0, 20_000.0), g, true),
                        Whence::Followed => h.with_one("engine", way, (FOLLOWED, 20_000.0), g, true),
                    }
                };
                (from, [0, 1].map(side))
            });
            were.iter().flat_map(|w| w.1).for_each(|t| h.stop(t));
        }
        for k in 0..self.once.len() {
            let Some(o) = self.once[k].filter(|o| h.playing(o.ticket)) else {
                self.once[k] = None;
                continue;
            };
            h.turned(o.ticket, self.way(h, j, o.from, o.off));
        }
        let Some((from, sides)) = self.sides else { return };
        for (k, t) in sides.into_iter().enumerate() {
            let way = self.way(h, j, from, sides_off(from, k));
            if from == Whence::Outside { h.moved(t, way) } else { h.turned(t, way) }
            h.drive(t, d);
        }
    }
    /// Where something of it is, so far to its left, over it and to its nose (m); or the way to it, for who is in it or follows it.
    fn way(&self, h: &Hearing, j: &JumperNow, from: Whence, [left, over, nose]: [f64; 3]) -> [f64; 3] {
        let ([lx, ly, lz], [nx, ny, nz]) = (self.more.left, self.more.nose);
        let up = [ny * lz - nz * ly, nz * lx - nx * lz, nx * ly - ny * lx];
        let ear = if from == Whence::Followed { h.ear_at() } else { [0.0; 3] };
        let at = if from == Whence::Within { [0.0; 3] } else { j.at };
        std::array::from_fn(|k| at[k] - ear[k] + self.more.left[k] * left + up[k] * over + self.more.nose[k] * nose)
    }
    /// What it does now: what of it is heard once, as it begins.
    pub fn does(&mut self, h: &mut Hearing, j: &JumperNow, now: Does) {
        let Some(was) = self.did.replace(now) else { return };
        if was == now {
            return;
        }
        let from = self.from(j);
        Does::heard(&was, &now, |shot| {
            // (Its ramp turned back, or at its stop: what was heard of its way is over.)
            if matches!(shot, Shot::Ramp | Shot::RampStops) {
                self.ramp.iter_mut().filter_map(Option::take).for_each(|t| h.stop(t));
            }
            let sounds = self.shot_heard(h, j, from, shot);
            if shot == Shot::Ramp {
                self.ramp = sounds;
            }
        });
    }
    /// What of it is heard once: from each of its sides where it has two, from where it is on it, or round who is in it.
    fn shot_heard(&mut self, h: &mut Hearing, j: &JumperNow, from: Whence, shot: Shot) -> [Option<Ticket>; 2] {
        let (row, name, aboard, clear) = shot.told();
        let ([left, over, nose], two) = shot.from_within();
        let ramp = matches!(shot, Shot::Ramp | Shot::RampStops);
        [0, 1].map(|k| {
            if k == 1 && !two {
                return None;
            }
            let side = if k == 0 { 1.0 } else { -1.0 };
            let clip = h.clips().find(&if two { format!("{name} {k}") } else { name.to_string() })?;
            let source = Gen::Clip(ClipPlay { clip, at: 0.0, pitch: 1.0, looped: false });
            // (Of its two sides, each its half.)
            let half = if two { -3.0 } else { 0.0 };
            let off = match from {
                Whence::Within => [left * side, over, nose],
                _ if ramp => [0.8 * side, 0.0, -HINGE],
                _ => [PODS * side, 0.0, 0.0],
            };
            let way = self.way(h, j, from, off);
            let ticket = match from {
                Whence::Outside => return Some(h.play(row, Some(way), half, source, false)),
                Whence::Within => h.with_one(row, way, (half + aboard, if clear { 20_000.0 } else { THROUGH_WALLS }), source, false),
                Whence::Followed => h.with_one(row, way, (half + FOLLOWED, 20_000.0), source, false),
            };
            if let Some(free) = self.once.iter_mut().find(|o| o.is_none()) {
                *free = Some(Once { ticket, from, off });
            }
            Some(ticket)
        })
    }
    /// Gone (another world, no jumper there): what it did is told anew.
    pub fn gone(&mut self, h: &mut Hearing) {
        if let Some((_, sides)) = self.sides.take() {
            sides.into_iter().for_each(|t| h.stop(t));
        }
        self.did = None;
    }
    /// Its mode changed, felt through its hull from its cabin: a low note, Hz, of its own for each.
    pub fn mode(&self, h: &mut Hearing, hz: f32, seed: u32) -> Ticket {
        h.play("mode", None, 0.0, Gen::Hit(Hit::new(HitKind::Shift(hz), seed, crate::RATE)), false)
    }
}
/// What the body did, as the sim says (`sim::person::body::Cue`), for sound's own use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// A heel come down.
    Step,
    /// The ball of a foot: after a walk's heel, or a run's one strike.
    Ball,
    Push,
    Scuff,
    Skid,
    Jump,
    Land,
    Cloth,
    Gear,
    Inhale,
    Exhale,
    Effort,
}
/// A walk's force: the levels are at it.
const WALKS: f32 = 0.3;
/// The ball of a foot that comes down so hard is a run's strike.
const STRIKE: f32 = 0.45;
/// dB against a walk's step: what is worn, nearer the ear than one's feet; a leg through grass; a breath, at the ear.
const CLOTH: f32 = -15.0;
const GEAR: f32 = -14.0;
const BRUSH: f32 = -6.0;
const BREATH: f32 = -4.6;
/// Voices kept for what matters more than one's clothes.
const FEW: usize = 7;
/// Nothing sharp in a step quieter than a walk's: the highs it keeps, Hz.
fn softened(force: f32) -> f32 {
    if force >= 0.25 { 20_000.0 } else { 16_000.0 * (force.max(0.03) / 0.25).powf(1.2) }
}
/// So much harder than a walk, dB: by the power `p` of its force.
fn harder(force: f32, p: f32) -> f32 {
    20.0 * p * (force / WALKS).log10()
}
/// One's own body or another's (`at`: none for one's own, at one's ear), on its ground; `force` 0 to 1 (a walk's 0.3), `seconds` a breath's or a skid's length.
pub fn body(h: &mut Hearing, did: Body, ground: Ground, force: f32, seconds: f32, at: Option<[f64; 3]>, seed: u32) -> Ticket {
    let f = force.clamp(0.02, 1.0);
    // (Never twice as loud either.)
    let by = 3.0 * (crate::dsp::Noise::new(seed ^ 0x5bd1).share() - 0.5);
    let boot = |act: Act| tread(ground, act, seed, crate::RATE).heard(1.0, softened(f), 0.0);
    let on = |act: Act| act.loud() + treads::loud(ground) + harder(f, 0.9) + by;
    let worn = |h: &mut Hearing, t: Take, db: f32, later: f32| h.play("step", at, db + by, Gen::Take(t.heard(1.0, 20_000.0, later)), false);
    let breath = |h: &mut Hearing, out: bool, hard: bool, long: f32, k: f32| h.play("step", None, crate::dsp::db(k) + BREATH, Gen::Breath(Breath::new((out, hard), long, seed)), false);
    // (What is worn is left out where voices are few: a step's is worth more.)
    if matches!(did, Body::Cloth | Body::Gear) && h.free() < FEW {
        return Ticket(0);
    }
    match did {
        Body::Step => h.play("step", at, on(Act::Heel), Gen::Take(boot(Act::Heel)), false),
        Body::Ball => {
            let act = if f >= STRIKE { Act::Run } else { Act::Ball };
            h.play("step", at, on(act), Gen::Take(boot(act)), false)
        }
        Body::Push => h.play("step", at, on(Act::Push), Gen::Take(boot(Act::Push)), false),
        Body::Scuff => h.play("step", at, on(Act::Scuff), Gen::Take(boot(Act::Scuff)), false),
        Body::Skid => h.play("step", at, on(Act::Skid), Gen::Take(boot(Act::Skid).cut((seconds + 0.12).clamp(0.3, 1.15))), false),
        Body::Jump => {
            worn(h, worn::cloth(seed ^ 1, crate::RATE), CLOTH + 5.0, 0.0);
            h.play("step", at, on(Act::Push) + 4.0, Gen::Take(boot(Act::Push)), false)
        }
        // (What one carries comes down after one.)
        Body::Land => {
            worn(h, worn::gear(seed ^ 1, crate::RATE), GEAR + 9.0 + crate::dsp::db(f), 0.045);
            if f > 0.35 {
                worn(h, worn::cloth(seed ^ 2, crate::RATE), CLOTH + 6.6 + crate::dsp::db(f), 0.03);
            }
            h.play("landing", at, on(Act::Land), Gen::Take(boot(Act::Land)), false)
        }
        Body::Cloth => worn(h, worn::cloth(seed, crate::RATE), CLOTH + harder(f, 0.7), 0.0),
        Body::Gear => worn(h, worn::gear(seed, crate::RATE), GEAR + harder(f, 0.8), 0.0),
        // (At rest all but silent, through the nose; out of breath through the mouth.)
        Body::Inhale => breath(h, false, f >= 0.35, seconds.max(0.3), 0.75 * (0.07 + 0.6 * f.powf(1.4))),
        Body::Exhale => breath(h, true, f >= 0.35, seconds.max(0.3), 0.07 + 0.6 * f.powf(1.4)),
        Body::Effort => breath(h, true, true, 0.27, 0.35 + 0.5 * f),
    }
}
/// A leg swinging through what grows there, 0 to 1 (1: to the knees).
pub fn brushed(h: &mut Hearing, much: f32, force: f32, at: Option<[f64; 3]>, seed: u32) {
    if much > 0.02 && h.free() >= FEW {
        h.play("step", at, BRUSH + crate::dsp::db(much) + harder(force.clamp(0.02, 1.0), 0.8), Gen::Take(worn::brush(seed, crate::RATE).heard(1.0, 20_000.0, 0.02)), false);
    }
}
/// A whole step of a walk, where no body says what its feet do (a tool's, a measure's): the heel, the ball after it.
pub fn stride(h: &mut Hearing, ground: Ground, force: f32, at: Option<[f64; 3]>, seed: u32) {
    body(h, Body::Step, ground, force, 0.0, at, seed);
    let ball = tread(ground, Act::Ball, seed ^ 7, crate::RATE).heard(1.0, softened(force), 0.13);
    h.play("step", at, Act::Ball.loud() + treads::loud(ground) + harder(force.clamp(0.02, 1.0), 0.9), Gen::Take(ball), false);
}
/// A screen's key pressed, or its beep (Hz, s), from where it stands.
pub fn key(h: &mut Hearing, at: [f64; 3], seed: u32) -> Ticket {
    h.play("key", Some(at), 0.0, Gen::Hit(Hit::new(HitKind::Key, seed, crate::RATE)), false)
}
pub fn beep(h: &mut Hearing, at: [f64; 3], hz: f32, seconds: f32, seed: u32) -> Ticket {
    h.play("beep", Some(at), 0.0, Gen::Hit(Hit::new(HitKind::Beep(hz, seconds), seed, crate::RATE)), false)
}
/// The chat's note: the interface's, not the place's.
pub fn chat(h: &mut Hearing) -> Option<Ticket> {
    clip(h, "chat", "ui/notif", None, 0.0, false)
}
