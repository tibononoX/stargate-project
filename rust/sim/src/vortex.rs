//! How the wormhole opens and closes (today's `web/src/lib/vortex.ts`, to the bit but where a sine or a power is taken), in time with the gate's own
//! sounds. Opening: flecks just inside the ring, one side flares white, then the other, the whole disc white; it fades from the rim to the middle and what
//! is left of the white there bursts out, the unstable vortex; it stays out a moment, is drawn back in and dissolves into the disc's flakes; the blue
//! comes in from the rim. Closing: its glints gather in the middle, the light there bursts and its white runs out to the ring; all white, it tears, one
//! side goes, then the other. One moment in, everything else out: the disc's foam, the vortex, the light they give, whom the vortex catches.
//! No two are alike: each has its own look (`own::own_of`), drawn from the moment it began, so that everyone sees the same one.
//! Not here: the tool's sliders (their labels, ends and hints), and its moving of the moments by hand (`moveMoments`): `WHEN` and `SHUTS` are the game's.
use rules::gate::{GatePhase, GateState, IrisState};
use rules::timings::TIMINGS;

/// A list of numbers by name: itself, its names in order, its numbers in that order and back.
macro_rules! numbers {
    ($(#[$doc:meta])* $name:ident { $($field:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name {
            $(pub $field: f64),*
        }
        impl $name {
            pub const NAMES: &[&str] = &[$(stringify!($field)),*];
            pub const fn values(&self) -> [f64; $name::NAMES.len()] {
                [$(self.$field),*]
            }
            /// None where there are too few.
            pub fn from_values(of: &[f64]) -> Option<$name> {
                let mut of = of.iter().copied();
                Some($name { $($field: of.next()?),* })
            }
        }
    };
}

pub mod behind;
pub mod disc;
pub mod own;
pub mod params;
pub mod plume;
pub mod told;

pub use params::{PHASES_CLOSING, PHASES_OPENING, VORTEX_DEFAULTS, VortexParams};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Opening,
    Closing,
}
/// What the wormhole is doing, and since when (server time): opening, then open; or closing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    pub kind: Kind,
    pub at: f64,
}
/// People step through from then on, and the vortex is back in: the server's, ms from the opening.
pub const OPEN_AT: f64 = TIMINGS.open + TIMINGS.kawoosh;

/// What of a gate its wormhole's look hangs on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub phase: GatePhase,
    pub since: f64,
    pub iris: Option<IrisState>,
}
impl From<&GateState> for Seen {
    fn from(gate: &GateState) -> Seen {
        Seen { phase: gate.phase, since: gate.since, iris: gate.iris }
    }
}
/// A gate's, or none when it has no wormhole.
pub fn passage_of(gate: Option<&Seen>) -> Option<Passage> {
    let gate = gate?;
    match gate.phase {
        GatePhase::Opening => Some(Passage { kind: Kind::Opening, at: gate.since }),
        GatePhase::Open => Some(Passage { kind: Kind::Opening, at: gate.since - OPEN_AT }),
        GatePhase::Closing => Some(Passage { kind: Kind::Closing, at: gate.since }),
        _ => None,
    }
}

pub(crate) fn clamp01(v: f64) -> f64 {
    f64::min(1.0, f64::max(0.0, v))
}
/// From 0 to 1, gently at both ends.
pub(crate) fn eased(k: f64) -> f64 {
    k * k * (3.0 - 2.0 * k)
}
/// How far `ms` is from `from` to `to`, 0 to 1.
pub(crate) fn along(ms: f64, from: f64, to: f64) -> f64 {
    if to <= from { f64::from(u8::from(ms >= to)) } else { clamp01((ms - from) / (to - from)) }
}

numbers! {
    /// When each thing of an opening happens, ms from it.
    Opens { flecks, sound, flare, white, burst, full, back, flat, clear, calm }
}
numbers! {
    /// When each thing of a closing happens, ms from it.
    Shuts { pale, white, tear, torn, gone }
}
/// The gate's sound always comes when the server has it: the rest round it, none of it before the gate opens or after it has closed.
pub fn in_step(opens: &Opens, shuts: &Shuts) -> (Opens, Shuts) {
    let (o, s) = (opens.values().map(|ms| f64::max(0.0, ms - opens.sound + TIMINGS.open_sound)), shuts.values().map(|ms| f64::min(ms, TIMINGS.close)));
    (
        Opens { flecks: o[0], sound: o[1], flare: o[2], white: o[3], burst: o[4], full: o[5], back: o[6], flat: o[7], clear: o[8], calm: o[9] },
        Shuts { pale: s[0], white: s[1], tear: s[2], torn: s[3], gone: s[4] },
    )
}
/// When each thing happens, ms from the gate's opening: set by the owner along the gate's opening sound, which booms 0.55 s in, again at 1.25, and
/// swells from 2.55. The numbers the game runs by: the owner's saved ones (`web/src/defaults/horizon.ts`, `opens`) over the code's own, of which three
/// differ (burst 1610, full 2200, back 2780), then in step with the sound (which changes none).
pub const WHEN: Opens = Opens { flecks: 150.0, sound: 380.0, flare: 820.0, white: 1330.0, burst: 1760.0, full: 2520.0, back: 2730.0, flat: 3570.0, clear: 5910.0, calm: 7090.0 };
/// And from its closing (`web/src/defaults/horizon.ts`, `shuts`: the code's own).
pub const SHUTS: Shuts = Shuts { pale: 10.0, white: 2140.0, tear: 2160.0, torn: 2610.0, gone: TIMINGS.close };
