//! Where a gate is put so that one comes out of it before something worth seeing (docs/rust-plan/29-where-gates-stand.md, GP3): 7 gates in 10 before one of their
//! world's sights, 2 in 10 deep in its woods, jungles and moors, 1 in 10 anywhere. A sight drawn, places tried round it, their views told by the land's coarser squares,
//! the best few again on the finest, where its ground is level. Nothing of the land is changed for it.
use core::f64::consts::PI;

use base::stream::Stream;
use base::sums;
use rules::canon::canon_of;

use super::trodden::Trodden;
use super::view::{Land, Panorama, ROUND, Rays, WIDE, WOODED, facing_to, score, summit};
use crate::map::covers::QuickBiome;
use crate::map::fire::across_at;
use crate::map::place::{Placed as Place, Places, Spot};
use crate::map::ways::{V3, unit};
use crate::numbers::covers::Cover;
use crate::tiles::sights::{Kind, Sight};

/// How many gates in all have a sight, and how many that or their own cover: the rest stand anywhere.
const SIGHT: f64 = 0.7;
const COVER: f64 = 0.9;
/// Its own stream, apart from the one its place anywhere is drawn on.
const STREAM: u32 = 2931;
/// So many sights at most are looked at for ground a gate may stand on, by the map alone; so many of those that have some are tried, on so many sides of them at least; so many places round each, the first good one of so many ways looked at on its own side of it.
const SIGHTS: usize = 3;
const LOOKED: usize = 24;
const FIT: usize = 3;
const PLACES: usize = 12;
/// No farther apart than so, m: round a great one, on one stretch of it.
const APART: f64 = 12_000.0;
/// How far aside of the way out the sight is, degrees: the DHD does not stand before it. How its view is looked at.
const ASIDE: f64 = 15.0;
const TOWARDS: Rays = Rays { over: WIDE, many: 24 };
const WAYS: usize = 32;
/// Then so many of the best of them at most again on the finest squares, till so many are on level ground.
const AGAIN: usize = 5;
const LEVEL: usize = 3;
/// How steep a place's own ground may be told by the coarser squares, degrees: level ground may be near it still.
const NEARLY: f64 = 1.3;
/// Where no sight shows: so many regions with something high by them, so many places in each.
const REGIONS: usize = 3;
const IN_EACH: usize = 4;
/// A view as fine as this stands at once; one under the other, the next sight is tried (`score`).
const FINE: f64 = 5.0;
const ENOUGH: f64 = 2.75;
/// What it is worth, by a view's measure, that people can live there, where they can anywhere; that a sun that never moves lights it.
const LIVABLE: f64 = 1.0;
const LIT: f64 = 2.0;
/// What a view is worth in a wood, looked at coarsely: it closes every way.
const WOODS: f64 = -2.0;

/// How much rather a sight of a kind is drawn: the rarer and the more striking, the likelier; and from how near to how far of it one sees it best, m, by its half width.
fn seen_from(s: &Sight) -> (f64, [f64; 2]) {
    let half = s.wide * 500.0;
    // (Its rim: what is told of a crater is how wide it is across, km; a lake's is round it, by its size.)
    let (rim, shore) = (s.great * 500.0, sums::sqrt(s.great.max(0.0) / PI) * 1_000.0);
    match s.kind {
        Kind::Burning => (3.0, [8_000.0f64.max(0.6 * half), 20_000.0f64.max(1.6 * half)]),
        Kind::Volcano => (2.0, [10_000.0f64.max(0.5 * half), 40_000.0]),
        Kind::Peak => (2.5, [10_000.0, 58_000.0]),
        Kind::Caldera | Kind::Crater => (1.0, [rim, rim + 1_500.0f64.max(0.15 * rim)]),
        // (Hundreds of km wide: one stands in it, or by it, and sees nothing of it.)
        Kind::Basin => (0.0, [rim, 1.1 * rim]),
        Kind::Canyon => (3.0, [300.0, 6_000.0]),
        Kind::Fjord => (3.0, [500.0, 12_000.0]),
        // (Its mountains, from the lower land before them.)
        Kind::Glacier => (2.0, [2_000.0, 35_000.0]),
        Kind::Delta => (0.5, [0.0, rim]),
        Kind::Lake => (1.5, [0.6 * shore, 1.8 * shore]),
        Kind::SaltLake | Kind::FrozenLake => (1.0, [0.6 * shore, 1.8 * shore]),
        Kind::SaltFlat => (1.0, [0.4 * shore, 1.2 * shore]),
        Kind::Springs => (1.0, [200.0, 2_000.0]),
    }
}
/// Whether a cover is one to stand deep in: its beauty near.
fn deep(q: QuickBiome) -> bool {
    use QuickBiome as Q;
    matches!(q, Q::Taiga | Q::Woods | Q::Jungle | Q::EvergreenForest | Q::TemperateRainforest | Q::HeathAndMoor | Q::TussockMoor)
}
/// The place so far from another, m, so far round it, radians.
fn off(at: V3, round: f64, far: f64, radius: f64) -> V3 {
    let ((s, c), (a, b), (east, north)) = (sums::sin_cos(far / radius), sums::sin_cos(round), across_at(at));
    unit(core::array::from_fn(|k| at[k] * c + (east[k] * b + north[k] * a) * s))
}

/// A place tried: where, facing which way, radians, what its view is by its measure, and what it is worth with all else there, its spot, how steep its own ground is.
#[derive(Clone, Copy)]
struct Tried {
    up: V3,
    /// The sight it is before; none: whatever shows from it.
    to: Option<V3>,
    facing: f64,
    shows: f64,
    worth: f64,
    here: Spot,
    flat: f64,
}
/// Where a gate is let stand: off what burns, and in its cover alone where it is kept to one.
struct Let<'a> {
    places: &'a Places<'a>,
    cold: &'a dyn Fn(V3) -> bool,
    only: Option<QuickBiome>,
}
impl Let<'_> {
    fn good(&self, d: V3, s: &Spot) -> bool {
        s.able() && self.only.is_none_or(|q| self.places.quick(s) == q) && (self.cold)(d)
    }
}

pub(super) fn why(f: impl Fn() -> String) {
    if std::env::var_os("STARGATE_WHY").is_some() {
        static FROM: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        eprintln!("{:.0}\t{}", FROM.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() * 1000.0, f());
    }
}
impl<'a> Trodden<'a> {
    /// A gate's place, by its seed: before a sight, in its cover, or anywhere. Its facing is `turned`'s.
    pub(super) fn chosen(&mut self, land: &mut Land<'a>, places: &Places<'_>, seed: u32, cold: &dyn Fn(V3) -> bool) -> (Place, bool) {
        let mut random = Stream::new(seed, STREAM);
        let how = random.share();
        why(|| format!("seed {seed} {how:.2}"));
        // (A world of the show keeps the cover it is known by: a sight is looked for within it.)
        if canon_of(seed).is_some() {
            let known = places.draw(seed, cold, Some(self));
            return self.before_a_sight(land, &mut random, &Let { places, cold, only: Some(known.quick) }).unwrap_or((known, false));
        }
        let found = if how < SIGHT {
            self.before_a_sight(land, &mut random, &Let { places, cold, only: None })
        } else if how < COVER {
            places.draw_in(seed, &deep, cold, Some(self)).map(|p| (p, false))
        } else {
            None
        };
        found.unwrap_or_else(|| (places.draw(seed, cold, Some(self)), false))
    }
    fn before_a_sight(&mut self, land: &mut Land<'a>, random: &mut Stream, by: &Let<'_>) -> Option<(Place, bool)> {
        if by.places.make_do() {
            return None;
        }
        let there = self.sights();
        // (Each likelier by its kind, the greatest of it the likeliest.)
        let mut nth = 0;
        let mut likely: Vec<f64> = Vec::with_capacity(there.len());
        for (k, s) in there.iter().enumerate() {
            nth = if k > 0 && there[k - 1].kind == s.kind { nth + 1 } else { 0 };
            likely.push(seen_from(s).0 / f64::from(1 + nth));
        }
        why(|| format!("  sights {}", there.len()));
        let (mut best, mut tried): (Option<Tried>, usize) = (None, 0);
        for k in 0..=LOOKED {
            let mut pick = random.share() * likely.iter().fold(0.0, |s, w| s + w);
            let of = likely.iter().position(|w| {
                pick -= w;
                *w > 0.0 && pick < 0.0
            });
            let of = of.or_else(|| likely.iter().rposition(|w| *w > 0.0)).filter(|_| k < LOOKED && tried < SIGHTS);
            if let Some(of) = of {
                likely[of] = 0.0;
            }
            // (No sight left that shows: by the highest land there is.)
            // (Of the peaks, the one drawn alone, where its summit is: each is long to look for.)
            let mut shown: Vec<Sight> = there.iter().filter(|s| s.kind != Kind::Peak).copied().collect();
            let (sides, to) = match of {
                Some(of) if !self.fit(random, by, &there[of]) => continue,
                Some(of) => {
                    let sight = self.summit_of(land, &there[of]);
                    shown.extend((sight.kind == Kind::Peak).then_some(sight));
                    (round(random, &sight, WAYS, self.world().globe.radius), Some(sight.at))
                }
                None => (by_the_high(random, by.places), None),
            };
            tried += 1;
            why(|| format!("  {}", of.map_or("High".into(), |of| format!("{:?} great {:.0} wide {:.0}", there[of].kind, there[of].great, there[of].wide))));
            if let Some(found) = self.best_of(land, (&sides, to), by, &shown)
                && best.is_none_or(|b| found.worth > b.worth)
            {
                best = Some(found);
            }
            if of.is_none() || best.is_some_and(|b| b.shows >= if tried < SIGHTS { FINE } else { ENOUGH }) {
                break;
            }
        }
        best.map(|b| (by.places.stands_at(b.up, &b.here, b.flat, b.facing), b.to.is_some()))
    }
    /// A sight where its summit stands, looked for from over it.
    fn summit_of(&mut self, land: &mut Land<'a>, sight: &Sight) -> Sight {
        self.faces(sight.at, 0.0);
        land.coarsely(true);
        summit(self.world(), land, sight)
    }
    /// Whether the map alone has ground a gate may stand on round a sight, on some sides of it.
    fn fit(&self, random: &mut Stream, by: &Let<'_>, sight: &Sight) -> bool {
        let sides = round(random, sight, 8, self.world().globe.radius);
        let fit = |side: &&Vec<V3>| by.places.gentle(side, &[Some(0.0); 8], &|d, s| by.good(d, s)).iter().flatten().any(|f| f.1 <= NEARLY);
        sides.iter().filter(fit).count() >= FIT
    }
    /// The best place of these, one a side, its own ground level there.
    fn best_of(&mut self, land: &mut Land<'a>, (sides, to): (&[Vec<V3>], Option<V3>), by: &Let<'_>, there: &[Sight]) -> Option<Tried> {
        let good = |d: V3, s: &Spot| by.good(d, s);
        land.coarsely(true);
        let mut tried: Vec<Tried> = Vec::with_capacity(sides.len());
        for side in sides {
            // (By the map alone first; of what is left, those on one square: that one made, no more.)
            let fit = |found: Vec<Option<(Spot, f64)>>, side: &[V3]| -> Vec<(V3, Spot, f64)> {
                found.into_iter().zip(side).filter_map(|(f, d)| f.filter(|f| f.1 <= NEARLY).map(|(s, flat)| (*d, s, flat))).collect()
            };
            let side: Vec<V3> = fit(by.places.gentle(side, &vec![Some(0.0); side.len()], &good), side).into_iter().map(|f| f.0).collect();
            let leans = land.leans(self.world(), &side);
            let found = fit(by.places.gentle(&side, &leans, &good), &side).into_iter().next();
            tried.extend(found.map(|(up, here, flat)| self.seen(by, land, there, Tried { up, to, facing: 0.0, shows: 0.0, worth: 0.0, here, flat })));
        }
        // (In a wood nothing is seen.)
        tried.retain(|t| t.shows > WOODS);
        tried.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        why(|| format!("    {} tried, {} squares: {:.1?}", tried.len(), land.many(), tried.iter().map(|t| t.shows).collect::<Vec<_>>()));
        tried.truncate(AGAIN);
        let mut best: Option<Tried> = None;
        let mut level = 0;
        for t in tried {
            if level == LEVEL {
                break;
            }
            let facing = |up: V3| t.to.map_or(t.facing, |to| beside(up, to));
            let Some((up, here, flat)) = by.places.level_near(t.up, &facing, &good, self) else {
                why(|| "    no level ground".into());
                continue;
            };
            level += 1;
            self.finest_near(land);
            // (Facing as its ground was judged: `turned` looks for better.)
            let found = Tried { facing: facing(up), ..self.seen(by, land, there, Tried { up, here, flat, ..t }) };
            why(|| format!("    level {flat:.2}: shows {:.2}, was {:.2}; {} squares", found.shows, t.shows, land.many()));
            if best.is_none_or(|b| found.worth > b.worth) {
                best = Some(found);
            }
            if found.shows >= FINE {
                break;
            }
        }
        best
    }
    /// The same with what a gate there would have before it, turned the best way.
    fn seen(&mut self, by: &Let<'_>, land: &mut Land<'_>, there: &[Sight], t: Tried) -> Tried {
        let kind = if by.places.any_livable() && t.here.livable { LIVABLE } else { 0.0 } - if t.here.lit { 0.0 } else { LIT };
        // (Its cover is not read there.)
        if land.is_coarse() && Cover::Map(by.places.quick(&t.here)).wooded() >= WOODED {
            return Tried { shows: WOODS, worth: WOODS + kind, ..t };
        }
        // (Towards its sight, or all round.)
        let facing = t.to.map_or(0.0, |to| beside(t.up, to));
        self.faces(t.up, facing);
        land.moved();
        let Some(round) = Panorama::new(self.world(), land, there, if t.to.is_some() { TOWARDS } else { ROUND }) else { return Tried { shows: f64::MIN, worth: f64::MIN, ..t } };
        let one = |out: f64| (out, score(&round.view(out).parts));
        let (out, best) = if t.to.is_some() { one(0.0) } else { round.ways().map(one).fold((0.0, f64::MIN), |b, w| if w.1 > b.1 { w } else { b }) };
        why(|| format!("      parts {:.1?} {:?}", round.view(out).parts, round.view(out).sight));
        Tried { facing: facing - out, shows: best, worth: best + kind, ..t }
    }
}
/// Which way a gate at `up` faces to have a sight a little to one side, radians.
fn beside(up: V3, sight: V3) -> f64 {
    facing_to(up, sight) - ASIDE.to_radians()
}
/// So many ways on each side of a sight, as far off as one sees it best from.
fn round(random: &mut Stream, sight: &Sight, many: usize, radius: f64) -> Vec<Vec<V3>> {
    let (_, [near, far]) = seen_from(sight);
    let (from, apart) = (random.share(), (2.0 * PI / PLACES as f64).min(2.0 * APART / (near + far)));
    let mut way = |k: usize| off(sight.at, 2.0 * PI * from + apart * (k as f64 + random.share()), near + (far - near) * random.share(), radius);
    (0..PLACES).map(|k| (0..many).map(|_| way(k)).collect()).collect()
}
/// Ways to look at in regions with something high by them.
fn by_the_high(random: &mut Stream, places: &Places<'_>) -> Vec<Vec<V3>> {
    let weights = places.by_heights();
    (0..REGIONS).flat_map(|_| places.some_in(random, &weights, WAYS * IN_EACH).chunks(WAYS).map(<[V3]>::to_vec).collect::<Vec<_>>()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A place so far off a sight is so far off it, whichever way round, by its planet's own ground.
    #[test]
    fn a_place_is_as_far_from_its_sight_as_asked() {
        let (at, radius) = (unit([0.3, 0.8, -0.5]), 6_371_000.0);
        for k in 0..12 {
            let d = off(at, f64::from(k) * 0.5, 20_000.0, radius);
            let far = crate::map::ways::angle(at, d) * radius;
            assert!((far - 20_000.0).abs() < 1.0, "{far}");
        }
    }
}
