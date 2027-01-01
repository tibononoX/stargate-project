//! Where the land goes down into a cave whose roof fell in (docs/rust-plan/27-caves/15-mouths-photographs.md): a bowl, its sides the land's own earth slid in, as steep
//! as earth lies, wider the deeper the way in; cut off at its inner end by a face of rock, which the cave goes in under.
use base::stream::Stream;
use base::sums::{length, mix, smooth};
use core::f64::consts::TAU;

use super::sheets::{Block, Hollowed, Sheets, along, over};
use super::tube::Mouth;

/// How steep its sides are, rise over run: where earth lies; where it is rock, broken down.
const LIES: [f64; 2] = [0.58, 0.8];
const STANDS: f64 = 1.5;
/// As wide as it gets so far in from where one walks in, m; each side's edge nearer here and there, by so much of that.
const OPENS: f64 = 9.0;
const NEARER: f64 = 0.3;
/// How many blocks lie along its face, tried, and how wide, m; so far before it, m; the way in through them is left open, m each side.
const FALLEN: usize = 90;
const WIDE: [f64; 2] = [0.3, 1.9];
const BEFORE: f64 = 4.5;
const WAY: f64 = 1.1;
/// How much of its length is rock, by a soft noise along each side so long, m.
const ROCK: [f64; 2] = [0.25, 0.7];
const TURNS: f64 = 6.5;
/// Its sides' foot is so round, m; the farthest they go out, m; how far over the land at its mouth they may, where that climbs.
const FOOT: f64 = 1.4;
const MOST: f64 = 13.0;
const OVER: f64 = 5.0;
/// Its face bends round it: so far nearer the way in, m, for each metre aside squared; ragged by so much, m.
const BENDS: f64 = 0.035;
const RAGGED: f64 = 0.7;
/// Its sides begin so near its middle, of its half width.
const SIDES: f64 = 0.94;

/// How high the heap of its way in stands so far along, from how deep it lies at its foot; and how high that is at least where no roof is left.
pub(super) fn climbs(of: &(impl Hollowed + ?Sized), s: f64) -> f64 {
    let Mouth::Fallen { deep } = of.mouth() else { return 0.0 };
    deep * (1.0 - smooth(0.0, 1.0, s / of.mouth().ramp()))
}
pub(super) fn edge(of: &(impl Hollowed + ?Sized)) -> f64 {
    (of.high() * 0.88 - 2.35).max(0.15)
}
/// How much farther than its half width it may go so far along, m.
pub fn spreads(of: &(impl Hollowed + ?Sized), s: f64) -> f64 {
    let Mouth::Fallen { deep } = of.mouth() else { return 0.0 };
    let high = climbs(of, s);
    if high > edge(of) { ((deep + OVER - high) / LIES[0] + FOOT).min(MOST) * smooth(0.0, OPENS, s) } else { 0.0 }
}
/// The same of all of it, at the most.
pub fn widest(of: &(impl Hollowed + ?Sized)) -> f64 {
    match of.mouth() {
        Mouth::Hillside => of.half(),
        Mouth::Fallen { .. } => of.half().max(1.3 * of.half_at(0.5 * of.mouth().ramp()) + MOST),
    }
}
/// A cave with those sides: `own` tells it without them, so far to its right. `rocky`: how much more of them is rock.
pub(super) fn widened(of: &impl Hollowed, (seed, rocky): (u32, f64), [s, right]: [f64; 2], own: impl Fn(f64) -> Option<Sheets>) -> Option<Sheets> {
    let half = SIDES * of.half_at(s);
    let off = right.abs() - half;
    if off <= 0.0 || of.mouth() == Mouth::Hillside {
        return own(right);
    }
    let ragged = RAGGED * over([right / 2.3, s / 2.3], seed ^ 31);
    let side = if right < 0.0 { 32 } else { 33 };
    let goes = spreads(of, s) * (1.0 - NEARER * (0.5 + 0.5 * along(s / 3.7, seed ^ side ^ 128)));
    if off > goes || climbs(of, s + BENDS * off * off + ragged) <= edge(of) {
        return own(right);
    }
    let rock = smooth(ROCK[0], ROCK[1], 0.5 + 0.5 * along(s / TURNS, seed ^ side) + rocky);
    let lies = mix(LIES[0], LIES[1], 0.5 + 0.5 * along(s / 3.1, seed ^ side ^ 64));
    let uneven = 0.16 * over([s / 2.1, right / 2.1], seed ^ 34) + 0.05 * over([s / 0.7, right / 0.7], seed ^ 35);
    let h = own(half.copysign(right))?;
    let floor = h.floor + mix(lies, STANDS, rock) * off * off / (off + FOOT) + uneven * smooth(0.0, 1.5, off);
    Some(Sheets { floor, roof: h.roof.max(floor + 1.0) })
}
/// What fell from its face, along its foot: the most and the largest by it, the way in left open.
pub(super) fn fallen(of: &impl Hollowed, seed: u32) -> Vec<Block> {
    let mut all: Vec<Block> = Vec::new();
    if of.mouth() == Mouth::Hillside {
        return all;
    }
    let r = &mut Stream::new(seed, 274);
    for _ in 0..FALLEN {
        let [aside, before, wide, turned] = core::array::from_fn(|_| r.share());
        let right = (2.0 * aside - 1.0) * (of.half_at(0.6 * of.mouth().ramp()) + MOST);
        // (Where its face is, that far aside.)
        let there = |s: f64| of.here([s, right]).filter(|h| h.roof > h.floor + 1.0 + WIDE[1]);
        let Some(face) = (0..).map(|k| of.mouth().ramp() - 0.3 * f64::from(k)).take_while(|s| *s > OPENS).find(|s| there(*s).is_some()) else { continue };
        let wide = mix(WIDE[0], WIDE[1], wide * wide * wide) * (1.0 - 0.5 * before);
        let s = face - 0.35 * wide - BEFORE * before * before;
        let at = of.line().place([s, right]);
        let clear = all.iter().all(|b| length([b.at[0] - at[0], b.at[1] - at[1]]) > (b.wide + wide) * 0.4);
        if clear && right.abs() > WAY + 0.7 * wide && there(s).is_some() {
            all.push(Block { at, wide, turned: turned * TAU });
        }
    }
    all
}
