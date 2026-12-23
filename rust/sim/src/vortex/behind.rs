//! What goes with the vortex: the event horizon bent out of its plane, its whirlpool, the deep water behind it, its see-through back, the light it
//! gives, and whether the iris is out of its way.
use base::sums::{exp, power, sin};
use rules::gate::GatePhase;
use std::f64::consts::PI;

use super::own::{BUBBLES, Shape, own_of};
use super::plume::{base_at, reach_at, width_at};
use super::{Kind, SHUTS, Seen, VORTEX_DEFAULTS, VortexParams, WHEN, along, eased, passage_of};

/// How far the event horizon is bent out of its plane in 3D: m at the rim of the vortex's base (less than 0: inward), drawn out as that comes out, let
/// go as it goes back in, then swinging; the base's radius, of the disc's (`disc`, m); how it curves from the ring, which holds it.
pub fn bend_at(ms: f64, shape: &Shape, disc: f64, p: &VortexParams) -> [f64; 3] {
    let base = f64::min(0.85, (if p.bend > 0.0 { shape.neck } else { 0.0 }) / disc);
    let reach = reach_at(ms, shape.length);
    // (Out of its whirlpool, it swings outward first.)
    let whirls = p.spiral > 0.0;
    let after = f64::max(0.0, (ms - WHEN.flat) / 1000.0 - if whirls { p.spiral_lasts } else { 0.0 });
    let swings = if ms > WHEN.flat && ms < WHEN.calm {
        (if whirls { 0.3 } else { -0.3 }) * p.bend_spring * sin(7.4 * after) * exp(-2.1 * after) * (1.0 - along(ms, WHEN.clear - 400.0, WHEN.clear))
    } else {
        0.0
    };
    [p.bend * (1.1 * (1.0 - exp(-0.32 * reach)) + swings), base, p.bend_curve]
}

/// How far out its whirlpool goes at 1, m; how long before Back in it starts, ms.
const WHIRL: f64 = 5.2;
const WHIRL_EARLY: f64 = 60.0;
/// The whirlpool, as in the movie (3D only): carried on by what is sucked back in, the event horizon goes out through the back of the gate, a twisted
/// funnel, and is drawn in again. How far out its tip is, m; how much of it there is, 0 to 1; its clock, s.
pub fn whirl_at(ms: f64, p: &VortexParams) -> [f64; 3] {
    let from = WHEN.flat - WHIRL_EARLY;
    let k = along(ms, from, WHEN.flat + 1000.0 * p.spiral_lasts);
    if k <= 0.0 || k >= 1.0 || p.spiral <= 0.0 {
        return [0.0, 0.0, 0.0];
    }
    // (Out fast, then slowly back.)
    let much = power(sin(PI * power(k, 0.62)), 1.4);
    [WHIRL * p.spiral * much, much, (ms - from) / 1000.0]
}

/// The deep water's own moments: each so many seconds after one of the opening's, and moved along with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deep {
    /// The white starts to tear, the deep water under it: after White.
    Shows,
    /// No white left over it: after All out.
    Bare,
    /// It starts to turn into the open surface: after Back in.
    Calms,
    /// It is the open surface: after Back in.
    Calm,
}
pub fn deep_at(key: Deep, p: &VortexParams) -> f64 {
    match key {
        Deep::Shows => WHEN.white + 1000.0 * p.deep_shows,
        Deep::Bare => WHEN.full + 1000.0 * p.deep_bare,
        Deep::Calms => WHEN.flat + 1000.0 * p.deep_calms,
        Deep::Calm => WHEN.flat + 1000.0 * p.deep_calm,
    }
}

/// The last of it, or of its bubbles under the sea, ms from the opening.
pub fn last_of(sea: bool) -> f64 {
    WHEN.flat + if sea { BUBBLES } else { 0.0 }
}
/// How much of its see-through back it has (3D only; never while it is deep water): none as it opens, coming as that calms down, once the vortex is
/// gone; gone again as it turns white, closing.
pub fn clear_at(kind: Kind, ms: f64, p: &VortexParams, sea: bool) -> f64 {
    if kind == Kind::Closing {
        return 1.0 - eased(along(ms, SHUTS.pale, SHUTS.white));
    }
    let from = f64::max(deep_at(Deep::Calms, p), last_of(sea));
    eased(along(ms, from, f64::max(from + 400.0, deep_at(Deep::Calm, p))))
}

/// The disc behind it. `water`: how much it is deep water then, 0 to 1: from the moment the disc is all white, under that white, until it calms down
/// once the vortex is back in; `base`: the radius of the vortex's base, of the disc's; `clock`, s; `over`: how far the white over it has broken up, from
/// the ring to the middle, and how white its middle is again as the vortex goes back in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Behind {
    pub water: f64,
    pub base: f64,
    pub clock: f64,
    pub over: [f64; 2],
}
pub fn behind_at(ms: f64, shape: &Shape, disc: f64, p: &VortexParams) -> Behind {
    let (white, back, flat) = (WHEN.white, WHEN.back, WHEN.flat);
    let (shows, bare, calms, calm) = (deep_at(Deep::Shows, p), deep_at(Deep::Bare, p), deep_at(Deep::Calms, p), deep_at(Deep::Calm, p));
    let level = if ms < white { 0.0 } else { 1.0 - eased(along(ms, calms, f64::max(calms + 50.0, calm))) };
    Behind {
        water: p.behind_water * level,
        base: if level > 0.0 { base_at(shape, width_at(ms, &shape.widths()), reach_at(ms, shape.length), disc).r / disc } else { 0.0 },
        clock: f64::max(0.0, ms - white) / 1000.0,
        over: [power(along(ms, shows, f64::max(shows + 50.0, bare)), 0.4 * p.breaks), 0.8 * f64::min(1.0, p.agitation) * eased(power(along(ms, back + 100.0, flat), p.fills))],
    }
}

/// The opening a scene shows the vortex of: when it began (server time), and whether the gate is clear (no iris in its way).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vortex {
    pub at: f64,
    pub clear: bool,
}
/// The kawoosh's light, against the event horizon's at its brightest.
const PLUME_POWER: f64 = 0.8;
/// The kawoosh as a lamp: how far out its middle is (m), how big, how bright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub z: f64,
    pub r: f64,
    pub power: f64,
}
/// That of `ms` after it began to open: none where there is no light.
pub fn plume_lamp(vortex: Option<&Vortex>, ms: f64) -> Option<Lamp> {
    let vortex = vortex.filter(|v| v.clear)?;
    let shape = own_of(vortex.at, &VORTEX_DEFAULTS).shape;
    let out = reach_at(ms, shape.length);
    if out <= 0.05 {
        return None;
    }
    let grown = f64::min(1.0, out / shape.length);
    Some(Lamp { z: 0.62 * out, r: shape.head * width_at(ms, &shape.widths()), power: PLUME_POWER * grown * (2.0 - grown) })
}

/// Whether the iris is out of the vortex's way, from what was seen of this opening so far: shut or moving at any moment of it, nothing comes through
/// (nor does it spring out of an iris that opens while it is out on the other side).
pub fn clear_of(was: Option<&Vortex>, gate: Option<&Seen>) -> Option<Vortex> {
    let (gate, passage) = (gate?, passage_of(gate).filter(|p| p.kind == Kind::Opening)?);
    let same = was.filter(|w| w.at == passage.at);
    let clear = same.is_none_or(|w| w.clear) && (gate.phase != GatePhase::Opening || gate.iris.is_none_or(|i| !i.closed && i.moving_until.is_none()));
    Some(Vortex { at: passage.at, clear })
}
