//! Where a gate is put so that one comes out of it before something worth seeing (docs/rust-plan/29-where-gates-stand.md, GP3): 7 gates in 10 before one of their
//! world's sights, 2 in 10 deep in its woods, jungles and moors, 1 in 10 anywhere. A sight drawn, places tried round it, their views told by the land's coarser squares,
//! the best few again on the finest, where its ground is level. Nothing of the land is changed for it.
use base::sums;
use core::f64::consts::PI;
use rules::canon::canon_of;
use base::stream::Stream;

use super::trodden::Trodden;
use super::view::{Land, Panorama, WOODED, score, summit};
use crate::map::covers::QuickBiome;
use crate::map::fire::across_at;
use crate::map::place::{Finest, Placed as Place, Places, Spot};
use crate::map::ways::{V3, unit};
use crate::numbers::covers::Cover;
use crate::tiles::sights::{Kind, Sight};

/// How many gates in all have a sight, and how many that or their own cover: the rest stand anywhere.
const SIGHT: f64 = 0.7;
const COVER: f64 = 0.9;
/// Its own stream, apart from the one its place anywhere is drawn on.
const STREAM: u32 = 2931;
/// So many sights are tried at most, so many places round each, the first good one of so many ways looked at on its own side of it.
const SIGHTS: usize = 4;
const PLACES: usize = 12;
const WAYS: usize = 32;
/// Then so many of the best of them at most again on the finest squares, till so many are on level ground.
const AGAIN: usize = 5;
const LEVEL: usize = 2;
/// How steep a place's own ground may be told by the coarser squares, degrees: level ground may be near it still.
const NEARLY: f64 = 1.3;
/// Where no sight shows: so many regions with something high by them, so many places in each.
const REGIONS: usize = 4;
const IN_EACH: usize = 3;
/// A view as fine as this stands at once; one under the other, the next sight is tried (`score`).
const FINE: f64 = 5.0;
const ENOUGH: f64 = 2.75;
/// What it is worth, by a view's measure, that people can live there, where they can anywhere; that a sun that never moves lights it.
const LIVABLE: f64 = 1.0;
const LIT: f64 = 2.0;
/// What it is worth less in a wood, looked at coarsely.
const WOODS: f64 = 3.0;

/// How much rather a sight of a kind is drawn: the rarer and the more striking, the likelier; and from how near to how far of it one sees it best, m, by its half width.
fn seen_from(s: &Sight) -> (f64, [f64; 2]) {
    let half = s.wide * 500.0;
    // (Its rim: what is told of a crater is how wide it is across, km; a lake's is round it, by its size.)
    let (rim, shore) = (s.great * 500.0, sums::sqrt(s.great.max(0.0) / PI) * 1_000.0);
    match s.kind {
        Kind::Burning => (3.0, [8_000.0f64.max(0.6 * half), 20_000.0f64.max(1.6 * half)]),
        Kind::Volcano => (2.0, [10_000.0f64.max(0.5 * half), 40_000.0]),
        Kind::Peak => (2.5, [10_000.0, 58_000.0]),
        Kind::Caldera | Kind::Crater => (2.0, [rim, rim + 1_500.0f64.max(0.15 * rim)]),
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
        Kind::Springs => (2.0, [200.0, 2_000.0]),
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

fn why(f: impl Fn() -> String) {
    if std::env::var_os("STARGATE_WHY").is_some() {
        eprintln!("{}", f());
    }
}
impl Trodden<'_> {
    /// A gate's place, by its seed: before a sight, in its cover, or anywhere. Its facing is `turned`'s.
    pub(super) fn chosen(&mut self, places: &Places<'_>, seed: u32, cold: &dyn Fn(V3) -> bool) -> Place {
        let mut random = Stream::new(seed, STREAM);
        let how = random.share();
        // (A world of the show keeps the cover it is known by: a sight is looked for within it.)
        if canon_of(seed).is_some() {
            let known = places.draw(seed, cold, Some(self));
            return self.before_a_sight(&mut random, &Let { places, cold, only: Some(known.quick) }).unwrap_or(known);
        }
        let found = if how < SIGHT {
            self.before_a_sight(&mut random, &Let { places, cold, only: None })
        } else if how < COVER {
            places.draw_in(seed, &deep, cold, Some(self))
        } else {
            None
        };
        found.unwrap_or_else(|| places.draw(seed, cold, Some(self)))
    }
    fn before_a_sight(&mut self, random: &mut Stream, by: &Let<'_>) -> Option<Place> {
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
        let mut best: Option<Tried> = None;
        for k in 0..=SIGHTS {
            let mut pick = random.share() * likely.iter().fold(0.0, |s, w| s + w);
            let of = likely.iter().position(|w| {
                pick -= w;
                *w > 0.0 && pick < 0.0
            });
            let of = of.or_else(|| likely.iter().rposition(|w| *w > 0.0)).filter(|_| k < SIGHTS);
            if let Some(of) = of {
                likely[of] = 0.0;
            }
            // (No sight left that shows: by the highest land there is.)
            let sides = match of {
                Some(of) => self.sides(random, &there[of]),
                None => by_the_high(random, by.places),
            };
            why(|| format!("  {}", of.map_or("High".into(), |of| format!("{:?} great {:.0} wide {:.0}", there[of].kind, there[of].great, there[of].wide))));
            if let Some(found) = self.best_of(&sides, by, &there)
                && best.is_none_or(|b| found.worth > b.worth)
            {
                best = Some(found);
            }
            if of.is_none() || best.is_some_and(|b| b.shows >= if k + 1 < SIGHTS { FINE } else { ENOUGH }) {
                break;
            }
        }
        best.map(|b| by.places.stands_at(b.up, &b.here, b.flat, b.facing))
    }
    /// Ways to look at round a sight, side after side of it, as far as one sees it best from.
    fn sides(&mut self, random: &mut Stream, sight: &Sight) -> Vec<Vec<V3>> {
        let radius = self.world().globe.radius;
        // (Its summit looked for from over it.)
        self.faces(sight.at, 0.0);
        let sight = summit(self.world(), &mut self.coarsely(), sight);
        let (_, [near, far]) = seen_from(&sight);
        let mut way = |k: usize| off(sight.at, 2.0 * PI * (k as f64 + random.share()) / PLACES as f64, near + (far - near) * random.share(), radius);
        (0..PLACES).map(|k| (0..WAYS).map(|_| way(k)).collect()).collect()
    }
    /// The best place of these, one a side, its own ground level there.
    fn best_of(&mut self, sides: &[Vec<V3>], by: &Let<'_>, there: &[Sight]) -> Option<Tried> {
        let good = |d: V3, s: &Spot| by.good(d, s);
        let mut land = self.coarsely();
        let mut tried: Vec<Tried> = Vec::with_capacity(sides.len());
        for side in sides {
            let leans = land.leans(self.world(), side);
            let found = by.places.gentle(side, &leans, &good).into_iter().zip(side).find_map(|(f, d)| f.filter(|f| f.1 <= NEARLY).map(|(s, flat)| (*d, s, flat)));
            tried.extend(found.map(|(up, here, flat)| self.seen(by, &mut land, there, Tried { up, facing: 0.0, shows: 0.0, worth: 0.0, here, flat })));
        }
        tried.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        why(|| format!("    {} tried: {:.1?}", tried.len(), tried.iter().map(|t| t.shows).collect::<Vec<_>>()));
        tried.truncate(AGAIN);
        let mut land = self.finest_near();
        let mut best: Option<Tried> = None;
        let mut level = 0;
        for t in tried {
            if level == LEVEL {
                break;
            }
            let Some((up, here, flat)) = by.places.level_near(t.up, t.facing, &good, self) else {
                why(|| "    no level ground".into());
                continue;
            };
            level += 1;
            // (Facing as its ground was judged: `turned` looks for better.)
            let found = Tried { facing: t.facing, ..self.seen(by, &mut land, there, Tried { up, here, flat, ..t }) };
            why(|| format!("    level {flat:.2}: shows {:.2}, was {:.2}; {} squares", found.shows, t.shows, self.made()));
            if best.is_none_or(|b| found.worth > b.worth) {
                best = Some(found);
            }
        }
        best
    }
    /// The same with what a gate there would have before it, turned the best way.
    fn seen(&mut self, by: &Let<'_>, land: &mut Land<'_>, there: &[Sight], t: Tried) -> Tried {
        let kind = if by.places.any_livable() && t.here.livable { LIVABLE } else { 0.0 } - if t.here.lit { 0.0 } else { LIT };
        self.faces(t.up, 0.0);
        land.moved();
        let Some(round) = Panorama::new(self.world(), land, there, None) else { return Tried { shows: f64::MIN, worth: f64::MIN, ..t } };
        // (Its cover is not read there: a wood would shut it in.)
        let woods = if land.is_coarse() && Cover::Map(by.places.quick(&t.here)).wooded() >= WOODED { WOODS } else { 0.0 };
        let (out, best) = round.ways().map(|out| (out, score(&round.view(out).parts))).fold((0.0, f64::MIN), |b, w| if w.1 > b.1 { w } else { b });
        Tried { facing: -out, shows: best - woods, worth: best - woods + kind, ..t }
    }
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
