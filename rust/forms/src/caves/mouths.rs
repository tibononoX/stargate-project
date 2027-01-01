//! Where one goes into a cave (docs/rust-plan/27-caves/15-mouths-photographs.md): a bowl where its roof fell in, a hollow in a hillside; its sides the land's own earth
//! slid in, as steep as earth lies, wider the deeper the way in; across its inner end a low face of rock, which the cave goes in under, wide.
use base::stream::Stream;
use base::sums::{asin, length, mix, sin, smooth};
use core::f64::consts::TAU;

use super::sheets::{Block, Hollowed, Sheets, along, over};
use super::tube::Mouth;

/// The rock left over its opening, at its very edge, m: the thinner there, for its roof came down from below, up to where the way in has come down.
pub const ROCK: f64 = 1.3;
const LIFTS: f64 = 1.6;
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
/// Its face bends round it: so far nearer the way in, m, for each metre aside squared; ragged by so much, m; upright but for so much, m.
const BENDS: f64 = 0.03;
const RAGGED: f64 = 0.7;
const UPRIGHT: f64 = 0.2;
/// Its sides begin so near its middle, of its half width.
const SIDES: f64 = 0.94;
/// How many blocks lie along its face, tried, and how wide, m; so far before it, m; the way in through them is left open, m each side.
const FALLEN: usize = 90;
const WIDE: [f64; 2] = [0.3, 1.9];
const BEFORE: f64 = 4.5;
const WAY: f64 = 1.1;

/// How high the heap of its way in stands so far along, from how deep it lies at its foot.
pub(super) fn climbs(of: &(impl Hollowed + ?Sized), s: f64) -> f64 {
    let Mouth::Fallen { deep } = of.mouth() else { return 0.0 };
    deep * (1.0 - smooth(0.0, 1.0, s / of.mouth().ramp()))
}
/// How far along its face of rock is, m, one so high: where the land has risen over it; or where one walks in under its roof upright, down the heap.
pub(super) fn face(mouth: Mouth, high: f64) -> f64 {
    match mouth {
        Mouth::Hillside { face } => face,
        Mouth::Fallen { deep } => {
            let down = (1.0 - (high * 0.88 - 2.35).max(0.15) / deep).clamp(0.0, 1.0);
            // (What `smooth` makes of a share, the other way.)
            mouth.ramp() * (0.5 - sin(asin(1.0 - 2.0 * down) / 3.0))
        }
    }
}
/// How high the land stands over its way in so far along, m, as far as that is known: a hillside's as if it rose evenly.
fn under(of: &(impl Hollowed + ?Sized), s: f64) -> f64 {
    match of.mouth() {
        Mouth::Hillside { face } => (of.high() + ROCK) * s.max(0.0) / face,
        Mouth::Fallen { deep } => deep - climbs(of, s),
    }
}
/// How many times as wide as what it leads to it is so far along, one of that half width.
pub(super) fn flares(s: f64, half: f64, face: f64) -> f64 {
    let by = smooth(face - ROUND[0], face, s) * (1.0 - smooth(face + 1.0, face + ROUND[1], s));
    1.0 + by * (FLARES * half).clamp(FLARED[0], FLARED[1]) / half
}
/// Its passage's roof there, as it is at its mouth: gone before its face, thin at its edge.
pub(super) fn roofed(of: &impl Hollowed, seed: u32, [s, right]: [f64; 2], roof: f64) -> f64 {
    let (face, ramp) = (of.face(), of.mouth().ramp());
    if s > ramp + 2.0 {
        return roof;
    }
    let thin = (under(of, ramp) - of.high() - ROCK).clamp(0.0, LIFTS) * (1.0 - smooth(face, ramp + 2.0, s));
    let ragged = RAGGED * over([right / 2.3, s / 2.3], seed ^ 31);
    roof + thin + (1.0 - smooth(-UPRIGHT, UPRIGHT, s + ragged - face)) * (under(of, face) + 2.0 * OVER)
}
/// How much farther than its half width it may go so far along, m.
pub fn spreads(of: &(impl Hollowed + ?Sized), s: f64) -> f64 {
    if s > 0.0 && s < of.face() + RAGGED { goes(under(of, s), LIES[0], s) } else { 0.0 }
}
/// How far out a side goes that has so much to climb, as steep as that on the mean.
fn goes(high: f64, lies: f64, s: f64) -> f64 {
    (high / lies + OVER / ON * smooth(0.0, OPENS, s)).min(MOST)
}
/// The same of all of it, at the most.
pub fn widest(of: &(impl Hollowed + ?Sized)) -> f64 {
    of.half().max(1.3 * of.half_at(of.face()) + MOST)
}
/// A cave with those sides: `own` tells it without them, so far to its right. `rocky`: how much more of them is rock.
pub(super) fn widened(of: &impl Hollowed, (seed, rocky): (u32, f64), [s, right]: [f64; 2], own: impl Fn(f64) -> Option<Sheets>) -> Option<Sheets> {
    if s <= 0.0 || s > of.face() + RAGGED {
        return own(right);
    }
    let half = SIDES * of.half_at(s);
    let off = right.abs() - half;
    if off <= 0.0 {
        return own(right);
    }
    let side = if right < 0.0 { 32 } else { 33 };
    let rock = smooth(BARE[0], BARE[1], 0.5 + 0.5 * along(s / TURNS, seed ^ side) + rocky);
    let lies = mix(mix(LIES[0], LIES[1], 0.5 + 0.5 * along(s / 4.3, seed ^ side ^ 64)), STANDS, rock);
    let (high, ragged) = (under(of, s), RAGGED * over([right / 2.3, s / 2.3], seed ^ 31));
    if off > goes(high, lies, s) || s + BENDS * off * off + ragged > of.face() {
        return own(right);
    }
    let out = high / lies;
    let rises = LIP * high * smooth(0.0, out.max(1e-6), off) + ON * (off - out).max(0.0);
    let humps = HUMPS[0] * over([s / 3.6, right / 3.6], seed ^ 36) + HUMPS[1] * over([s / 1.9, right / 1.9], seed ^ 34) + HUMPS[2] * over([s / 0.7, right / 0.7], seed ^ 35);
    let floor = own(half.copysign(right))?.floor + rises + humps * smooth(0.0, EVEN, off) * smooth(0.0, 2.0, high);
    Some(Sheets { floor, roof: floor + high + 2.0 * OVER })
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
    all
}
