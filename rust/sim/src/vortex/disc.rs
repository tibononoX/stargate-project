//! The disc as the wormhole opens and closes: its foam, its froth, its light, what stirs and draws it, how it turns white.
use base::sums::{log, mix, power, round, sin};
use std::f64::consts::PI;

use super::plume::{Widths, reach_at, width_at};
use super::{Kind, SHUTS, VORTEX_DEFAULTS, VortexParams, WHEN, along, clamp01, eased};

/// The disc's foam at a moment, as its shader takes it. `mask`: where there is any, at `r` from its middle and `side` of it: where
/// x + y·r + z·side + noise·w is over 0; `white`: which of it is white, the same way (x + y·r + noise·z); `azure`, the blue of the light round it.
/// `surface`: whether the event horizon itself shows under it, its own glow swollen by `swell`; `froth`, how deep it is in its own, in the middle and at
/// the rim, and how far out the middle's reaches; `loose`, 0 to 1, how far it is from the all white it starts as. `light`: what the disc gives off,
/// against the calm surface's 1; `pale`: how white that light is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiscLook {
    pub mask: [f64; 4],
    pub white: [f64; 2],
    pub azure: f64,
    pub surface: bool,
    pub swell: f64,
    pub froth: [f64; 3],
    pub loose: f64,
    pub foam: bool,
    pub light: f64,
    pub pale: f64,
}

pub(crate) const WHOLE: f64 = 4.0;
pub const CALM: DiscLook =
    DiscLook { mask: [WHOLE, 0.0, 0.0, 0.0], white: [-WHOLE, 0.0], azure: 0.0, surface: true, swell: 0.0, froth: [0.0; 3], loose: 0.0, foam: false, light: 1.0, pale: 0.0 };
/// The light at its whitest, against the calm surface's.
const BRIGHTEST: f64 = 1.45;
/// The light's colour changes in a few steps.
fn stepped(k: f64) -> f64 {
    round(4.0 * k) / 4.0
}
/// How far from the disc's middle the hole may be that fills last, or tears first, in its radius.
pub(crate) const OFF: f64 = 0.18;
/// The mask's first number from nothing (0) to the whole disc (1), the rim first; under 0, its flecks go too.
fn filled(k: f64, ragged: f64, lag: f64) -> f64 {
    -(1.0 + OFF + lag + 0.7 * ragged) + k * (1.0 + OFF + lag + 1.7 * ragged + lag * OFF + 0.05)
}
const FLECKS: f64 = 0.75;

/// How far its flecks have come as it forms, from the ring (0) to the middle (1), as the white does after them.
pub fn flecks_at(ms: f64, p: &VortexParams) -> f64 {
    power(along(ms, WHEN.flecks, mix(WHEN.flecks, WHEN.flare, p.gather)), p.gather_rush)
}

pub fn disc_at(kind: Kind, ms: f64, form: &VortexParams) -> DiscLook {
    if kind == Kind::Closing {
        return closing(ms, form);
    }
    let w = WHEN;
    if ms >= w.calm {
        return CALM;
    }
    // (A bluer white lights the land bluer.)
    let whitish = mix(0.4, 1.0, form.white);
    if ms < w.white {
        // Its flecks close in first (`flecks_at`); then the sides flare.
        let k = 0.3 + 0.7 * power(along(ms, w.flare, w.white), form.rush);
        // (Torn at first, smoother as it closes on the middle.)
        let mask = if ms <= w.flecks {
            [-WHOLE, 0.0, 0.0, 0.0]
        } else {
            [filled(k, form.torn, form.lead) - FLECKS * (1.0 - k) + form.soft_edge * k, 1.0, form.lead, form.torn * (1.0 - 0.6 * k)]
        };
        return DiscLook { mask, white: [WHOLE, 0.0], surface: false, foam: true, light: BRIGHTEST * eased(along(ms, w.flare - 150.0, w.white)), pale: whitish, ..CALM };
    }
    // From then on it is the surface itself, deep in its own froth. All white, it fades from the rim to the middle, through flakes to its blue, and the
    // white left there is what comes out. As the vortex sinks back into it, whiter again in the middle; then the flakes thin out into the middle and are
    // its glints; its own glow settles last.
    let fades = along(ms, mix(w.white - 20.0, w.burst + 220.0, form.whole), w.burst + 220.0);
    let out = along(ms, w.burst + 60.0, w.full + 50.0);
    let sinks = eased(power(along(ms, w.back, w.flat), form.fills));
    let settles = along(ms, w.flat - 80.0, w.clear);
    let gone = along(ms, w.flat, w.clear);
    // (All white at first, whatever is set.)
    let loose = eased(out);
    let white = mix(1.0, form.agitation, sinks);
    DiscLook {
        loose,
        froth: [
            white * mix(1.3, 1.02, sinks) * (1.0 - power(settles, form.settle)),
            white
                * mix(mix(mix(1.04, form.white_left, power(fades, form.breaks)), form.behind, loose), form.to_rim, sinks)
                * (1.0 - eased(clamp01(1.5 * power(settles, form.settle / 1.5)))),
            mix(0.75, 0.2, eased(fades)) * (1.0 - out),
        ],
        swell: form.afterglow * (1.0 - eased(along(ms, w.flat + 250.0, w.calm))),
        light: mix(mix(BRIGHTEST, 0.9 * BRIGHTEST, along(ms, w.full, w.flat)), 1.0, eased(gone)),
        pale: whitish * (1.0 - stepped(gone)),
        ..CALM
    }
}
fn closing(ms: f64, form: &VortexParams) -> DiscLook {
    let w = SHUTS;
    if ms >= w.gone {
        return DiscLook { mask: [-WHOLE, 0.0, 0.0, 0.0], surface: false, light: 0.0, ..CALM };
    }
    let spread = along(ms, w.pale, w.white);
    let torn = power(along(ms, w.tear, w.torn), form.shut_tear);
    let (ragged, lag) = (form.shut_torn, form.shut_lead);
    let white = spread >= 1.0;
    let lit = 0.4 * eased(clamp01(spread / form.shut_holds)) + 0.6 * eased(clamp01((spread - 0.8 * form.shut_holds) / (1.0 - 0.8 * form.shut_holds)));
    DiscLook {
        // (An edge softer than it was made for starts as whole.)
        mask: if torn > 0.0 {
            [filled(1.0 - torn, ragged, lag) + (form.shut_edge - VORTEX_DEFAULTS.shut_edge) * (1.0 - torn) - FLECKS * form.shut_reach * along(ms, w.torn, w.gone), 1.0, lag, ragged]
        } else {
            [WHOLE, 0.0, 0.0, 0.0]
        },
        white: [WHOLE, 0.0],
        azure: 1.0,
        surface: !white,
        // (The light gathers in its middle, then bursts out: `whiten_at`.)
        swell: form.shut_light * f64::min(1.0, lit),
        foam: white,
        light: if torn > 0.0 { BRIGHTEST * (1.0 - eased(torn)) } else { mix(1.0, BRIGHTEST, lit) },
        pale: mix(0.4, 1.0, form.shut_white) * if torn > 0.0 { 1.0 } else { stepped(lit) },
        ..CALM
    }
}

/// The wave the vortex sends over the surface as it sinks back in: how far its front has run, in the disc's radius (past the rim, what comes back from
/// it), and how high it is, 0 to 1.
pub fn swell_at(ms: f64, p: &VortexParams) -> [f64; 2] {
    let t = (ms - (WHEN.flat - 260.0 + p.wave_start)) / 1000.0;
    let k = t / p.wave_lasts;
    // (At speed 1, to the ring and back in 3 s or so.)
    if !(k > 0.0 && k < 1.0) { [0.0, 0.0] } else { [2.4 * p.wave_speed * power(t / 3.8, 0.9), eased(clamp01(t / 0.23)) * power(1.0 - k, 1.2)] }
}

/// How the disc's fabric is drawn to its middle (the vortex is stretched out of it, a cloth held by the ring): how far, in the disc's radius, at the
/// middle; and how fast that falls towards the ring, a power. With the vortex's way out (so `length` long), on as it stands there, let go as it is
/// sucked back in, and a little past where it was.
pub fn pull_at(ms: f64, length: f64, fabric: f64) -> [f64; 2] {
    let falls = mix(2.5, 1.0, fabric);
    if ms >= WHEN.clear {
        return [0.0, falls];
    }
    let most = (0.94 / falls) * eased(clamp01(fabric / 0.35));
    let back = along(ms, WHEN.back, WHEN.flat);
    let after = along(ms, WHEN.flat, WHEN.clear);
    if after > 0.0 {
        return [-0.16 * most * sin(PI * after) * (1.0 - after), falls];
    }
    [most * if back > 0.0 { 1.0 - eased(back) } else { (0.74 * reach_at(ms, length)) / length + 0.26 * along(ms, WHEN.burst, WHEN.back) }, falls]
}
/// The same where the disc behind it is deep water: none.
pub fn pulled_at(ms: f64, length: f64, fabric: f64, p: &VortexParams) -> [f64; 2] {
    let [far, falls] = pull_at(ms, length, fabric);
    [far * (1.0 - p.behind_water), falls]
}

/// How fast the flakes churn, at Motion 1: new ones so many times a second.
const CHURN: f64 = 5.0;
/// What stirs the disc behind the vortex, from the burst until the vortex is back in. `stir`: how far its flakes have churned; how far its fabric
/// trembles, held by the ring; the trembling's clock, s. `flecked`: how far the flecks of its beginning are back over it, from the ring (0) to the
/// middle (1): all there from the moment it is all white, seen as the white breaks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stir {
    pub stir: [f64; 3],
    pub flecked: f64,
}
pub fn stir_at(ms: f64, p: &VortexParams) -> Stir {
    let stirs = p.stirs;
    // (Slower and slower, then it stays where it got to: unseen once the froth is gone.)
    let on = along(ms, WHEN.burst, WHEN.flat);
    let churned = (stirs * CHURN * (WHEN.flat - WHEN.burst) * (on - power(on, 3.0) / 3.0)) / 1000.0;
    let level = eased(along(ms, WHEN.burst, WHEN.burst + 180.0)) * mix(1.0, 0.7, along(ms, WHEN.full, WHEN.back)) * (1.0 - eased(along(ms, WHEN.back, WHEN.flat)));
    let flecked = if ms < WHEN.white { 0.0 } else { 1.0 - eased(along(ms, WHEN.back, WHEN.flat)) };
    Stir { stir: [churned, stirs * level, if flecked > 0.0 { (ms - WHEN.white) / 1000.0 } else { 0.0 }], flecked }
}

/// How the surface turns white as it closes. `gather`: how far its glints have gathered in the middle, how much they follow rings round it; `edge`: how
/// far the white has run out from there, of the disc's radius, how soft it is; `pale`: how pale the blue is meanwhile; `crinkled`: its fine ripples
/// ahead of the white; `uneven`: how far from a circle its edge is; `clock`, s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Whitening {
    pub gather: [f64; 2],
    pub edge: [f64; 2],
    pub pale: f64,
    pub crinkled: f64,
    pub uneven: f64,
    pub clock: f64,
}
pub fn whiten_at(ms: f64, p: &VortexParams) -> Whitening {
    let on = along(ms, SHUTS.pale, SHUTS.white);
    if on <= 0.0 || on >= 1.0 {
        return Whitening { gather: [0.0, 0.0], edge: [-WHOLE, 1.0], pale: 0.0, crinkled: 0.0, uneven: 0.0, clock: 0.0 };
    }
    let run = along(on, p.shut_burst, 1.0);
    Whitening {
        gather: [p.shut_glints * eased(clamp01(on / p.shut_burst)), p.shut_ripples],
        edge: [if run > 0.0 { mix(-p.shut_soft, 1.06 + p.shut_soft + 0.06 * p.shut_uneven, power(run, p.shut_spread)) } else { -WHOLE }, p.shut_soft],
        pale: 0.45 * power(eased(clamp01(on / p.shut_holds)), 1.5) + 0.55 * eased(along(on, 0.9 * p.shut_holds, mix(p.shut_holds, 1.0, 0.5))),
        crinkled: p.shut_crinkles * eased(along(on, 0.85 * p.shut_burst, mix(p.shut_burst, 1.0, 0.45))),
        // (As it fills, the last of it catches up.)
        uneven: p.shut_uneven * (1.0 - power(run, 3.0)),
        clock: (ms - SHUTS.pale) / 1000.0,
    }
}

/// How long the blur's shutter is open, ms, at `motion` 1; the most anything is smeared, of its size.
const SHUTTER: f64 = 50.0;
const SMEARED: f64 = 0.35;
/// The eye from the gate, m, or about.
const AWAY: f64 = 12.0;
fn within(v: f64) -> f64 {
    f64::min(SMEARED, f64::max(-SMEARED, v))
}
/// How much bigger the vortex gets on the screen while the shutter is open, as it comes nearer and as it widens, of its size (under 0: smaller).
pub fn smear_at(ms: f64, length: f64, widths: &Widths, motion: f64) -> [f64; 2] {
    let over = |of: &dyn Fn(f64) -> f64| within((motion * SHUTTER * log(of(ms + 8.0) / of(ms - 8.0))) / 16.0);
    [over(&|t| AWAY / (AWAY - reach_at(t, length))), over(&|t| width_at(t, widths))]
}
/// How far the disc is drawn inward meanwhile, of its radius: all over as the white closes in, in its middle with its fabric (and how fast that falls
/// towards the ring).
pub fn disc_smear(ms: f64, length: f64, fabric: f64, motion: f64) -> [f64; 3] {
    let closing = along(ms, WHEN.flare, WHEN.white);
    let ([before, _], [after, falls]) = (pull_at(ms - 8.0, length, fabric), pull_at(ms + 8.0, length, fabric));
    [
        if closing > 0.0 && closing < 1.0 { within((0.5 * motion * SHUTTER * sin(PI * closing)) / (WHEN.white - WHEN.flare)) } else { 0.0 },
        within((motion * SHUTTER * (after - before)) / 16.0),
        falls,
    ]
}
/// How much of the plain softness there is: none once the surface is clear, as at rest.
pub fn haze_at(ms: f64) -> f64 {
    if ms < WHEN.flecks { 0.0 } else { 1.0 - eased(along(ms, WHEN.flat, WHEN.clear)) }
}
/// How much of the vortex has dissolved, 0 to 1: it goes back into the disc's flakes.
pub fn melt_at(ms: f64) -> f64 {
    power(along(ms, WHEN.flat - 230.0, WHEN.flat), 1.2)
}
/// How much the vortex is still the disc it comes out of, or goes back into, 1 to 0: as white, its edges lost in it.
pub fn joined_at(ms: f64) -> f64 {
    f64::max(1.0 - along(ms, WHEN.burst, WHEN.full + 30.0), 0.8 * power(along(ms, WHEN.back + 100.0, WHEN.flat), 1.5))
}

/// The light of the white disc: nearly white, against the calm surface's blue.
pub const WHITE_GLOW: [f64; 3] = [0.88, 1.0, 1.1];
/// The disc's light at a moment, from the calm surface's own colour: its colour, how much.
pub fn glow_of(look: &DiscLook, calm: [f64; 3]) -> ([f64; 3], f64) {
    ([0, 1, 2].map(|i| mix(calm[i], WHITE_GLOW[i], look.pale)), look.light)
}
