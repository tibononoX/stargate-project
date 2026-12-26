//! How a world's creeping plant took its gate, drawn from the world's seed: how much of it there is, from which side it came and out of which spots of the
//! ground, whether it climbs or keeps low, how far up, how bare it is in places. No two worlds' alike.
use base::stream::Stream;
use base::sums::{cos, power, sin};
use std::f64::consts::TAU;

use crate::dhd::place::DhdPlace;
use crate::grow::V3;
use crate::place::{clamp, lerp};

/// Its draws, each kind a stream of its own: how much of it; its habit.
const MUCH: u32 = 6146;
const HABIT: u32 = 6147;
const SPREAD: u32 = 6149;
/// Of the worlds where it may grow, how many of their gates are bare; the least a gate that has some wears, and how rare much of it is.
const BARE: f64 = 0.45;
const LEAST: f64 = 0.1;
const RARE: f64 = 1.9;

/// How much of it a world's gate wears by its own draw, 0 to 1: anything from a few leaves to all of it, the more the rarer.
pub fn much_of(seed: u32) -> f64 {
    let mut own = Stream::new(seed, MUCH);
    let (at, share) = (own.share(), own.share());
    if at < BARE { 0.0 } else { lerp(LEAST, 1.0, power(share, RARE)) }
}

/// How much of the ground of a world's woods it lies over, 0 to 1: none on a few, a patch here and there on most, floors of it on some; much of it where its
/// gate is overgrown.
pub fn spread_of(seed: u32) -> f64 {
    let mut own = Stream::new(seed, SPREAD);
    let (at, share) = (own.share(), own.share());
    let ground = if at < 0.2 { 0.0 } else { lerp(0.12, 1.0, power(share, 1.5)) };
    ground.max(0.7 * much_of(seed))
}
/// How far past well grown it is, 0 to 1: from there on it buries what it is on, heaped over itself, in curtains from the gate's top.
pub fn lush(much: f64) -> f64 {
    clamp((much - 0.5) / 0.5)
}

/// A spot of the ground it spread from, on its way to the gate: where, and how much of it is there.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub at: [f64; 2],
    pub much: f64,
}
/// Its habit: shares of what a plant like it would have, about 1 but for what the text says.
#[derive(Clone, Debug)]
pub struct Habit {
    /// At the gate's foot on its left and on its right: from none of it to all.
    pub feet: [f64; 2],
    /// How much of it climbs, how far up; how much keeps to the ground.
    pub climbs: f64,
    pub high: f64,
    pub creeps: f64,
    /// How far its runners go from its feet.
    pub spreads: f64,
    /// Under the gate's opening, from a foot to the other.
    pub under: f64,
    /// What climbs the DHD, what lies round it: either may be none.
    pub dhd: [f64; 2],
    /// How much hangs from high up, how long.
    pub hangs: [f64; 2],
    /// Which side of the gate it came from: under 0 from behind, over it from before.
    pub from: f64,
    /// How its stems wander: from nearly straight to all ways; how big its leaves are among its kind's.
    pub wanders: f64,
    pub leaf: f64,
    /// How bare it is in places, 0 to 1, and where: its patches' own phases.
    thin: f64,
    waves: [f64; 6],
    pub spots: Vec<Spot>,
}
impl Habit {
    pub fn of(seed: u32, much: f64, dhd: &DhdPlace) -> Habit {
        let (mut r, lush) = (Stream::new(seed, HABIT), lush(much));
        // (One foot always has some; the other none of it, some, or as much; more alike the more there is.)
        let (side, other) = (r.share() < 0.5, r.share());
        let other = if other < 0.3 * (1.0 - lush) { 0.0 } else { lerp(power(clamp((other - 0.3) / 0.7), 1.3), 1.0, 0.85 * much * much) };
        let feet = if side { [1.0, other] } else { [other, 1.0] };
        let [climbs, high, creeps, under, spreads]: [f64; 5] = std::array::from_fn(|_| r.share());
        // (Now and then it only lies there, or climbs with little on the ground.)
        let climbs = if climbs < 0.12 * (1.0 - lush) { 0.0 } else { lerp(lerp(0.4, 1.2, lush), 1.9, climbs) };
        let dhd_has = [r.share(), r.share(), r.share()];
        let dhd_has = if dhd_has[0] < 0.3 * (1.0 - lush) { [0.0; 2] } else { [if dhd_has[1] < 0.2 { 0.0 } else { lerp(lerp(0.3, 1.0, lush), 1.9, dhd_has[1]) }, lerp(0.2, 1.8, dhd_has[2])] };
        let [hangs, long, from, wanders, leaf, thin]: [f64; 6] = std::array::from_fn(|_| r.share());
        let spots = (0..(r.share() * 4.0 + 3.0 * lush) as usize).filter_map(|_| {
            let [a, off, big]: [f64; 3] = std::array::from_fn(|_| r.share());
            let (a, off) = (TAU * a, lerp(2.4, 5.2, off));
            let at = [off * 1.25 * cos(a), 0.6 * off * sin(a) - 0.8];
            // (None on one's way to the gate, nor where one stands to dial.)
            let way = at[1] > -0.4 && at[0].abs() < 2.6;
            let dials = (at[0] - dhd.x).abs() < 1.6 && at[1] > dhd.z - 0.6;
            (!way && !dials).then_some(Spot { at, much: lerp(0.4, 2.2, big * big) })
        });
        let spots = spots.collect();
        Habit {
            feet,
            climbs,
            high: lerp(lerp(0.45, 1.0, lush), 1.45, high),
            creeps: lerp(lerp(0.15, 1.0, lush), 1.8, creeps),
            spreads: lerp(0.55, 2.3, spreads * spreads),
            under: if under < 0.25 * (1.0 - lush) { 0.0 } else { 1.5 * under.max(0.6 * lush) },
            dhd: dhd_has,
            hangs: [if hangs < 0.2 * (1.0 - lush) { 0.0 } else { (2.4 * hangs * hangs).max(0.9 * lush) }, lerp(0.4, 1.7, long)],
            from: 3.2 * from - 1.9,
            wanders: lerp(0.5, 1.7, wanders),
            leaf: lerp(0.6, 1.8, leaf * leaf),
            thin: clamp(1.3 * thin - 0.2) * (1.0 - 0.8 * lush),
            waves: std::array::from_fn(|_| TAU * r.share()),
            spots,
        }
    }
    /// How likely a leaf is at a place: less in its bare patches, some half a metre to a metre and a half wide.
    pub fn grown_at(&self, p: V3) -> f64 {
        let w = &self.waves;
        let wave = sin(2.3 * p[0] + w[0]) + sin(2.9 * p[1] + w[1]) + sin(2.6 * p[2] + w[2]) + 0.6 * (sin(5.1 * p[0] + w[3]) + sin(4.7 * p[1] + w[4]) + sin(5.6 * p[2] + w[5]));
        clamp(1.0 - self.thin * clamp(0.5 - 0.45 * wave) * 1.1)
    }
    /// How high its leaves are heaped at a place, 0 to 1: in swells a metre or so wide.
    pub fn heaped(&self, p: V3) -> f64 {
        let w = &self.waves;
        clamp(0.55 + 0.25 * (sin(3.1 * p[0] + w[3]) + sin(2.7 * p[2] + w[4]) + sin(2.2 * p[1] + w[5])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Some half the worlds that could have it have none; of the rest it is anything between a little and all, the more the rarer.
    #[test]
    fn so_many_gates_wear_so_much() {
        let of = |lo: f64, hi: f64| (0..4000).filter(|s| (lo..hi).contains(&much_of(*s))).count();
        let all = [of(0.0, 0.01), of(0.01, 0.3), of(0.3, 0.6), of(0.6, 0.85), of(0.85, 1.1)];
        assert!((1650..1950).contains(&all[0]) && all[1] > all[2] && all[2] > all[3] && all[3] > all[4] && all[4] > 80, "{all:?}");
    }
    /// Its habit is each world's: some gates one-sided, some all round, some with a bare DHD, some with nothing climbing.
    #[test]
    fn no_two_worlds_have_it_alike() {
        let d = crate::dhd::told::place_at(0.0);
        let all: Vec<Habit> = (0..400).map(|s| Habit::of(s, 0.5, &d)).collect();
        let of = |f: &dyn Fn(&Habit) -> bool| all.iter().filter(|h| f(h)).count();
        assert!(of(&|h| h.feet[0].min(h.feet[1]) < 0.3) > 80 && of(&|h| h.feet[0].min(h.feet[1]) > 0.7) > 60);
        assert!((25..90).contains(&of(&|h| h.climbs == 0.0)) && (80..170).contains(&of(&|h| h.dhd == [0.0; 2])));
        assert!(of(&|h| h.spots.is_empty()) > 60 && of(&|h| h.spots.len() > 1) > 60);
        assert!(all.iter().flat_map(|h| &h.spots).all(|s| s.at[1] < 0.0 || s.at[0].abs() > 2.5));
    }
}
