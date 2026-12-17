mod run;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::address::PlanetInfo;
use crate::glyphs::{GlyphId, glyph_by_id, ring_angle};
use crate::timings::Timings;
use run::Run;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GatePhase {
    Idle,
    /// Outbound: it waits for the next glyph. Inbound: another dials it, its chevrons are that one's.
    Dialing,
    /// A glyph takes: it lights at `lit_at`.
    Encoding,
    /// The ring rolls to the point of origin.
    Locking,
    Sealing,
    /// Refused: the red button clears it once `until` is past.
    Failed,
    Locked,
    /// Its vortex bursts out and in: nobody goes through yet.
    Opening,
    Open,
    Closing,
    Failing,
    Resetting,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Outbound,
    Inbound,
}

/// Evenly from one angle to the other, degrees; ms.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RingMotion {
    pub from: f64,
    pub to: f64,
    pub started_at: f64,
    pub duration_ms: f64,
}
/// Closed from the moment it begins to close.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IrisState {
    pub closed: bool,
    pub moving_until: Option<f64>,
}

/// Moments are the server's, ms.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GateState {
    pub planet_id: u32,
    pub phase: GatePhase,
    pub direction: Option<Direction>,
    pub since: f64,
    pub until: Option<f64>,
    pub timeout_at: Option<f64>,
    /// Up to seven, the last the point of origin.
    pub dialed: Vec<GlyphId>,
    /// Those lit, but the top one.
    pub chevrons: usize,
    pub lit_at: Option<f64>,
    /// Outbound: where it leads, once known. Inbound: who dials.
    pub peer: Option<u32>,
    pub ring: RingMotion,
    pub iris: Option<IrisState>,
    /// What is to be dialled by itself, whether it is, when its next glyph is, whether it was told to stop.
    pub queued: Vec<GlyphId>,
    pub auto: bool,
    pub auto_at: Option<f64>,
    pub aborting: bool,
}

/// Those that are not here are idle and at rest.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GateWorld {
    pub gates: BTreeMap<u32, GateState>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CueName {
    EarthChev,
    EarthLock,
    EarthLockFail,
    DhdInput,
    DhdChev,
    DhdLock,
    DhdOpen,
    GateOpen,
    GateClose,
    DialFail,
    ChevEnd,
    IrisOpen,
    IrisClose,
    IrisHit,
    TravelWormhole,
    Death,
    StartAutoDial,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Audience {
    Planet,
    /// Him alone who did it.
    Actor,
}
/// A sound to be heard at a planet at a moment; `n`: the chevron's.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cue {
    pub planet_id: u32,
    pub name: CueName,
    pub at: f64,
    pub n: Option<usize>,
    pub audience: Audience,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum GateEvent {
    /// Dialled at once, or queued where the gate dials by itself (Earth's way).
    PressGlyph {
        planet_id: u32,
        glyph: GlyphId,
    },
    QueueGlyphs {
        planet_id: u32,
        glyphs: Vec<GlyphId>,
    },
    /// The red button; `can_close_inbound`: he came through this wormhole.
    PressActivate {
        planet_id: u32,
        #[serde(default)]
        can_close_inbound: bool,
    },
    ToggleIris {
        planet_id: u32,
    },
    /// `behind`: by its back, which kills; `vortex`: caught as it opens, which kills too.
    EnterWormhole {
        planet_id: u32,
        #[serde(default)]
        behind: bool,
        #[serde(default)]
        vortex: bool,
    },
    Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IgnoreReason {
    UnknownPlanet,
    UnknownGlyph,
    NotOnDhd,
    RepeatedGlyph,
    Busy,
    NothingDialed,
    Inbound,
    NoIris,
    IrisMoving,
    NoWormhole,
    NotEarth,
    QueueFull,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Outcome {
    Done,
    Ignored {
        reason: IgnoreReason,
    },
    Travel {
        from: u32,
        to: u32,
    },
    /// The iris there is shut: he stays.
    IrisHit {
        from: u32,
        to: u32,
    },
    /// He dies, and stays.
    WrongWay,
}

/// The hidden world at a whole address dialled from a planet: one of `planets`.
pub type FindHidden<'a> = &'a dyn Fn(&str, u32) -> Option<u32>;

#[derive(Clone, Copy)]
pub struct StepContext<'a> {
    pub now: f64,
    pub planets: &'a BTreeMap<u32, PlanetInfo>,
    pub timings: &'a Timings,
    pub find_hidden: Option<FindHidden<'a>>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StepResult {
    pub world: GateWorld,
    pub cues: Vec<Cue>,
    /// In their order.
    pub changed: Vec<u32>,
    pub outcome: Outcome,
}

/// Degrees.
pub fn ring_angle_at(ring: &RingMotion, now: f64) -> f64 {
    if ring.duration_ms <= 0.0 || now >= ring.started_at + ring.duration_ms {
        return ring.to;
    }
    if now <= ring.started_at {
        return ring.from;
    }
    ring.from + ((ring.to - ring.from) * (now - ring.started_at)) / ring.duration_ms
}

/// None: no such planet.
pub fn gate_of(world: &GateWorld, planet_id: u32, planets: &BTreeMap<u32, PlanetInfo>) -> Option<GateState> {
    let planet = planets.get(&planet_id)?;
    Some(world.gates.get(&planet_id).cloned().unwrap_or_else(|| resting_gate(planet)))
}
/// The soonest `step` has anything to do by itself, ms.
pub fn next_wake_at(world: &GateWorld) -> Option<f64> {
    world.gates.values().filter_map(earliest_deadline).map(|d| d.0).min_by(f64::total_cmp)
}

fn home_angle(planet: &PlanetInfo) -> f64 {
    glyph_by_id(planet.poo).map_or(0.0, ring_angle)
}
pub fn resting_gate(planet: &PlanetInfo) -> GateState {
    let home = home_angle(planet);
    GateState {
        planet_id: planet.id,
        phase: GatePhase::Idle,
        direction: None,
        since: 0.0,
        until: None,
        timeout_at: None,
        dialed: Vec::new(),
        chevrons: 0,
        lit_at: None,
        peer: None,
        ring: RingMotion { from: home, to: home, started_at: 0.0, duration_ms: 0.0 },
        iris: planet.has_iris.then_some(IrisState { closed: false, moving_until: None }),
        queued: Vec::new(),
        auto: false,
        auto_at: None,
        aborting: false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Deadline {
    Lit,
    Until,
    Auto,
    Timeout,
    Iris,
}
/// Of two at once, the first as they are named.
fn earliest_deadline(gate: &GateState) -> Option<(f64, Deadline)> {
    let all = [
        (gate.lit_at, Deadline::Lit),
        (gate.until, Deadline::Until),
        (gate.auto_at, Deadline::Auto),
        (gate.timeout_at, Deadline::Timeout),
        (gate.iris.and_then(|i| i.moving_until), Deadline::Iris),
    ];
    all.into_iter().filter_map(|(at, kind)| Some((at?, kind))).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// What is due by now is played, then the event, then what that makes due.
pub fn step(world: &GateWorld, event: &GateEvent, ctx: &StepContext) -> StepResult {
    let mut run = Run::new(world, ctx);
    run.advance();
    let outcome = run.apply(event);
    run.advance();
    run.result(outcome)
}

fn is_at_rest(gate: &GateState, planet: &PlanetInfo, now: f64) -> bool {
    let shut = gate.iris.is_some_and(|i| i.closed || i.moving_until.is_some());
    let auto = !gate.queued.is_empty() || gate.auto || gate.auto_at.is_some() || gate.aborting;
    let timed = gate.timeout_at.is_some() || gate.until.is_some();
    let home = gate.ring.to == home_angle(planet) && now >= gate.ring.started_at + gate.ring.duration_ms;
    gate.phase == GatePhase::Idle && !timed && !shut && !auto && home
}
