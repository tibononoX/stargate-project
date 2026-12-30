//! What the game says, onto the table: the gate's cues to today's clips (`web/src/lib/sounds.ts`), its loops (the wormhole, the SGC's alarms)
//! and its ring's roll, the jumper's engine and ramp, the body's steps, breath and clothes on their ground, the screens' keys and beeps.
use base::glam::Vec3;

use rules::gate::CueName;

use crate::boots;
use crate::craft::breaks::Breaks;
use crate::craft::rush::{self, Rush};
use crate::craft::travels::{Path, Watched};
use crate::craft::voice::Voice;
use crate::craft::{Does, Engine, Ship, Shot, THROUGH_WALLS};
use crate::foley::{Ground, Hit, HitKind};
use crate::grains::Take;
use crate::made::{ClipPlay, Drive, Gen};
use crate::score::{Hearing, Ticket, Trod};
use crate::treads::{self, Act, tread};
use crate::worn::{self, Breath};

/// Where a cue sounds from: the gate, the DHD (or the SGC's computer that dials), one's own body, or the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Gate,
    Dhd,
    Body,
    Screen,
}
const CHEVRONS: [&str; 7] =
    ["stargate/chev_usual_1", "stargate/chev_usual_2", "stargate/chev_usual_3", "stargate/chev_usual_4", "stargate/chev_usual_5", "stargate/chev_usual_6", "stargate/chev_usual_7"];
const KEYS: [&str; 7] = ["dhd/dhd_usual_1", "dhd/dhd_usual_2", "dhd/dhd_usual_3", "dhd/dhd_usual_4", "dhd/dhd_usual_5", "dhd/dhd_usual_6", "dhd/dhd_usual_7"];
const THROUGH: [&str; 7] =
    ["stargate/teleport_1", "stargate/teleport_2", "stargate/teleport_3", "stargate/teleport_4", "stargate/teleport_5", "stargate/teleport_6", "stargate/teleport_7"];
/// s into each its splash falls: some near silence before it (the middle of its rise, measured as it is played: `each_way_through_splashes_as_one_comes_out`).
const SPLASHES: [f32; 7] = [0.218, 0.235, 0.221, 0.211, 0.226, 0.201, 0.248];
/// How far into the way through that `pick` chooses its splash falls, s.
pub fn splashes(pick: u32) -> f32 {
    SPLASHES[pick as usize % 7]
}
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
/// A drop from a cave's roof falls in the water on its stone: the tap, and the bubble that rings in it, a smaller one after it at times.
pub fn drop_falls(h: &mut Hearing, at: [f64; 3], seed: u32) -> Ticket {
    let t = drop_of(seed, crate::RATE);
    let by = 7.0 * (crate::dsp::Noise::new(seed ^ 0x3c1).share() - 0.6);
    h.play("drop", Some(at), by, Gen::Take(t), false)
}
pub fn drop_of(seed: u32, rate: f32) -> Take {
    let mut t = Take::new(seed, 0.3, rate);
    let (radius, more) = (t.scaled([0.0012, 0.0034]), t.between(0.0, 1.0));
    t.burst(0.0, 0.5, 0.0015, [1200.0, 9000.0], 0.0002);
    t.bubble(0.004, 1.0, radius, 0.1, 0.35);
    if more < 0.6 {
        t.bubble(0.02 + 0.05 * more, 0.45, radius * (0.5 + 0.4 * more), 0.15, 0.45);
    }
    t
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
/// Where a gate and its DHD stand: the middle of its ring, its DHD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub gate: [f64; 3],
    pub dhd: [f64; 3],
}
impl Stands {
    pub fn upright(gate: [f64; 3], dhd: [f64; 3]) -> Stands {
        Stands { gate, dhd }
    }
}
/// A gate cue heard, its recording as it is and nothing with it: from the gate, the DHD, all round one (the way through), or the interface.
pub fn cue(h: &mut Hearing, name: CueName, n: Option<usize>, pick: u32, s: &Stands) -> Option<Ticket> {
    let (row, path, from) = of_cue(name, n, pick);
    let at = match from {
        From::Gate => Some(s.gate),
        From::Dhd => Some(s.dhd),
        From::Body | From::Screen => None,
    };
    if from == From::Body {
        return through(h, n, pick);
    }
    clip(h, row, path, at, 0.0, false)
}
/// One goes through a gate's water: one of its seven recordings, whole, round one, its middle ahead.
pub fn through(h: &mut Hearing, n: Option<usize>, pick: u32) -> Option<Ticket> {
    through_from(h, n, pick, 0.0)
}
/// The same, `from` so far into it, s: of the near silence before its splash, where that is to fall sooner.
pub fn through_from(h: &mut Hearing, n: Option<usize>, pick: u32, from: f32) -> Option<Ticket> {
    let (row, path, _) = of_cue(CueName::TravelWormhole, n, pick);
    let way = h.about(Vec3::Z);
    let clip = h.clips().find(path)?;
    let at = f64::from(from.max(0.0)) * f64::from(h.clips().rates[clip]);
    Some(h.with_one(row, way, (0.0, 20_000.0), Gen::Clip(ClipPlay { clip, at, pitch: 1.0, looped: false }), false))
}
/// The SGC's alarms: while it dials out, and while a gate dials in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alarm {
    Dialling,
    Offworld,
}
/// A gate's lasting sounds: its wormhole's hum, the alarm, the ring's roll; kept as the gate says.
#[derive(Clone, Copy, Debug)]
pub struct GateLoops {
    /// The way to its side, a metre.
    pub side: [f64; 3],
    /// Its open water, from its middle and its two sides.
    wormhole: Option<[Ticket; 3]>,
    alarm: Option<(Alarm, Ticket)>,
    ring: Option<(u64, Ticket)>,
}
impl Default for GateLoops {
    fn default() -> GateLoops {
        GateLoops { side: [1.0, 0.0, 0.0], wormhole: None, alarm: None, ring: None }
    }
}
/// Its open water's one recording (42 s, round and round) heard from three places at once, each at another moment of it, so that it is as wide as the ring with nothing done
/// to it: m to its side, s into it, dB.
const WATER: [(f64, f32, f32); 3] = [(0.0, 0.0, -3.0), (-2.9, 14.0, -6.0), (2.9, 27.0, -6.0)];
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
                let of = WATER.map(|(off, from, db)| {
                    let at = std::array::from_fn(|k| g.at[k] + off * self.side[k]);
                    clip(h, "wormhole", "stargate/wormholeLoop", Some(at), from, true).map(|t| (t, db))
                });
                if let [Some(a), Some(b), Some(c)] = of {
                    self.wormhole = Some([a.0, b.0, c.0]);
                }
            }
            (false, Some(all)) => {
                for t in all {
                    h.stop(t);
                }
                self.wormhole = None;
            }
            _ => {}
        }
        for (t, (_, _, db)) in self.wormhole.into_iter().flat_map(|w| w.into_iter().zip(WATER)) {
            h.louder(t, db + if g.iris { IRIS_HUSH } else { 0.0 });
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
        let water = self.wormhole.take().into_iter().flatten();
        for t in water.chain(self.alarm.take().map(|a| a.1)).chain(self.ring.take().map(|r| r.1)) {
            h.stop(t);
        }
    }
}
/// The jumper (`craft`): its two sides from outside, or from its cabin, by how hard it strains and how hard the air presses on it; what it does that is heard once.
#[derive(Clone, Debug, Default)]
pub struct Jumper {
    sides: Option<(Whence, [Ticket; 2])>,
    /// The rush of it as it goes by one.
    rush: Option<Ticket>,
    /// Whether it breaks through the speed of sound; what it did, its sound on its way; how high that is heard; how often it has been heard to rip the sky.
    watched: Watched,
    path: Path,
    pitch: f32,
    broke: u32,
    more: More,
    /// Another ship than the one heard till now.
    other: bool,
    /// The figures what lasts of it was begun by.
    voice: Option<Voice>,
    /// What it did as it was last told, its ramp's sound on its way.
    did: Option<Does>,
    ramp: [Option<Ticket>; 2],
    /// Its power's, up or down.
    power: [Option<Ticket>; 2],
    /// What of it is heard once from within it, or by who follows it: turned with it as it goes.
    once: [Option<Once>; 8],
    /// The air that rushes by an opening of it.
    leaks: Option<Ticket>,
}
/// What goes by an opening of a ship, for who is aboard: how much, kg/s, how big the opening is, m²; where it is, to its left, over one, to its nose; how much of a shut door is before it, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaks {
    pub kg: f32,
    pub wide: f32,
    pub off: [f64; 3],
    pub behind: f32,
}
/// Behind a shut door aboard a sound is so much quieter, dB, and keeps its highs to so many Hz.
const DOOR_SHUT: (f32, f32) = (14.0, 450.0);
fn behind(by: f32, cut: f32) -> (f32, f32) {
    (-DOOR_SHUT.0 * by, if by > 0.0 { cut.min(20_000.0 * (DOOR_SHUT.1 / 20_000.0).powf(by)) } else { cut })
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
    /// How fast it goes and which way, m/s, on the planet.
    pub goes: [f64; 3],
    /// Which ship it is.
    pub ship: Ship,
    /// How much of a shut door is between who is aboard and its ramp or its hatch, 0 to 1.
    pub behind: f32,
}
impl Default for More {
    fn default() -> More {
        More { left: [1.0, 0.0, 0.0], nose: [0.0, 0.0, 1.0], pods: None, moves: 0.0, open: 0.0, followed: false, goes: [0.0; 3], ship: Ship::Jumper, behind: 0.0 }
    }
}
/// From where it is heard: outside, through the air; in its cabin; outside, by who flies it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Whence {
    Outside,
    Within,
    Followed,
}
/// Followed, it is heard so much under what it is at a metre, dB: as some fifteen metres off, wherever the camera is.
const FOLLOWED: f32 = -19.0;
/// Its left side and its right as it lasts: from within, the ways to them; else its pods.
fn sides_off(ship: Ship, from: Whence, k: usize) -> [f64; 3] {
    let side = if k == 0 { 1.0 } else { -1.0 };
    if from == Whence::Within { [0.94 * side, 0.0, -0.34] } else { [ship.own().sides * side, 0.0, 0.0] }
}
impl Jumper {
    /// More of how it is now, for what is told next.
    pub fn more(&mut self, more: More) {
        self.other |= more.ship != self.more.ship;
        self.more = more;
    }
    /// Which ship is heard.
    pub fn ship(&self) -> Ship {
        self.more.ship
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
        let (own, from) = (self.more, self.from(j));
        let through = self.watched.told(Vec3::from(own.goes.map(|v| v as f32)).length(), h.sound_goes());
        self.path.told(h.now(), j, &own, through);
        self.pitch = 1.0;
        let sound = h.sound_goes().filter(|_| from == Whence::Outside);
        let Some(sound) = sound else {
            self.path.forget();
            return self.set_as(h, j, seed);
        };
        // (Through the air it is heard as it was when that left it.)
        let Some(a) = self.path.arrives(h.ear_at(), sound, h.now()) else { return self.silent(h) };
        (self.more, self.pitch) = (a.more, a.pitch);
        if a.rips {
            self.rips(h, &a.now, seed);
        }
        self.set_as(h, &a.now, seed);
        self.more = own;
    }
    /// Nothing of what lasts of it is heard.
    fn silent(&mut self, h: &mut Hearing) {
        let sides = self.sides.take().into_iter().flat_map(|s| s.1);
        sides.chain(self.rush.take()).for_each(|t| h.stop(t));
    }
    fn set_as(&mut self, h: &mut Hearing, j: &JumperNow, seed: u32) {
        let m = self.more;
        if std::mem::take(&mut self.other) {
            self.gone(h);
        }
        // (Its pods, where they are not told: out as it goes fast.)
        let pods = m.pods.unwrap_or(if j.press > 0.02 { 1.0 } else { 0.0 });
        let d = Drive { a: j.strain, b: j.press, c: j.up, d: pods, e: m.moves, f: m.open };
        // (Stopped, till it has wound down; the air over it falling is heard still.)
        let want = (j.up > 0.0 || j.press > 0.01).then(|| self.from(j));
        if j.up > 0.5 {
            h.jumper_by(j.at, self.from(j) != Whence::Outside);
        }
        // (Its figures changed, in a tool: what lasts begins anew by them, the one dying away under the other.)
        let voice = h.own().ship(m.ship);
        let anew = self.voice.replace(voice) != Some(voice);
        if anew {
            self.rush.take().into_iter().for_each(|t| h.stop(t));
        }
        if anew || self.sides.map(|s| s.0) != want {
            // (Those heard from elsewhere go as these come.)
            let were = self.sides.take();
            self.sides = want.map(|from| {
                let side = |k: usize| {
                    let g = Gen::Engine(Engine::of((m.ship, &voice), h.clips(), k, from == Whence::Within, seed, crate::RATE).as_it_is(d));
                    let way = self.way(h, j, from, sides_off(m.ship, from, k));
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
        self.rushes(h, j, seed);
        let Some((from, sides)) = self.sides else { return };
        for (k, t) in sides.into_iter().enumerate() {
            let way = self.way(h, j, from, sides_off(m.ship, from, k));
            if from == Whence::Outside {
                h.moved(t, way);
                h.goes(t, m.goes, self.pitch);
            } else {
                h.turned(t, way)
            }
            h.drive(t, d);
        }
    }
    /// Going by one who stands outside, near and fast: the rush of it.
    fn rushes(&mut self, h: &mut Hearing, j: &JumperNow, seed: u32) {
        let ear = h.ear_at();
        let at = Vec3::from(std::array::from_fn::<f32, 3, _>(|k| (j.at[k] - ear[k]) as f32));
        let goes = Vec3::from(self.more.goes.map(|v| v as f32));
        if !rush::is_fast(goes) || self.sides.is_none_or(|s| s.0 != Whence::Outside) {
            self.rush.take().into_iter().for_each(|t| h.stop(t));
            return;
        }
        let d = rush::rushes(at, goes);
        let ship = self.more.ship;
        let passing = h.own().ship(ship).passing;
        let t = *self.rush.get_or_insert_with(|| h.play("engine", Some(j.at), passing, Gen::Rush(Rush::new(ship, d, seed, crate::RATE)), true));
        h.moved(t, j.at);
        h.goes(t, self.more.goes, self.pitch);
        h.drive(t, d);
    }
    /// Faster than sound: the sky ripped open, as it breaks through or its sound comes all at once; for those outside it alone (the owner, 2026-12-28), never who flies it.
    fn rips(&mut self, h: &mut Hearing, j: &JumperNow, seed: u32) {
        let ear = h.ear_at();
        let off = Vec3::from(std::array::from_fn::<f32, 3, _>(|k| (j.at[k] - ear[k]) as f32)).length();
        self.broke = self.broke.wrapping_add(1);
        let sky = Breaks::new(self.more.ship, off, seed ^ self.broke.wrapping_mul(0x9e37_79b9), crate::RATE);
        let faster = h.own().ship(self.more.ship).faster;
        h.play("breaks", Some(j.at), faster, Gen::Breaks(sky), false);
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
            let power = matches!(shot, Shot::PowersUp | Shot::PowersDown);
            if power {
                // (Turned off as it came up, or on as it went down: what was heard of that is over.)
                self.power.iter_mut().filter_map(Option::take).for_each(|t| h.stop(t));
                if from == Whence::Within {
                    self.shot_heard(h, j, from, Shot::Keys);
                }
            }
            let sounds = self.shot_heard(h, j, from, shot);
            if shot == Shot::Ramp {
                self.ramp = sounds;
            } else if power {
                self.power = sounds;
            }
        });
    }
    /// The air that rushes by an opening of it now, for who is aboard; none does, or he is out of it: none.
    pub fn leaks(&mut self, h: &mut Hearing, now: Option<Leaks>, seed: u32) {
        let told = now.and_then(|l| Some((l, crate::craft::leak::heard(l.kg, l.wide)?)));
        let Some((l, [db, hz])) = told else {
            return self.leaks.take().into_iter().for_each(|t| h.stop(t));
        };
        let way = {
            let ([lx, ly, lz], [nx, ny, nz]) = (self.more.left, self.more.nose);
            let up = [ny * lz - nz * ly, nz * lx - nx * lz, nx * ly - ny * lx];
            std::array::from_fn(|k| self.more.left[k] * l.off[0] + up[k] * l.off[1] + self.more.nose[k] * l.off[2])
        };
        let (less, cut) = behind(l.behind, 20_000.0);
        let new = || crate::craft::leak::Leak::new(hz, seed);
        let t = *self.leaks.get_or_insert_with(|| h.with_one("rushing air", way, (db + less, cut), Gen::Leak(new()), true));
        h.turned(t, way);
        h.louder(t, db + less);
        h.drive(t, Drive { a: hz, ..Drive::default() });
    }
    /// Its screens change, for who is in its cabin (a ship with no sound for it: nothing).
    pub fn screens(&mut self, h: &mut Hearing, j: &JumperNow) {
        self.touched(h, j, Shot::Screen);
    }
    /// A key of its panel, or its screen: heard by who is aboard alone.
    pub(crate) fn touched(&mut self, h: &mut Hearing, j: &JumperNow, shot: Shot) {
        if self.from(j) == Whence::Within {
            self.shot_heard(h, j, Whence::Within, shot);
        }
    }
    /// What of it is heard once: from each of its sides where it has two, from where it is on it, or round who is in it.
    fn shot_heard(&mut self, h: &mut Hearing, j: &JumperNow, from: Whence, shot: Shot) -> [Option<Ticket>; 2] {
        let (row, name, aboard, clear) = shot.told();
        let (ship, own) = (self.more.ship, self.more.ship.own());
        let set = h.own().ship(ship).once(shot);
        let ([left, over, nose], two) = shot.from_within(ship);
        let hatch = matches!(shot, Shot::Ramp | Shot::RampStops | Shot::Slide);
        // (Its other door is heard by who is aboard alone.)
        if shot == Shot::Door && from != Whence::Within {
            return [None; 2];
        }
        [0, 1].map(|k| {
            if k == 1 && !two {
                return None;
            }
            let side = if k == 0 { 1.0 } else { -1.0 };
            let clip = h.clips().find(&ship.recording(&if two { format!("{name} {k}") } else { name.to_string() }))?;
            let source = Gen::Clip(ClipPlay { clip, at: 0.0, pitch: 1.0, looped: false });
            // (Of its two sides, each its half.)
            let half = if two { -3.0 } else { 0.0 } + set;
            let off = match from {
                Whence::Within => [if hatch { own.way_in_within.0[0] } else { 0.0 } + left * side, over, nose],
                _ if hatch => {
                    let ([x, y, z], each) = own.way_in;
                    [x + each * side, y, z]
                }
                _ => [own.sides * side, 0.0, 0.0],
            };
            let way = self.way(h, j, from, off);
            let ticket = match from {
                Whence::Outside => return Some(h.play(row, Some(way), half, source, false)),
                Whence::Within => {
                    let (less, cut) = behind(if hatch { self.more.behind } else { 0.0 }, if clear { 20_000.0 } else { THROUGH_WALLS });
                    h.with_one(row, way, (half + aboard + less, cut), source, false)
                }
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
        self.silent(h);
        self.path.clear();
        self.did = None;
        self.leaks.take().into_iter().for_each(|t| h.stop(t));
    }
    /// The same, and what of it is heard once is over at once too: a tool's, that tries another.
    pub fn ends(&mut self, h: &mut Hearing) {
        self.gone(h);
        let once = self.once.iter_mut().filter_map(Option::take).map(|o| o.ticket);
        once.chain(self.ramp.iter_mut().chain(&mut self.power).filter_map(Option::take)).for_each(|t| h.stop(t));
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
/// What brings the real leg through grass to the level of the made one (`tests/takes.rs`).
pub const BRUSHED: f32 = 1.5;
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
    // (Real where there is a recording of it, made elsewhere; none: its step, begun, has it in it.)
    let boot = |h: &mut Hearing, act: Act| match h.trod(ground, act, seed) {
        Trod::Made => Some(Gen::Take(tread(ground, act, seed, crate::RATE).heard(1.0, softened(f), 0.0))),
        Trod::Real(cut) => Some(Gen::Cut(cut.heard(1.0, softened(f), 0.0))),
        Trod::Heard => None,
    };
    let on = |act: Act| act.loud() + treads::loud(ground) + harder(f, 0.9) + by;
    let trod = |h: &mut Hearing, row: &str, act: Act| boot(h, act).map_or(Ticket(0), |g| h.play(row, at, on(act), g, false));
    let worn = |h: &mut Hearing, t: Take, db: f32, later: f32| h.play("step", at, db + by, Gen::Take(t.heard(1.0, 20_000.0, later)), false);
    let breath =
        |h: &mut Hearing, out: bool, hard: bool, long: f32, k: f32| h.play("step", None, crate::dsp::db(k) + BREATH, Gen::Breath(Breath::new((out, hard), long, seed)), false);
    // (What is worn is left out where voices are few: a step's is worth more.)
    if matches!(did, Body::Cloth | Body::Gear) && h.free() < FEW {
        return Ticket(0);
    }
    match did {
        Body::Step => trod(h, "step", Act::Heel),
        Body::Ball => trod(h, "step", if f >= STRIKE { Act::Run } else { Act::Ball }),
        Body::Push => trod(h, "step", Act::Push),
        Body::Scuff => trod(h, "step", Act::Scuff),
        Body::Skid => match boot(h, Act::Skid) {
            Some(Gen::Take(t)) => h.play("step", at, on(Act::Skid), Gen::Take(t.cut((seconds + 0.12).clamp(0.3, 1.15))), false),
            real => real.map_or(Ticket(0), |g| h.play("step", at, on(Act::Skid), g, false)),
        },
        Body::Jump => {
            worn(h, worn::cloth(seed ^ 1, crate::RATE), CLOTH + 5.0, 0.0);
            let real = boots::leapt(ground).and_then(|name| h.dealt(name, 1.0, seed)).map(Gen::Cut);
            let g = real.unwrap_or_else(|| Gen::Take(tread(ground, Act::Push, seed, crate::RATE).heard(1.0, softened(f), 0.0)));
            h.play("step", at, on(Act::Push) + 4.0, g, false)
        }
        // (What one carries comes down after one.)
        Body::Land => {
            worn(h, worn::gear(seed ^ 1, crate::RATE), GEAR + 9.0 + crate::dsp::db(f), 0.045);
            if f > 0.35 {
                worn(h, worn::cloth(seed ^ 2, crate::RATE), CLOTH + 6.6 + crate::dsp::db(f), 0.03);
            }
            trod(h, "landing", Act::Land)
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
        let made = |s| Gen::Take(worn::brush(s, crate::RATE).heard(1.0, 20_000.0, 0.02));
        let g = h.dealt(boots::BRUSHED, 1.15, seed).map_or_else(|| made(seed), |c| Gen::Cut(c.heard(BRUSHED, 20_000.0, 0.0)));
        h.play("step", at, BRUSH + crate::dsp::db(much) + harder(force.clamp(0.02, 1.0), 0.8), g, false);
    }
}
/// A whole step of a walk, where no body says what its feet do (a tool's, a measure's): the heel, the ball after it.
pub fn stride(h: &mut Hearing, ground: Ground, force: f32, at: Option<[f64; 3]>, seed: u32) {
    body(h, Body::Step, ground, force, 0.0, at, seed);
    if matches!(h.trod(ground, Act::Ball, seed), Trod::Heard) {
        return;
    }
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
/// Something done on the game's own screens (`HitKind::Press`, `Tick`, `Opens`, `Shuts`).
pub fn on_screen(h: &mut Hearing, did: HitKind, seed: u32) -> Ticket {
    h.screen("menu", Gen::Hit(Hit::new(did, seed, crate::RATE)))
}
/// The chat's note: the interface's, not the place's.
pub fn chat(h: &mut Hearing) -> Option<Ticket> {
    clip(h, "chat", "ui/notif", None, 0.0, false)
}
