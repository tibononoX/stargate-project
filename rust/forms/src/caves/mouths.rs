//! Where one goes into a cave (docs/rust-plan/27-caves/15-mouths-photographs.md): a bowl where its roof fell in, a hollow in a hillside; its sides the land's own earth
//! slid in, as steep as earth lies, wider the deeper the way in; across its inner end a low face of rock, which the cave goes in under, wide.
use base::stream::Stream;
use base::sums::{asin, length, mix, sin, smooth};
use core::f64::consts::TAU;

use super::sheets::{Block, Hollowed, Sheets, along, chance, over};
use super::tube::Mouth;

/// The rock over its opening where a hill has risen over it, m.
pub const ROCK: f64 = 1.3;
/// Its face, from the land down: beds of rock so thick, each broken in blocks so wide that stand out past the bed under them by so much, m, and by up to `LOOSE` more or
/// less than their neighbours. So it hangs over, and its edge is as thin as its first bed.
pub(super) struct Face {
    thick: [f64; 2],
    back: [f64; 2],
    wide: [f64; 2],
    /// How much more of its sides is rock, in shares.
    rocky: f64,
    /// How much nearer the way in its edge comes for each metre past its opening: a bay, and not a wall across.
    bay: f64,
}
pub(super) const LIME: Face = Face { thick: [0.4, 0.9], back: [0.45, 0.9], wide: [1.0, 3.2], rocky: 0.0, bay: 0.12 };
pub(super) const LAVA: Face = Face { thick: [0.5, 1.15], back: [0.35, 0.8], wide: [0.9, 2.2], rocky: 0.5, bay: 0.5 };
const LOOSE: f64 = 0.6;
const BEDS: i32 = 14;
/// It goes back so far at the most, m.
pub const UNDER: f64 = 7.0;
/// Over the way in its beds hang out so many times as far again, from so far aside to so far, of its half width: a thin roof over a wide dark, not a wall with a hole in its foot.
const THIN: f64 = 2.0;
const ASIDE: [f64; 2] = [0.7, 1.3];
/// How steep its sides are on the mean, rise over run, half as steep again in their middle: where earth lies; where it is rock, broken down.
const LIES: [f64; 2] = [0.4, 0.56];
const STANDS: f64 = 1.15;
/// Their lip goes so much over the land as it is known, in shares, and on from there as steeply, so high over it, m: the land there is never that level.
const LIP: f64 = 1.08;
const ON: f64 = 0.5;
const OVER: f64 = 2.5;
const OPENS: f64 = 9.0;
/// The farthest they go out, m; how uneven they are, m, from so far out.
const MOST: f64 = 16.0;
const HUMPS: [f64; 3] = [0.42, 0.16, 0.05];
const EVEN: f64 = 2.2;
/// How much of its length is rock, by a soft noise along each side so long, m.
const BARE: [f64; 2] = [0.25, 0.7];
const TURNS: f64 = 6.5;
/// Its opening is wider than what it leads to, so much of its half width, m at the least and at the most: over so far before it and after it, m.
const FLARES: f64 = 0.7;
const FLARED: [f64; 2] = [1.6, 3.5];
const ROUND: [f64; 2] = [8.0, 9.0];
/// Its edge bends round it: so far nearer the way in, m, for each metre aside squared; in and out by so much, m, every so many; in by so much at the most, m.
const BENDS: f64 = 0.05;
const RAGGED: [[f64; 2]; 2] = [[2.1, 6.5], [0.8, 2.3]];
const IN: f64 = 1.5;
/// Its sides begin so near its middle, of its half width.
const SIDES: f64 = 0.94;
/// How many blocks lie along its face, tried, and how wide, m; so far before it, m; the way in through them is left open, m each side.
const FALLEN: usize = 90;
const WIDE: [f64; 2] = [0.3, 1.9];
const BEFORE: f64 = 4.5;
const WAY: f64 = 1.1;
/// So many more on its sides, tried, and how wide, m.
const STREWN: usize = 110;
const SMALL: [f64; 2] = [0.14, 0.75];

/// How high the heap of its way in stands so far along, from how deep it lies at its foot.
pub(super) fn climbs(of: &(impl Hollowed + ?Sized), s: f64) -> f64 {
    let Mouth::Fallen { deep, .. } = of.mouth() else { return 0.0 };
    deep * (1.0 - smooth(0.0, 1.0, s / of.mouth().ramp()))
}
/// How far along its face of rock is, m, one so high: where the land has risen over it; or where one walks in under its roof upright, down the heap.
pub(super) fn face(mouth: Mouth, high: f64) -> f64 {
    match mouth {
        Mouth::Hillside { face, .. } => face,
        Mouth::Fallen { deep, .. } => {
            let down = (1.0 - (high * 0.88 - 2.35).max(0.15) / deep).clamp(0.0, 1.0);
            // (What `smooth` makes of a share, the other way.)
            mouth.ramp() * (0.5 - sin(asin(1.0 - 2.0 * down) / 3.0))
        }
    }
}
/// How high the land stands over its way in so far along, m, as far as that is known.
fn under(of: &(impl Hollowed + ?Sized), s: f64) -> f64 {
    over_floor(of, [s, 0.0]) - climbs(of, s)
}
/// How many times as wide as what it leads to it is so far along, one of that half width.
pub(super) fn flares(s: f64, half: f64, face: f64) -> f64 {
    let by = smooth(face - ROUND[0], face, s) * (1.0 - smooth(face + 1.0, face + ROUND[1], s));
    1.0 + by * (FLARES * half).clamp(FLARED[0], FLARED[1]) / half
}
/// How far along the edge of its rock is, so far to its right.
fn edge(of: &(impl Hollowed + ?Sized), (seed, face): (u32, &Face), right: f64) -> f64 {
    let off = (right.abs() - of.half_at(of.face())).max(0.0);
    // (Where one walks in it is where it was put: no farther in, or its way down ended before its roof.)
    let wanders = |right: f64| RAGGED.iter().enumerate().map(|(k, [by, every])| by * along(right / every, seed ^ (40 + k as u32))).sum::<f64>();
    of.face() - (face.bay + BENDS * off) * off + (wanders(right) - wanders(0.0)).min(IN)
}
/// How high the underside of its rock lies so far in, the land over its edge known; none before that edge, under the open sky.
fn hangs(of: &(impl Hollowed + ?Sized), (seed, face): (u32, &Face), [s, right]: [f64; 2]) -> Option<f64> {
    let edge = edge(of, (seed, face), right);
    let out = 1.0 + THIN * (1.0 - smooth(ASIDE[0], ASIDE[1], right.abs() / of.half_at(of.face())));
    let (mut deep, mut from, mut there) = (0.0, 0.0, None);
    for k in 0..BEDS {
        let told = |[a, b]: [f64; 2], by: i32| mix(a, b, chance(k, by, seed ^ 42));
        deep += told(face.thick, 1);
        let block = (right / told(face.wide, 2) + 7.3 * f64::from(k)).floor() as i32;
        if s - edge < from {
            break;
        }
        if s - edge >= from + LOOSE * chance(block, k, seed ^ 43) {
            there = Some(deep);
        }
        from += out * told(face.back, 3);
    }
    there.map(|deep| over_floor(of, [edge, right]) - deep)
}
/// How high the land there is over its mouth's own floor, as if it rose evenly each way.
fn over_floor(of: &(impl Hollowed + ?Sized), [s, right]: [f64; 2]) -> f64 {
    let s = s.max(0.0);
    match of.mouth() {
        Mouth::Hillside { face, aside } => (of.high() + ROCK) * s / face + aside * right,
        Mouth::Fallen { deep, leans: [along, aside] } => deep + along * s + aside * right,
    }
}
/// Its passage's roof there, as it is at its mouth: none before the edge of its rock, that rock's underside from there in, till that comes down to it.
pub(super) fn roofed(of: &impl Hollowed, face: (u32, &Face), at: [f64; 2], roof: f64) -> f64 {
    if at[0] > of.face() + UNDER {
        return roof;
    }
    hangs(of, face, at).map_or(over_floor(of, at) + 2.0 * OVER, |rock| roof.max(rock))
}
/// How much farther than its half width it may go so far along, m.
pub fn spreads(of: &(impl Hollowed + ?Sized), s: f64) -> f64 {
    if s > 0.0 && s < of.face() + UNDER { goes(under(of, s), LIES[0], s) } else { 0.0 }
}
/// How far out a side goes that has so much to climb, as steep as that on the mean.
fn goes(high: f64, lies: f64, s: f64) -> f64 {
    (high / lies + OVER / ON * smooth(0.0, OPENS, s)).min(MOST)
}
/// The same of all of it, at the most.
pub fn widest(of: &(impl Hollowed + ?Sized)) -> f64 {
    of.half().max(1.3 * of.half_at(of.face()) + MOST)
}
/// A cave with those sides: `own` tells it without them, so far to its right.
pub(super) fn widened(of: &impl Hollowed, (seed, face): (u32, &Face), [s, right]: [f64; 2], own: impl Fn(f64) -> Option<Sheets>) -> Option<Sheets> {
    if s <= 0.0 || s > of.face() + UNDER {
        return own(right);
    }
    let half = SIDES * of.half_at(s);
    let off = right.abs() - half;
    if off <= 0.0 {
        return own(right);
    }
    let side = if right < 0.0 { 32 } else { 33 };
    let rock = smooth(BARE[0], BARE[1], 0.5 + 0.5 * along(s / TURNS, seed ^ side) + face.rocky);
    let lies = mix(mix(LIES[0], LIES[1], 0.5 + 0.5 * along(s / 4.3, seed ^ side ^ 64)), STANDS, rock);
    let high = under(of, s);
    if off > goes(high, lies, s) {
        return own(right);
    }
    let out = high / lies;
    // (Up to where the land is on that side.)
    let tilts = over_floor(of, [s, 1.0f64.copysign(right)]) - over_floor(of, [s, 0.0]);
    let rises = LIP * high * smooth(0.0, out.max(1e-6), off) + ON * (off - out).max(0.0) + tilts * off * smooth(0.0, out.max(1e-6), off);
    let humps = HUMPS[0] * over([s / 3.6, right / 3.6], seed ^ 36) + HUMPS[1] * over([s / 1.9, right / 1.9], seed ^ 34) + HUMPS[2] * over([s / 0.7, right / 0.7], seed ^ 35);
    let floor = own(half.copysign(right))?.floor + rises + humps * smooth(0.0, EVEN, off) * smooth(0.0, 2.0, high);
    let roof = hangs(of, (seed, face), [s, right]).unwrap_or(floor + high + tilts.max(0.0) * off + 2.0 * OVER);
    if roof > floor { Some(Sheets { floor, roof }) } else { own(right) }
}
/// What fell from its face, along its foot: the most and the largest by it, the way in left open.
pub(super) fn fallen(of: &impl Hollowed, seed: u32) -> Vec<Block> {
    let mut all: Vec<Block> = Vec::new();
    let r = &mut Stream::new(seed, 274);
    for _ in 0..FALLEN {
        let [aside, before, wide, turned] = core::array::from_fn(|_| r.share());
        let right = (2.0 * aside - 1.0) * (of.half_at(of.face()) + 0.6 * MOST);
        // (Where its face is, that far aside.)
        let there = |s: f64| of.here([s, right]).filter(|h| h.roof > h.floor + 1.0 + WIDE[1]);
        let Some(face) = (0..).map(|k| of.face() + 1.0 - 0.3 * f64::from(k)).take_while(|s| *s > 0.4 * of.face()).find(|s| there(*s).is_some()) else { continue };
        let wide = mix(WIDE[0], WIDE[1], wide * wide * wide) * (1.0 - 0.5 * before);
        let s = face - 0.35 * wide - BEFORE * before * before;
        let at = of.line().place([s, right]);
        let clear = all.iter().all(|b| length([b.at[0] - at[0], b.at[1] - at[1]]) > (b.wide + wide) * 0.4);
        if clear && right.abs() > WAY + 0.7 * wide && of.at(at).is_some_and(|h| h.room() > 1.0 + wide) {
            all.push(Block { at, wide, turned: turned * TAU });
        }
    }
    for _ in 0..STREWN {
        let [s, aside, wide, turned] = core::array::from_fn(|_| r.share());
        let s = mix(1.5, of.face(), s);
        let (right, wide) = ((2.0 * aside - 1.0) * of.wide_at(s), mix(SMALL[0], SMALL[1], wide * wide * wide));
        let at = of.line().place([s, right]);
        // (Under the land, and clear of the others.)
        let lies = of.at(at).is_some_and(|h| h.floor < over_floor(of, [s, right]) - 0.3 && h.room() > 1.0 + wide);
        if lies && right.abs() > WAY + 0.7 * wide && all.iter().all(|b| length([b.at[0] - at[0], b.at[1] - at[1]]) > (b.wide + wide) * 0.45) {
            all.push(Block { at, wide, turned: turned * TAU });
        }
    }
    all
}
