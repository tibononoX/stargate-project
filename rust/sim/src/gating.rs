//! What a gate's state shows now and how its parts move to it (today's `web/src/features/gate/useGateMoves.ts`, with `lib/gateGeometry.ts`,
//! `lib/gateMotion.ts` and `features/gate/useWormhole.ts` under it), and what Play in 3D hands its drawing of it each frame (the `GateNow` of
//! `tuner/camera/CameraTrial.tsx`). Today's are React's hooks; here one plain thing (`Gating`) stepped by the clock, once a frame: the same state at
//! the same moments gives the same result, to the bit (`tests/gating.rs`).
//! Two clocks, as today's: the server's (the gate's own moments), and the frame's (the parts' motion; today's `performance.now()`), both ms.
//! Not here: a gate shown by hand (the tools' `Shown`); the iris's light told to the event horizon's glow (`irisOver`); what touched the event
//! horizon (`ripples`: they need whoever crosses it).
pub mod motion;

use forms::dhd::look::Look as Lit;
use forms::dhd::told::{Look, Spot};
use rules::address::DialMode;
use rules::gate::{Direction, GatePhase, GateState, RingMotion, ring_angle_at};
use rules::timings::Timings;

use crate::horizon::{HORIZON_DEFAULTS, HorizonParams};
use crate::vortex::behind::{Vortex, clear_of};
use crate::vortex::{Kind, Passage, SHUTS, Seen, VORTEX_DEFAULTS, VortexParams, WHEN, passage_of};
pub use motion::{Motion, Pose, Shown};

/// The top chevron: pulled in (the glyph being locked, or the final lock); lit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lock {
    pub locking: bool,
    pub lit: bool,
}
/// The top chevron at server time `now` (today's `lockChevron`); `mode`: how this gate dials.
pub fn lock_chevron(gate: Option<&GateState>, mode: DialMode, now: f64, t: &Timings) -> Lock {
    let Some(gate) = gate else { return Lock::default() };
    let elapsed = now - gate.since;
    let earth = mode == DialMode::Earth && gate.direction == Some(Direction::Outbound);
    match gate.phase {
        GatePhase::Encoding if earth => {
            // Roll, then the chevron engages, lights, releases.
            let (after, e) = (elapsed - gate.ring.duration_ms, t.earth_encode);
            let release = e.lit_after_roll + 250.0;
            Lock { locking: after >= e.engage_after_roll && after < release, lit: after >= e.engage_after_roll + 300.0 && after < e.done_after_roll }
        }
        // Earth: pulled in for a second, lit after 400 ms. A DHD's: lit when the lock sound plays.
        GatePhase::Sealing if earth => Lock { locking: elapsed < t.earth_lock_fail, lit: elapsed >= t.earth_lock_there },
        GatePhase::Sealing => Lock { locking: false, lit: elapsed >= t.dhd_lock },
        GatePhase::Failed if earth => Lock { locking: true, lit: false },
        phase => Lock { locking: false, lit: matches!(phase, GatePhase::Locked | GatePhase::Opening | GatePhase::Open | GatePhase::Closing) },
    }
}
/// Whether a timed step of it is running (today's `animating`).
pub fn animating(gate: Option<&GateState>, now: f64) -> bool {
    gate.is_some_and(|g| g.until.is_some_and(|until| now < until) || now < g.ring.started_at + g.ring.duration_ms)
}

/// The ring's way: to this angle, degrees, in so long, ms.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RingWay {
    pub angle: f64,
    pub duration_ms: f64,
}
/// The ring's turns as they are shown (today's `useRingTransition`): a new roll starts from where the ring is now and lasts what is left of it, so
/// that who arrives mid-roll sees it finish on time. First where it is, at once; the frame after, on to its end in what was left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RingTurn {
    way: Option<RingWay>,
    last: Option<RingMotion>,
    soon: Option<RingWay>,
}
impl RingTurn {
    /// The frame at server time `now`. (Today's tells a roll from the one before by which thing it is; here by its numbers.)
    pub fn step(&mut self, gate: Option<&GateState>, now: f64) -> RingWay {
        let was = self.way.unwrap_or_else(|| gate.map_or(RingWay::default(), |g| RingWay { angle: ring_angle_at(&g.ring, now), duration_ms: 0.0 }));
        let way = match gate.map(|g| g.ring).filter(|ring| self.last != Some(*ring)) {
            Some(ring) => {
                self.last = Some(ring);
                let remaining = ring.started_at + ring.duration_ms - now;
                self.soon = (remaining > 0.0).then_some(RingWay { angle: ring.to, duration_ms: remaining });
                if remaining <= 0.0 { RingWay { angle: ring.to, duration_ms: 0.0 } } else { RingWay { angle: ring_angle_at(&ring, now), duration_ms: 0.0 } }
            }
            None => self.soon.take().unwrap_or(was),
        };
        self.way = Some(way);
        way
    }
}

/// What the gate's wormhole is doing (today's `Wormhole`): `disc`, its flat disc shows under the event horizon; `ready`, people may step through;
/// `vortex`, the opening whose vortex the scene shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wormhole {
    pub passage: Passage,
    pub disc: bool,
    pub ready: bool,
    pub vortex: Option<Vortex>,
}
/// That of a gate at server time `now` (today's `useWormhole`, the server's gate, with WebGL2); `seen`: what was seen of its opening so far, kept
/// from one frame to the next.
pub fn wormhole_of(gate: Option<&GateState>, seen: &mut Option<Vortex>, now: f64) -> Option<Wormhole> {
    let of = gate.map(Seen::from);
    *seen = clear_of(seen.as_ref(), of.as_ref());
    let passage = passage_of(of.as_ref())?;
    let (ms, opening) = (now - passage.at, passage.kind == Kind::Opening);
    if !opening && ms >= SHUTS.gone {
        return None;
    }
    // (The disc comes once the foam hides it, and is gone before it tears.)
    let disc = if opening { ms >= WHEN.white } else { ms < SHUTS.white };
    Some(Wormhole { passage, disc, ready: opening && gate.is_some_and(|g| g.phase == GatePhase::Open), vortex: *seen })
}

/// What the gate shows (today's `GateMoves`): the ring's way; lit chevrons (of eight, the top one apart), the top one lit, pulled in; its wormhole;
/// its iris shut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moves {
    pub ring: RingWay,
    pub lit: usize,
    pub lock_lit: bool,
    pub locking: bool,
    pub wormhole: Option<Wormhole>,
    pub iris_closed: bool,
}

/// A gate as it is shown, from frame to frame: its ring's turn, its parts on their way, what was seen of its opening.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gating {
    turn: RingTurn,
    motion: Option<Motion>,
    vortex: Option<Vortex>,
}
impl Gating {
    /// A frame: what the gate shows at the server's `server_now` (today's `useGateMoves`, the top chevron read each frame where today's reads it
    /// every 50 ms), its parts sent on their way at the frame's `now` (today's `useGateMotion`). None: no gate yet.
    pub fn step(&mut self, gate: Option<&GateState>, mode: DialMode, t: &Timings, server_now: f64, now: f64) -> Moves {
        let ring = self.turn.step(gate, server_now);
        let lock = lock_chevron(gate, mode, server_now, t);
        let wormhole = wormhole_of(gate, &mut self.vortex, server_now);
        let iris_closed = gate.and_then(|g| g.iris).is_some_and(|i| i.closed);
        let moves = Moves { ring, lit: gate.map_or(0, |g| g.chevrons), lock_lit: lock.lit, locking: lock.locking, wormhole, iris_closed };
        let shown = Shown { angle: ring.angle, duration_ms: ring.duration_ms, locking: lock.locking, lock_lit: lock.lit, iris_closed };
        self.motion.get_or_insert_with(|| Motion::new(&shown)).set(&shown, now);
        moves
    }
    /// Where its parts are at the frame's `now` (today's `motionAt`); at rest before its first frame.
    pub fn pose(&self, now: f64) -> Pose {
        self.motion.map_or(Pose::default(), |m| m.at(now))
    }
}

/// What the gate does now, as its drawing is told (today's `GateNow`). Each from: `ring`, `lock_top`, `lock_bottom`, the parts' motion at the
/// frame's moment; `lit`, the state's chevrons; `lock_lit`, the top chevron by the state's phase and the server's clock; `passage`, `vortex`, the
/// state's phase, its moment and its iris (`vortex::passage_of`, `clear_of`); `dhd`, what its DHD shows of the state and the address picked
/// (`look_of`), with the key the hand holds down; `ms`, the server's clock; `horizon`, `look`, the game's settings; `exposure`, 1.
/// Not here: `ripples` (who crossed it), `footing` and `sea` (today's leaves them out: the gate in its ground, not under the sea).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateNow<'a> {
    pub ring: f64,
    pub lock_top: f64,
    pub lock_bottom: f64,
    pub lit: usize,
    pub lock_lit: bool,
    pub passage: Option<Passage>,
    pub vortex: Option<Vortex>,
    pub dhd: Look<'a>,
    pub ms: f64,
    pub horizon: HorizonParams,
    pub look: VortexParams,
    pub exposure: f64,
}
/// A frame's: of what the gate shows, where its parts are, what its DHD shows (`forms::dhd::look::look_of`), the part of it held down, at the
/// server's `server_now`.
pub fn gate_now<'a>(moves: &Moves, pose: &Pose, lit: &'a Lit, down: Option<Spot>, server_now: f64) -> GateNow<'a> {
    GateNow {
        ring: pose.ring,
        lock_top: pose.lock_top,
        lock_bottom: pose.lock_bottom,
        lit: moves.lit,
        lock_lit: moves.lock_lit,
        passage: moves.wormhole.map(|w| w.passage),
        vortex: moves.wormhole.and_then(|w| w.vortex),
        dhd: Look { keys: &lit.keys, dome: lit.dome, dome_next: lit.dome_next, down, over: None },
        ms: server_now,
        horizon: HORIZON_DEFAULTS,
        look: VORTEX_DEFAULTS,
        exposure: 1.0,
    }
}
