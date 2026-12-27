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
use crate::map::place::{Placed as Place, Places, Spot};
use crate::map::ways::{V3, unit};
use crate::numbers::covers::Cover;
use crate::tiles::sights::{Kind, Sight};

/// How many gates in all have a sight, and how many that or their own cover: the rest stand anywhere.
const SIGHT: f64 = 0.7;
const COVER: f64 = 0.9;
/// Its own stream, apart from the one its place anywhere is drawn on.
const STREAM: u32 = 2931;
/// So many sights are tried, so many places round each, so many tries each at how far off it; then the best of them again on the finest squares.
const TRIED: usize = 3;
const PLACES: usize = 12;
const TRIES: usize = 10;
/// (No more than so many of them, so many on level ground.)
const AGAIN: usize = 7;
const LEVEL: usize = 2;
/// How far round a place level ground is looked for, m: its view stays much the same.
const ROUND: f64 = 1_500.0;
/// A view as fine as this stands at once; none under the other: today's draw then.
const FINE: f64 = 6.0;
const ENOUGH: f64 = 4.0;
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

/// A place tried: where, what its view is worth there, its spot.
#[derive(Clone, Copy)]
struct Tried {
    up: V3,
    worth: f64,
    here: Spot,
    flat: f64,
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
            return self.before_a_sight(places, &mut random, cold, Some(known.quick)).unwrap_or(known);
        }
        let found = if how < SIGHT {
            self.before_a_sight(places, &mut random, cold, None)
        } else if how < COVER {
            places.draw_in(seed, &deep, cold, Some(self))
        } else {
            None
        };
        found.unwrap_or_else(|| places.draw(seed, cold, Some(self)))
    }
    fn before_a_sight(&mut self, places: &Places<'_>, random: &mut Stream, cold: &dyn Fn(V3) -> bool, only: Option<QuickBiome>) -> Option<Place> {
        if places.make_do() {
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
        for _ in 0..TRIED.min(there.len()) {
            let mut pick = random.share() * likely.iter().fold(0.0, |s, w| s + w);
            let of = likely.iter().position(|w| {
                pick -= w;
                *w > 0.0 && pick < 0.0
            });
            let Some(of) = of.or_else(|| likely.iter().rposition(|w| *w > 0.0)) else { break };
            likely[of] = 0.0;
            if let Some(found) = self.round(places, random, cold, (&there, of), only)
                && best.is_none_or(|b| found.worth > b.worth)
            {
                best = Some(found);
            }
            if best.is_some_and(|b| b.worth >= FINE) {
                break;
            }
        }
        best.filter(|b| b.worth >= ENOUGH).map(|b| places.stands_at(b.up, &b.here, b.flat, random.share() * 2.0 * PI))
    }
    /// The best place round a sight, its own ground level there.
    fn round(&mut self, places: &Places<'_>, random: &mut Stream, cold: &dyn Fn(V3) -> bool, (there, of): (&[Sight], usize), only: Option<QuickBiome>) -> Option<Tried> {
        let (mut land, radius) = (self.coarsely(), self.world().globe.radius);
        // (Its summit looked for from over it.)
        self.faces(there[of].at, 0.0);
        let sight = summit(self.world(), &mut land, &there[of]);
        let (_, [near, far]) = seen_from(&sight);
        let good = |d: V3, s: &Spot| s.able() && only.is_none_or(|q| places.quick(s) == q) && cold(d);
        let from = random.share();
        let mut tried: Vec<Tried> = Vec::with_capacity(PLACES);
        for k in 0..PLACES {
            let round = 2.0 * PI * (k as f64 + from) / PLACES as f64;
            // (Every place draws as often, found or not: the next ones stay where they are.)
            let ways: [f64; TRIES] = core::array::from_fn(|_| near + (far - near) * random.share());
            let Some((up, here)) = ways.into_iter().map(|w| off(sight.at, round, w, radius)).map(|d| (d, places.spot(d))).find(|(d, s)| good(*d, s)) else { continue };
            tried.push(Tried { up, worth: self.worth(places, &mut land, there, up, &here), here, flat: here.flat });
        }
        why(|| format!("  {:?} great {:.0} wide {:.0}: {} tried, worth {:.2?}", sight.kind, sight.great, sight.wide, tried.len(), tried.iter().map(|t| t.worth).collect::<Vec<_>>()));
        tried.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        tried.truncate(AGAIN);
        let mut land = self.finest_near();
        let (mut best, mut level): (Option<Tried>, usize) = (None, 0);
        for t in tried {
            if level == LEVEL {
                break;
            }
            let Some((up, here, flat)) = places.level_near(random, t.up, ROUND, &good, self) else {
                why(|| "    no level ground".into());
                continue;
            };
            let worth = self.worth(places, &mut land, there, up, &here);
            level += 1;
            why(|| format!("    level {flat:.2}: worth {worth:.2}, was {:.2}", t.worth));
            if best.is_none_or(|b| worth > b.worth) {
                best = Some(Tried { up, worth, here, flat });
            }
        }
        best
    }
    /// What a gate there would have before it, turned the best way.
    fn worth(&mut self, places: &Places<'_>, land: &mut Land<'_>, there: &[Sight], up: V3, here: &Spot) -> f64 {
        let kind = if places.any_livable() && here.livable { LIVABLE } else { 0.0 } - if here.lit { 0.0 } else { LIT };
        self.faces(up, 0.0);
        land.moved();
        let Some(round) = Panorama::new(self.world(), land, there, None) else { return f64::MIN };
        // (Its cover is not read there: a wood would shut it in.)
        let woods = if land.is_coarse() && Cover::Map(places.quick(here)).wooded() >= WOODED { WOODS } else { 0.0 };
        kind - woods + round.ways().map(|out| score(&round.view(out).parts)).fold(f64::MIN, f64::max)
    }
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
