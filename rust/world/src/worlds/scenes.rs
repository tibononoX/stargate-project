//! Where a gate is put so that one comes out of it before something worth seeing (docs/rust-plan/29-where-gates-stand.md, GP3): 7 gates in 10 before one of their
//! world's sights, 2 in 10 deep in its woods, jungles and moors, 1 in 10 anywhere. A sight drawn, places tried round it, their views told by the land's coarser squares,
//! the best few again on the finest, where its ground is level. Nothing of the land is changed for it.
use core::f64::consts::PI;

use base::stream::Stream;
use base::sums;
use rules::canon::canon_of;

use super::hollows::Hollow;
use super::trodden::Trodden;
use super::view::{Land, Panorama, ROUND, Rays, WIDE, WOODED, facing_to, score, summit};
use crate::glade::{long, short};
use crate::map::covers::QuickBiome;
use crate::map::fire::across_at;
use crate::map::own::FLAT;
use crate::map::place::{Placed as Place, Places, Spot};
use crate::map::ways::{V3, unit};
use crate::numbers::covers::Cover;
use crate::tiles::sights::{Kind, Sight};

/// How many gates in all have a sight, and how many that or their own cover: the rest stand anywhere.
const SIGHT: f64 = 0.7;
const COVER: f64 = 0.9;
/// Of those with a sight, how many have a jungle or a forest for it, where their world has one (the owner, 2026-12-27: "jungle or dense forest spawn can also be considered as a
/// great sight"): a glade is always open before those.
const WOODED_ONES: f64 = 0.15;
/// Its own stream, apart from the one its place anywhere is drawn on.
const STREAM: u32 = 2931;
/// So many sights at most are looked at for ground a gate may stand on, by the map alone; so many of those that have some are tried, on so many sides of them at least; so many places round each, the first good one of so many ways looked at on its own side of it.
const SIGHTS: usize = 4;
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
const AGAIN: usize = 8;
const LEVEL: usize = 3;
/// How steep a place's own ground may be told by the coarser squares, degrees: level ground may be near it still.
const NEARLY: f64 = 1.3;
/// Under a range like a wall, or where no other sight shows: so many regions with something high by them, so many places in each; how much rather that is drawn than
/// another sight (`seen_from`).
const REGIONS: usize = 3;
const IN_EACH: usize = 4;
/// A region is read at so many places a side, so far apart, m; what stands within so many of them of a place is before it; so steep at the most as told there, rise over
/// run: past it a wall closes the view; and the places tried no nearer each other than so many.
const SIDE: i32 = 27;
const STEP: f64 = 6_000.0;
const BEFORE: i32 = 5;
const WALL: f64 = 0.3;
const SPREAD: i32 = 2;
const RANGE: f64 = 5.0;
/// Within the mountains themselves (the owner, 2026-12-27: "Don't forget about canyons, valleys between mountains etc"): how much rather that is drawn; so many of their squares are
/// looked through, one with a canyon in it so much rather.
const AMONG: f64 = 5.0;
const SQUARES: usize = 16;
const CANYON: f64 = 8.0;
/// So many of their valleys and drops at most are gone to, those that show the most by their squares first, till so many have level ground.
const VISITED: usize = 10;
const LOOKED_FROM: usize = 5;
/// A view as fine as this stands at once; one under the other, the highest land and the valleys are tried too, so many times in all (`score`): a gate may take 5 s to place
/// (the owner, 2026-12-27: "focus on great views").
const FINE: f64 = 5.5;
const ENOUGH: f64 = 4.5;
const LAST: usize = 3;
/// So many of the best places found are turned each its best way, the one that shows the most then taken: level ground does not lie every way.
const TURNED: usize = 5;
/// What it is worth, by a view's measure, that people can live there, where they can anywhere; that a sun that never moves lights it.
const LIVABLE: f64 = 1.0;
const LIT: f64 = 2.0;
/// What a view is worth that a wood closes every way; how much less one is worth in a wood, looked at coarsely, where its trees are not told: they hide what is low past its
/// glade.
const WOODS: f64 = -2.0;
const IN_WOODS: f64 = 1.0;
/// The stream a gate's glade is drawn on; how many of those that stand deep in their cover have one.
const GLADES: u32 = 2932;
const OPEN: f64 = 0.5;

/// How much rather a sight of a kind is drawn: the rarer and the more striking, the likelier; and from how near to how far of it one sees it best, m, by its half width.
fn seen_from(s: &Sight) -> (f64, [f64; 2]) {
    let half = s.wide * 500.0;
    // (Its rim: what is told of a crater is how wide it is across, km; a lake's is round it, by its size.)
    let (rim, shore) = (s.great * 500.0, sums::sqrt(s.great.max(0.0) / PI) * 1_000.0);
    match s.kind {
        Kind::Burning => (3.0, [8_000.0f64.max(0.6 * half), 20_000.0f64.max(1.6 * half)]),
        Kind::Volcano => (2.0, [10_000.0f64.max(0.5 * half), 35_000.0]),
        Kind::Peak => (2.5, [8_000.0, 35_000.0]),
        Kind::Caldera | Kind::Crater => (1.0, [rim, rim + 1_500.0f64.max(0.15 * rim)]),
        // (Hundreds of km wide: one stands in it, or by it, and sees nothing of it.)
        Kind::Basin => (0.0, [rim, 1.1 * rim]),
        Kind::Canyon => (1.0, [300.0, 3_000.0]),
        Kind::Fjord => (3.0, [500.0, 12_000.0]),
        // (Its mountains, from the lower land before them.)
        Kind::Glacier => (2.0, [2_000.0, 35_000.0]),
        Kind::Delta => (0.0, [0.0, rim]),
        Kind::Lake => (1.5, [0.6 * shore, 1.8 * shore]),
        Kind::SaltLake | Kind::FrozenLake => (0.5, [0.6 * shore, 1.8 * shore]),
        // (Plains as any other, to the eye, as a delta and springs are: what they are shows from over them.)
        Kind::SaltFlat => (0.0, [0.4 * shore, 1.2 * shore]),
        Kind::Springs => (0.0, [200.0, 2_000.0]),
        Kind::Cave => (0.0, [50.0, 500.0]),
    }
}
/// Whether a cover is one to stand deep in: its beauty near.
fn deep(q: QuickBiome) -> bool {
    use QuickBiome as Q;
    matches!(q, Q::Taiga | Q::Woods | Q::Jungle | Q::EvergreenForest | Q::TemperateRainforest | Q::HeathAndMoor | Q::TussockMoor)
}
/// Whether it is a wood, dense, a sight of its own.
fn wood(q: QuickBiome) -> bool {
    use QuickBiome as Q;
    matches!(q, Q::Taiga | Q::Woods | Q::Jungle | Q::EvergreenForest | Q::TemperateRainforest)
}
/// The place so far from another, m, so far round it, radians.
pub(super) fn off(at: V3, round: f64, far: f64, radius: f64) -> V3 {
    let ((s, c), (a, b), (east, north)) = (sums::sin_cos(far / radius), sums::sin_cos(round), across_at(at));
    unit(core::array::from_fn(|k| at[k] * c + (east[k] * b + north[k] * a) * s))
}

/// A place tried: where, facing which way, radians, what its view is by its measure, and what it is worth with all else there, its spot, how steep its own ground is.
#[derive(Clone, Copy)]
struct Tried {
    up: V3,
    /// The sight it is before; none: whatever shows from it.
    to: Option<V3>,
    /// That sight, if it is a peak: where its summit stands.
    peak: Option<Sight>,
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
    /// How long a glade opens the wood before it, if it stands in one, m.
    glade: f64,
}
/// Where a gate is put: its place; whether it is before a sight already; how long a glade may open the wood before it, m (0: none), and how long one it has in any case.
pub(super) struct Put {
    pub place: Place,
    pub before: bool,
    pub glade: [f64; 2],
    /// What it is worth but for its view; the peak it is before.
    pub kind: f64,
    pub peak: Option<Sight>,
}
impl Let<'_> {
    fn good(&self, d: V3, s: &Spot) -> bool {
        s.able() && self.only.is_none_or(|q| self.places.quick(s) == q) && (self.cold)(d)
    }
}

impl<'a> Trodden<'a> {
    /// A gate's place, by its seed: before a sight, in its cover, or anywhere; the best few of those before one. Their facing is `turned`'s. Never none.
    pub(super) fn chosen(&mut self, land: &mut Land<'a>, places: &Places<'_>, seed: u32, cold: &dyn Fn(V3) -> bool) -> Vec<Put> {
        let mut random = Stream::new(seed, STREAM);
        let how = random.share();
        let mut glades = Stream::new(seed, GLADES);
        let (share, open, wooded) = (glades.share(), glades.share() < OPEN, glades.share() < WOODED_ONES);
        let (glade, closed) = ([long(share), short(share)], [0.0; 2]);
        let deep_in = if open { glade } else { closed };
        let put = |place: Place, glade: [f64; 2]| vec![Put { place, before: false, glade, kind: 0.0, peak: None }];
        let all = |found: Vec<Tried>| -> Option<Vec<Put>> {
            let one = |b: &Tried| Put { place: places.stands_at(b.up, &b.here, b.flat, b.facing), before: b.to.is_some(), glade, kind: b.worth - b.shows, peak: b.peak };
            Some(found.iter().map(one).collect()).filter(|f: &Vec<Put>| !f.is_empty())
        };
        // (A world of the show keeps the cover it is known by: a sight is looked for within it.)
        if canon_of(seed).is_some() {
            let known = places.draw(seed, cold, Some(self));
            return all(self.before_a_sight(land, &mut random, &Let { places, cold, only: Some(known.quick), glade: glade[0] })).unwrap_or_else(|| put(known, deep_in));
        }
        let in_wood = if how < SIGHT && wooded { places.draw_in(seed, &wood, cold, Some(self)).filter(|p| p.flat <= FLAT) } else { None };
        let found = if let Some(place) = in_wood {
            Some(put(place, glade))
        } else if how < SIGHT {
            all(self.before_a_sight(land, &mut random, &Let { places, cold, only: None, glade: glade[0] }))
        } else if how < COVER {
            places.draw_in(seed, &deep, cold, Some(self)).filter(|p| p.flat <= FLAT).map(|p| put(p, deep_in))
        } else {
            None
        };
        found.unwrap_or_else(|| put(places.draw(seed, cold, Some(self)), closed))
    }
    fn before_a_sight(&mut self, land: &mut Land<'a>, random: &mut Stream, by: &Let<'_>) -> Vec<Tried> {
        if by.places.make_do() {
            return Vec::new();
        }
        let there = self.sights();
        // (Each likelier by its kind, the greatest of it the likeliest.)
        let mut nth = 0;
        let mut likely: Vec<f64> = Vec::with_capacity(there.len());
        for (k, s) in there.iter().enumerate() {
            nth = if k > 0 && there[k - 1].kind == s.kind { nth + 1 } else { 0 };
            likely.push(seen_from(s).0 / f64::from(1 + nth));
        }
        // (The last: by the highest land there is.)
        likely.push(RANGE);
        // (And in the valleys and over the drops of its mountains.)
        likely.push(AMONG);
        let (mut all, mut tried): (Vec<Tried>, usize) = (Vec::new(), 0);
        let enough = |all: &[Tried], tried: usize| all.iter().any(|b| b.shows >= if tried < SIGHTS { FINE } else { ENOUGH });
        for k in 0..LOOKED + LAST {
            let mut pick = random.share() * likely.iter().fold(0.0, |s, w| s + w);
            let of = likely.iter().position(|w| {
                pick -= w;
                *w > 0.0 && pick < 0.0
            });
            let of = of.or_else(|| likely.iter().rposition(|w| *w > 0.0)).filter(|_| k < LOOKED && tried < SIGHTS);
            let Some(of) = of.or_else(|| (there.len()..likely.len()).rev().find(|w| likely[*w] > 0.0)) else { break };
            if of > there.len() {
                likely[of] = 0.0;
                tried += 1;
                all.extend(self.among_the_high(land, random, by, &there));
                if enough(&all, tried) {
                    break;
                }
                continue;
            }
            // (The highest land is looked for twice.)
            likely[of] = if of == there.len() && likely[of] >= RANGE { RANGE / 2.0 } else { 0.0 };
            // (Of the peaks, the one drawn alone, where its summit is: each is long to look for.)
            let mut shown: Vec<Sight> = there.iter().filter(|s| s.kind != Kind::Peak).copied().collect();
            let mut peak = None;
            let (sides, to) = match there.get(of) {
                Some(s) if !self.fit(random, by, s) => continue,
                Some(s) => {
                    let sight = self.summit_of(land, s);
                    peak = (sight.kind == Kind::Peak).then_some(sight);
                    shown.extend(peak);
                    (round(random, &sight, WAYS, self.world().globe.radius), Some(sight.at))
                }
                None => (self.under_the_high(land, random, by), None),
            };
            tried += 1;
            all.extend(self.best_of(land, (&sides, to), by, &shown).into_iter().map(|t| Tried { peak, ..t }));
            if enough(&all, tried) {
                break;
            }
        }
        all.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        all.truncate(TURNED);
        all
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
    /// Ways to look at under the highest land of regions that have some: level places at the feet of what stands the highest before them, a few round each.
    fn under_the_high(&mut self, land: &mut Land<'a>, random: &mut Stream, by: &Let<'_>) -> Vec<Vec<V3>> {
        let (weights, radius) = (by.places.by_mountains(), self.world().globe.radius);
        let mut sides = Vec::with_capacity(REGIONS * IN_EACH);
        for _ in 0..REGIONS {
            let ways = region(by.places.some_in(random, &weights, 1)[0], radius);
            let high = land.heights(self.world(), &ways);
            if high.is_empty() {
                // (A small moon's land has no coarser level to read.)
                sides.extend(by.places.some_in(random, &weights, WAYS * IN_EACH).chunks(WAYS).map(<[V3]>::to_vec));
                continue;
            }
            let (leans, before) = (land.leans(self.world(), &ways), stands_before(&high, radius));
            // (Level by all that is told of it: in the mountains themselves the small land leaves no level ground.)
            let level = by.places.gentle(&ways, &leans, &|d, s| by.good(d, s));
            let mut all: Vec<usize> = (0..ways.len()).filter(|k| level[*k].is_some_and(|f| f.1 <= FLAT) && before[*k] <= WALL).collect();
            all.sort_by(|a, b| before[*b].total_cmp(&before[*a]));
            let mut taken: Vec<(i32, i32)> = Vec::with_capacity(IN_EACH);
            for k in all {
                let (x, y) = (k as i32 % SIDE, k as i32 / SIDE);
                if taken.len() == IN_EACH {
                    break;
                }
                if taken.iter().any(|t| (t.0 - x).abs().max((t.1 - y).abs()) < SPREAD) {
                    continue;
                }
                taken.push((x, y));
                let mut round = || off(ways[k], 2.0 * PI * random.share(), 0.5 * STEP * random.share(), radius);
                sides.push(std::iter::once(ways[k]).chain((1..WAYS).map(|_| round())).collect());
            }
        }
        sides
    }
    /// The places on the floors of its mountains' valleys and over their drops, as their finest squares have them.
    fn among_the_high(&mut self, land: &mut Land<'a>, random: &mut Stream, by: &Let<'_>, there: &[Sight]) -> Vec<Tried> {
        let shown: Vec<Sight> = there.iter().filter(|s| s.kind != Kind::Peak).copied().collect();
        let mapped = self.world().mapped.clone();
        let canyon = |c: usize| if mapped.plan.marks.canyon.get(c) == Some(&1) { CANYON } else { 1.0 };
        let mut all: Vec<Tried> = Vec::new();
        let squares: Vec<V3> = (0..SQUARES).map_while(|_| by.places.in_mountains(random, &canyon)).collect();
        for Hollow { at, to, .. } in self.hollows(land, &squares).into_iter().take(VISITED) {
            if all.len() == LOOKED_FROM {
                break;
            }
            let good = |d: V3, s: &Spot| s.stands && by.only.is_none_or(|q| by.places.quick(s) == q) && (by.cold)(d);
            // (Looking the way it is drawn towards, wherever it stands near it.)
            let way: V3 = core::array::from_fn(|k| to[k] - at[k]);
            let facing = |up: V3| facing_to(up, unit(core::array::from_fn(|k| up[k] + way[k])));
            let Some((up, here, flat)) = by.places.level_within(at, &facing, &good, self) else { continue };
            self.finest_near(land);
            let found = self.seen(by, land, &shown, Tried { up, to: None, peak: None, facing: 0.0, shows: 0.0, worth: 0.0, here, flat });
            all.push(Tried { facing: facing(up), ..found });
            if found.shows >= FINE {
                return all;
            }
        }
        all
    }
    /// The best places of these, one a side, their own ground level there.
    fn best_of(&mut self, land: &mut Land<'a>, (sides, to): (&[Vec<V3>], Option<V3>), by: &Let<'_>, there: &[Sight]) -> Vec<Tried> {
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
            tried.extend(found.map(|(up, here, flat)| self.seen(by, land, there, Tried { up, to, peak: None, facing: 0.0, shows: 0.0, worth: 0.0, here, flat })));
        }
        // (In a wood nothing is seen.)
        tried.retain(|t| t.shows > WOODS);
        tried.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        tried.truncate(AGAIN);
        // (Gone to one after another, some never.)
        self.ahead(tried.iter().map(|t| t.up));
        let mut all: Vec<Tried> = Vec::with_capacity(LEVEL);
        for t in tried {
            if all.len() == LEVEL {
                break;
            }
            let facing = |up: V3| t.to.map_or(t.facing, |to| beside(up, to));
            let Some((up, here, flat)) = by.places.level_near(t.up, &facing, &good, self) else {
                continue;
            };
            self.finest_near(land);
            // (Facing as its ground was judged: `turned` looks for better.)
            let found = Tried { facing: facing(up), ..self.seen(by, land, there, Tried { up, here, flat, ..t }) };
            all.push(found);
            if found.shows >= FINE {
                break;
            }
        }
        all
    }
    /// The same with what a gate there would have before it, turned the best way.
    fn seen(&mut self, by: &Let<'_>, land: &mut Land<'_>, there: &[Sight], t: Tried) -> Tried {
        let kind = if by.places.any_livable() && t.here.livable { LIVABLE } else { 0.0 } - if t.here.lit { 0.0 } else { LIT };
        // (Its cover is not read there: a glade opens it, its trees stand past that.)
        let kind = kind - if land.is_coarse() && Cover::Map(by.places.quick(&t.here)).wooded() >= WOODED { IN_WOODS } else { 0.0 };
        // (Towards its sight, or all round.)
        let facing = t.to.map_or(0.0, |to| beside(t.up, to));
        self.faces(t.up, facing);
        land.moved();
        let Some(round) = Panorama::new(self.world(), land, there, if t.to.is_some() { TOWARDS } else { ROUND }) else { return Tried { shows: f64::MIN, worth: f64::MIN, ..t } };
        let one = |out: f64| (out, score(&round.view(out, by.glade).parts));
        let (out, best) = if t.to.is_some() { one(0.0) } else { round.ways().map(one).fold((0.0, f64::MIN), |b, w| if w.1 > b.1 { w } else { b }) };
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
/// The ways of a region read as a square of places (`SIDE`, `STEP`), row by row, about its middle.
fn region(middle: V3, radius: f64) -> Vec<V3> {
    let (half, (east, north)) = (SIDE / 2, across_at(middle));
    let one = |x: i32, y: i32| {
        let (x, y) = (f64::from(x) * STEP / radius, f64::from(y) * STEP / radius);
        unit(core::array::from_fn(|k| middle[k] + east[k] * x + north[k] * y))
    };
    (-half..=half).flat_map(|y| (-half..=half).map(move |x| (x, y))).map(|(x, y)| one(x, y)).collect()
}
/// How high the land stands before each place of a region, rise over run, its planet's bend taken off: the third highest of what is near it, so that it is no lone tooth.
fn stands_before(high: &[f64], radius: f64) -> Vec<f64> {
    let at = |x: i32, y: i32| ((0..SIDE).contains(&x) && (0..SIDE).contains(&y)).then(|| (y * SIDE + x) as usize);
    let one = |x: i32, y: i32| {
        let here = at(x, y).map_or(0.0, |k| high[k]);
        let mut best = [0.0f64; 3];
        for (i, j) in (-BEFORE..=BEFORE).flat_map(|j| (-BEFORE..=BEFORE).map(move |i| (i, j))).filter(|o| *o != (0, 0)) {
            let Some(k) = at(x + i, y + j) else { continue };
            let far = STEP * sums::sqrt(f64::from(i * i + j * j));
            let rise = (high[k] - here) / far - far / (2.0 * radius);
            if rise > best[2] {
                best[2] = rise;
                best.sort_by(|a, b| b.total_cmp(a));
            }
        }
        best[2]
    };
    (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (x, y))).map(|(x, y)| one(x, y)).collect()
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
