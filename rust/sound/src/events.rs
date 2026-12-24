//! What the game says, onto the table: the gate's cues to today's clips (`web/src/lib/sounds.ts`), its loops (the wormhole, the SGC's alarms)
//! and its ring's roll, the jumper's engine and ramp, the body's steps, breath and clothes on their ground, the screens' keys and beeps.
use rules::gate::CueName;

use crate::foley::{Engine, Ground, Hit, HitKind};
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
/// A gate cue heard: from the gate, the DHD, the body (the way through), or the interface.
pub fn cue(h: &mut Hearing, name: CueName, n: Option<usize>, pick: u32, gate: [f64; 3], dhd: [f64; 3]) -> Option<Ticket> {
    let (row, path, from) = of_cue(name, n, pick);
    let at = match from {
        From::Gate => Some(gate),
        From::Dhd => Some(dhd),
        From::Body | From::Screen => None,
    };
    clip(h, row, path, at, 0.0, false)
}
/// The SGC's alarms: while it dials out, and while a gate dials in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alarm {
    Dialling,
    Offworld,
}
/// A gate's lasting sounds: its wormhole's hum, the alarm, the ring's roll; kept as the gate says.
#[derive(Clone, Copy, Debug, Default)]
pub struct GateLoops {
    wormhole: Option<Ticket>,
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
            (true, None) => self.wormhole = clip(h, "wormhole", "stargate/wormholeLoop", Some(g.at), 0.0, true),
            (false, Some(t)) => {
                h.stop(t);
                self.wormhole = None;
            }
            _ => {}
        }
        if let Some(t) = self.wormhole {
            h.louder(t, if g.iris { IRIS_HUSH } else { 0.0 });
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
        for t in [self.wormhole.take(), self.alarm.take().map(|a| a.1), self.ring.take().map(|r| r.1)].into_iter().flatten() {
            h.stop(t);
        }
    }
}
/// The jumper: its engine from outside (or its cabin's hum from inside), by how hard it strains and how hard the air presses on it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Jumper {
    engine: Option<Ticket>,
    cabin: Option<Ticket>,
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
impl Jumper {
    pub fn set(&mut self, h: &mut Hearing, j: &JumperNow, seed: u32) {
        let (at, d) = (j.at, Drive { a: j.strain, b: j.press, c: j.up });
        // (Stopped, till it has wound down; the air over it falling is heard still.)
        let heard = j.up > 0.0 || j.press > 0.01;
        let want = (heard && !j.aboard, heard && j.aboard);
        for (on, slot, row) in [(want.0, &mut self.engine, "engine"), (want.1, &mut self.cabin, "cabin")] {
            match (on, *slot) {
                (true, None) => {
                    let place = if row == "engine" { Some(at) } else { None };
                    *slot = Some(h.play(row, place, 0.0, Gen::Engine(Engine::new(seed, crate::RATE).wound(j.up)), true));
                }
                (false, Some(t)) => {
                    h.stop(t);
                    *slot = None;
                }
                _ => {}
            }
            if let Some(t) = *slot {
                if row == "engine" {
                    h.moved(t, at);
                }
                h.drive(t, d);
            }
        }
    }
    /// Its mode changed, felt through its hull from its cabin: a low note, Hz, of its own for each.
    pub fn mode(&self, h: &mut Hearing, hz: f32, seed: u32) -> Ticket {
        h.play("mode", None, 0.0, Gen::Hit(Hit::new(HitKind::Shift(hz), seed, crate::RATE)), false)
    }
    /// Its ramp or hatch met its stop.
    pub fn ramp(&self, h: &mut Hearing, at: [f64; 3], seed: u32) -> Ticket {
        h.play("ramp", Some(at), 0.0, Gen::Hit(Hit::new(HitKind::Clunk, seed, crate::RATE)), false)
    }
}
/// What the body did, as the sim says (`sim::person::body::Cue`), for sound's own use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Step,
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
/// One's own body or another's (`at`: none for one's own), on its ground; `force` 0 to 1, `seconds` a breath's length.
pub fn body(h: &mut Hearing, did: Body, ground: Ground, force: f32, seconds: f32, at: Option<[f64; 3]>, seed: u32) -> Ticket {
    let f = force.clamp(0.0, 1.0);
    let (row, kind, db) = match did {
        Body::Step | Body::Push => ("step", HitKind::Step(ground, f), 0.0),
        Body::Scuff | Body::Skid => ("step", HitKind::Scuff(ground), -3.0),
        Body::Jump => ("step", HitKind::Step(ground, (f + 0.3).min(1.0)), 0.0),
        Body::Land => ("landing", HitKind::Land(ground, f), 0.0),
        Body::Cloth => ("step", HitKind::Cloth, -8.0),
        Body::Gear => ("step", HitKind::Gear, -6.0),
        Body::Inhale => ("step", HitKind::Breath(false, seconds.max(0.3)), -12.0),
        Body::Exhale => ("step", HitKind::Breath(true, seconds.max(0.3)), -12.0),
        Body::Effort => ("step", HitKind::Breath(true, seconds.max(0.4)), -4.0),
    };
    h.play(row, at, db, Gen::Hit(Hit::new(kind, seed, crate::RATE)), false)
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
