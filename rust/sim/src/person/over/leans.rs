//! A landing that bends him, his leans, his shoulders ahead of his hips round a turn, his breath (today's `walked`).
use super::plus;
use crate::person::body::steps::{Airs, Frame, Stride};
use forms::person::math::{clamp, ease, mix, most, turn_to};
use forms::person::pose::{Arm, Hold};

/// Nothing told of the wind: none at him, none across.
const AGAINST: f64 = 0.0;
const ACROSS: f64 = 0.0;

pub(super) fn leans(f: &mut Frame<'_>, hold: Hold) -> Hold {
    let (m, tired, filled, going) = (f.m, f.tired, f.filled, f.going);
    let Stride { hips_face, shoulders, .. } = f.s;
    let Airs { air, low, wound, hard, forward, aside, dip, .. } = f.a;
    // (A landing bends his back as his legs take it, not all at once.)
    let jarred = hard * (1.0 - ease(air));
    let bowed = dip * (1.0 - ease(air));
    let settle = 1.0 - 0.55 * low;
    // His shoulders lead his hips round a turn, his head both.
    let lag = clamp(turn_to(hips_face, shoulders), -0.9, 0.9);
    let looks = clamp(turn_to(shoulders, m.facing), -0.6, 0.6);
    let weary = 0.05 * tired * (1.0 - going);
    Hold {
        up: hold.up + dip * settle - 0.02 * tired * (1.0 - going) - 0.16 * wound,
        hips: plus(hold.hips, forward * 0.35 - bowed * 0.75 + 0.1 * jarred + 0.16 * wound, 0.0, aside * 0.6 - ACROSS * 0.0022),
        spine: plus(hold.spine, forward * 0.25 - bowed * 0.55 + 0.12 * jarred + 0.1 * wound + 0.0035 * clamp(AGAINST, -12.0, 26.0) + weary, lag * 0.3, 0.0),
        chest: plus(hold.chest, forward * 0.22 - bowed * 0.4 + 0.12 * jarred + 0.08 * wound + 0.0035 * clamp(AGAINST, -12.0, 26.0) + weary, lag * 0.4, aside * 0.25 - ACROSS * 0.0018),
        upper: plus(hold.upper, forward * 0.18 - dip * 0.2 - 0.045 * filled * tired, lag * 0.3, aside * 0.15),
        neck: plus(hold.neck, -forward * 0.4 + bowed * 0.6 - 0.16 * jarred - 0.14 * wound, looks * 0.5, -aside * 0.4),
        head: plus(hold.head, -forward * 0.4 + bowed * 0.7 - 0.12 * jarred - 0.14 * wound, looks * 0.5, -aside * 0.4 + ACROSS * 0.002),
        arms: hold.arms.map(|a| Arm { flex: a.flex - dip * 1.1 + 0.5 * jarred - 0.5 * wound * (1.0 - 0.75 * going), out: a.out - dip * 0.9 + most(0.0, -forward) * 1.4, elbow: a.elbow - dip * 1.6, up: a.up + 0.045 * filled * (0.3 + tired), ..a }),
        breath: mix(0.0042, 0.014, tired) * filled,
        ..hold
    }
}
