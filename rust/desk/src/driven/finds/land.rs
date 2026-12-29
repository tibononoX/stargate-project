//! The land's own places sought (`finds`): its sights, by the list a ship tells of; a cover, a water, a ground as boots meet it, by the map's cells that may have it, then
//! by the ground itself, read as it is drawn by.
use sound::foley::Ground as Foot;
use world::map::covers::QuickBiome as Q;
use world::map::ways::{angle, face_way, laid, unit};
use world::numbers::covers::{Cover, beside, covers_of};
use world::other_world::lat_lon_on_planet;
use world::tiles::courses::{Of, courses};
use world::tiles::sights::Kind;
use world::worlds::{Here, Placed, River};

use super::{Found, LIES, Lies, Looks, Sought, V3, Water};
use crate::hud_sights;

/// So few of the ground round a place the same, and a better one is looked for.
const SAME: f64 = 0.85;
/// Two of a kind stand so far from one another at the least, m.
const APART: f64 = 3_000.0;
/// A shore is found to so many m; one stands so far from the water.
const EDGE: f64 = 2.0;
const DRY: f64 = 6.0;
/// How far inland of a shore, or off a river's edge, what grows only there is looked for, m.
const INLAND: [f64; 16] = [0.0, 1.0, 2.0, 4.0, 7.0, 11.0, 17.0, 25.0, 40.0, 60.0, 90.0, 140.0, 220.0, 350.0, 600.0, 1000.0];
/// Of a ground that lies by water, so many places round one are read, so far at the most, m: its squares are in hand by then.
const CLOSE: (usize, f64) = (48, 900.0);

/// Its latitude and longitude, as an order takes them back.
pub fn told(p: &Placed, at: V3) -> String {
    let [lat, lon] = lat_lon_on_planet(p.mapped.facts.seed, p.globe.to_map(at)).map(f64::to_degrees);
    format!("{:.6}{} {:.6}{}", lat.abs(), if lat < 0.0 { 'S' } else { 'N' }, lon.abs(), if lon < 0.0 { 'W' } else { 'E' })
}
fn size(m: f64) -> String {
    if m < 1000.0 { format!("{m:.0} m") } else { format!("{:.0} km", m / 1000.0) }
}

/// One of the sights a ship tells of, on its true ground.
pub(super) fn sight(l: &mut Looks, kinds: &[Kind], s: &Sought) -> Result<Found, String> {
    let mut all: Vec<_> = hud_sights::found(l.place).into_iter().filter(|p| kinds.contains(&p.kind)).collect();
    all.sort_by_key(|p| kinds.iter().position(|k| *k == p.kind));
    if s.nearest {
        all.sort_by(|a, b| angle(a.way, l.from).total_cmp(&angle(b.way, l.from)));
    } else if let Some(wide) = s.wide {
        let off = |p: &hud_sights::Place| (p.size * 1000.0 / wide).ln().abs();
        all.sort_by(|a, b| off(a).total_cmp(&off(b)));
    }
    let (mut left, mut many) = (s.nth, 0);
    for p in all {
        let Some(p) = hud_sights::trued(l.reads, l.place, p, l.still) else { continue };
        if !p.there {
            continue;
        }
        (left, many) = (left - 1, many + 1);
        if left > 0 {
            continue;
        }
        let wide = (1000.0 * p.size).clamp(200.0, 80_000.0);
        // (What stands up is seen from its side, what lies from higher over it.)
        let stands = matches!(p.kind, Kind::Peak | Kind::Volcano | Kind::Burning);
        let mut p = p;
        hud_sights::tells(&mut p);
        return Ok(Found {
            at: p.way,
            high: p.high,
            size: 0.0,
            stand: None,
            far: if stands { (0.8 * wide).min(25_000.0) } else { 0.8 * wide },
            up: if stands { 0.12 * wide } else { 0.35 * wide }.clamp(60.0, 12_000.0),
            says: format!("{}, {}, {}", p.what, p.fact.as_str(), told(l.place, p.way)),
        });
    }
    Err(none(s, many))
}
/// There is none, or only so many.
pub(super) fn none(s: &Sought, many: usize) -> String {
    match many {
        0 => format!("no \"{}\" on this world", s.name),
        n => format!("only {n} \"{}\" on this world", s.name),
    }
}

/// The map's cells that `may` have it, the best by `how` first (or the nearest): each its middle, and its number.
fn cells(l: &Looks, nearest: bool, may: impl Fn(usize) -> Option<f64>) -> Vec<(V3, usize)> {
    let n = l.place.mapped.map.size;
    let mid = |k: usize| (k as f64 + 0.5) / n as f64;
    // (Of two as good, no two neighbours one after the other.)
    let chance = |c: usize| f64::from((c as u32).wrapping_mul(2_654_435_761) >> 8) / f64::from(1 << 24);
    let mut all: Vec<(f64, V3, usize)> = (0..6 * n * n)
        .filter_map(|c| {
            let how = may(c)?;
            let way = l.place.globe.from_map(face_way(c / n / n, mid(c % n), mid(c / n % n)));
            Some((if nearest { angle(way, l.from) } else { 0.01 * chance(c) - how }, way, c))
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter().map(|a| (a.1, a.2)).collect()
}
/// A cell's four neighbours on its face (at its edge, itself).
fn next_to(c: usize, n: usize) -> [usize; 4] {
    let (i, j) = (c % n, c / n % n);
    [if i > 0 { c - 1 } else { c }, if i + 1 < n { c + 1 } else { c }, if j > 0 { c - n } else { c }, if j + 1 < n { c + n } else { c }]
}
/// How wide a cell is, m.
fn across(l: &Looks) -> f64 {
    l.place.globe.radius * core::f64::consts::FRAC_PI_2 / l.place.mapped.map.size as f64
}
/// So far aside along two ways square to each other, m.
fn aside(l: &Looks, d: V3, [a, b]: [f64; 2]) -> V3 {
    let [x, z] = crate::displays::heights::level(d);
    unit(core::array::from_fn(|k| d[k] + (a * x[k] + b * z[k]) / l.place.globe.radius))
}
/// Places over a cell, its middle first, then farther and farther round it.
fn over(k: usize, of: usize, half: f64) -> [f64; 2] {
    let (r, a) = (half * (k as f64 / of as f64).sqrt(), k as f64 * 2.399_963_229_728_653);
    [r * a.cos(), r * a.sin()]
}

/// How a place is one of those sought: its cover or its ground, how it lies, under so little water, m.
struct Fits<'f> {
    is: &'f dyn Fn(&Here, &Looks) -> bool,
    lies: Option<Lies>,
    wet: f64,
}
impl Fits<'_> {
    fn at(&self, l: &mut Looks, d: V3) -> Option<bool> {
        let h = l.reads.here(l.place, d)?;
        let lies = self.lies.is_none_or(|w| if w == Lies::Steep { h.slope > LIES[0] } else { h.slope < LIES[1] });
        Some(lies && h.water < self.wet && (self.is)(&h, l))
    }
    /// How much of the ground so far round it is the same.
    fn round(&self, l: &mut Looks, d: V3) -> f64 {
        let at: [f64; 3] = [6.0, 18.0, 45.0];
        let all = at.iter().flat_map(|r| (0..8).map(move |k| (k as f64 * core::f64::consts::FRAC_PI_4).sin_cos()).map(move |(s, c)| [r * c, r * s]));
        let same = all.map(|a| aside(l, d, a)).collect::<Vec<_>>().into_iter().filter(|d| self.at(l, *d) == Some(true)).count();
        same as f64 / 24.0
    }
}

/// Those met so far: the best of each place, each `APART` from the others.
struct Met(Vec<(f64, V3)>);
impl Met {
    /// One met: put where more of the ground round it is the same, within some 300 m.
    fn meets(&mut self, l: &mut Looks, fits: &Fits, d: V3) {
        let mut best = (fits.round(l, d), d);
        for step in [120.0, 60.0, 30.0] {
            if best.0 >= SAME {
                break;
            }
            let about = best.1;
            for k in 0..6 {
                let (s, c) = (f64::from(k) * core::f64::consts::FRAC_PI_3).sin_cos();
                let there = aside(l, about, [step * c, step * s]);
                if fits.at(l, there) == Some(true) {
                    let same = fits.round(l, there);
                    if same > best.0 {
                        best = (same, there);
                    }
                }
            }
        }
        let radius = l.place.globe.radius;
        match self.0.iter_mut().find(|m| angle(m.1, d) * radius < APART) {
            Some(was) if best.0 > was.0 => *was = best,
            Some(_) => {}
            None => self.0.push(best),
        }
    }
    /// Whether what is asked is among them, good enough.
    fn has(&self, s: &Sought) -> bool {
        self.0.iter().filter(|m| m.0 >= SAME).count() >= s.nth
    }
    /// It, the good ones first, in the order they were met.
    fn told(mut self, l: &mut Looks, s: &Sought) -> Result<Found, String> {
        self.0.sort_by_key(|m| u8::from(m.0 < SAME));
        let Some((same, d)) = self.0.get(s.nth - 1).copied() else { return Err(none(s, self.0.len())) };
        let h = l.reads.here(l.place, d).ok_or("its ground could not be read")?;
        let round = if same >= SAME { "the same all round".to_string() } else { format!("{:.0} % of it so within 45 m", 100.0 * same) };
        let slope = f64::from(h.slope).atan().to_degrees();
        Ok(Found { at: d, high: h.bed, size: 0.0, stand: Some(d), far: 0.0, up: 0.0, says: format!("{}, {round}, slope {slope:.0}\u{b0}, {}", s.name, told(l.place, d)) })
    }
}

/// A cover.
pub(super) fn cover(l: &mut Looks, c: Cover, s: &Sought) -> Result<Found, String> {
    let tidal = matches!(c, Cover::Mangrove | Cover::SaltMarsh);
    let fits = &Fits { is: &|h, _| h.cover == c, lies: s.lies, wet: if tidal || c == Cover::SwampForest { 0.7 } else { 0.4 } };
    let (map, on) = (&l.place.mapped.map, covers_of(&l.place.mapped.map));
    let n = map.size;
    let mut met = Met(Vec::new());
    let dry = map.kit.no_water > 0.5;
    let at_shore = |k: usize| on[k].is_some() && next_to(k, n).iter().any(|b| on[*b].is_none());
    let warm = |k: usize| f64::from(map.cells[4 * k + 1]);
    match c {
        Cover::Map(Q::Beach) | Cover::Mangrove | Cover::SaltMarsh if !dry => {
            // (A mangrove's shore is a warm one, a salt marsh's a mild one.)
            let how = |k: usize| match c {
                Cover::Mangrove => (0.1 * (warm(k) - 26.0)).min(0.0),
                Cover::SaltMarsh => -0.1 * (warm(k) - 10.0).abs(),
                _ => 0.0,
            };
            for (d, k) in cells(l, s.nearest, |k| at_shore(k).then(|| how(k))) {
                if met.has(s) || !l.goes_on(met.0.len() >= s.nth) {
                    break;
                }
                along_shores(l, (d, k), &on, |l, d| {
                    if fits.at(l, d) == Some(true) {
                        met.meets(l, fits, d);
                    }
                    met.has(s)
                });
            }
        }
        Cover::FreshLava | Cover::OldLava => fires(l, fits, s, &mut met),
        Cover::GreenRibbon => {
            let by = beside(c);
            let flows = |k: usize| f64::from(map.water[4 * k + 2]).max(0.0).ln_1p();
            for (d, _) in cells(l, s.nearest, |k| on[k].filter(|q| by.contains(q)).map(|_| flows(k)).filter(|f| *f > 0.0)) {
                if met.has(s) || !l.goes_on(met.0.len() >= s.nth) {
                    break;
                }
                let Some((mid, bank, _)) = river(l, d, None) else { continue };
                let way = super::to_there(l.place, mid, bank).1;
                for off in INLAND {
                    let there = super::from_there(l.place, bank, off, way);
                    if fits.at(l, there) == Some(true) {
                        met.meets(l, fits, there);
                        break;
                    }
                }
            }
        }
        Cover::SwampForest => {
            // (By still water alone, where trees grow and its year is warm: no small lake lies in a warm land, so the shores of its lakes, those in the most rain first.)
            for (land, lake) in lake_sides(l, |k| on[k].filter(|q| beside(c).contains(q) && warm(k) > 14.0).map(|_| f64::from(map.cells[4 * k + 2]))) {
                if met.has(s) || !l.goes_on(met.0.len() >= s.nth) {
                    break;
                }
                let Some((edge, inland)) = shore(l, land, lake, |h| h.water > 0.0) else { continue };
                for off in INLAND.into_iter().take(9) {
                    let there = super::from_there(l.place, edge, off, inland);
                    if fits.at(l, there) == Some(true) {
                        met.meets(l, fits, there);
                        break;
                    }
                }
            }
        }
        _ => {
            let by = beside(c);
            // (One of the map's own: where its neighbours are the same; a wet one off it: where most rain falls and most water runs.)
            let how = |k: usize| match (c, on[k]) {
                (Cover::Map(q), Some(o)) if o == q => Some(next_to(k, n).iter().filter(|b| on[**b] == Some(q)).count() as f64),
                (Cover::Map(_), _) | (_, None) => None,
                (_, Some(o)) => by.contains(&o).then(|| f64::from(map.cells[4 * k + 2]) - 2.0 * f64::from(map.cells[4 * k + 3])),
            };
            if matches!(c, Cover::Map(_)) {
                scan(l, fits, s, &mut met, how);
            } else {
                lows(l, fits, s, &mut met, how);
            }
            // (Of the map's own, one that has most of no cell: as a rock face does.)
            if met.0.is_empty() && matches!(c, Cover::Map(_)) {
                scan(l, fits, s, &mut met, |k| on[k].map(|_| f64::from(map.cells[4 * k + 3])));
            }
        }
    }
    if met.0.is_empty() {
        let gate = world::tried::gates().find(|(f, _)| *f == world::tried::For::Ground(c));
        let gate = gate.map_or(String::new(), |(f, seed)| format!("; the test gate \"{}\" stands on it: world {seed}", f.name()));
        return Err(format!("no \"{}\" found on this world: its land is {}{gate}", s.name, mostly(&on)));
    }
    met.told(l, s)
}
/// Places over cells looked at in turn: a few in each, more once one fits.
fn scan(l: &mut Looks, fits: &Fits, s: &Sought, met: &mut Met, how: impl Fn(usize) -> Option<f64>) {
    const EACH: usize = 7;
    let half = 0.45 * across(l);
    let all = cells(l, s.nearest, how);
    // (Two rounds: the middles of many cells first, then all over each.)
    for round in [0..1, 1..EACH] {
        for (d, _) in &all {
            for k in round.clone() {
                if met.has(s) || !l.goes_on(met.0.len() >= s.nth) {
                    return;
                }
                let there = aside(l, *d, over(k, EACH, half));
                if fits.at(l, there) == Some(true) {
                    met.meets(l, fits, there);
                }
            }
        }
    }
}
/// The low ground by waters over cells looked at in turn: where the ground knows of water not far under it, many places round.
fn lows(l: &mut Looks, fits: &Fits, s: &Sought, met: &mut Met, how: impl Fn(usize) -> Option<f64>) {
    let (all, half) = (cells(l, s.nearest, how), 0.45 * across(l));
    for (k, d) in (0..6).flat_map(|k| all.iter().map(move |(d, _)| (k, *d))) {
        if met.has(s) || !l.goes_on(met.0.len() >= s.nth) {
            return;
        }
        let there = aside(l, d, over(k, 6, half));
        let Some(h) = l.reads.here(l.place, there) else { continue };
        // (By the river it knows of, its valley's floor.)
        let there = if h.river.is_some() { river(l, there, None).map_or(there, |r| r.1) } else { there };
        for k in 0..CLOSE.0 {
            let near = aside(l, there, over(k, CLOSE.0, CLOSE.1));
            if fits.at(l, near) == Some(true) {
                met.meets(l, fits, near);
                break;
            }
        }
    }
}
/// The sides of its fresh lakes: a cell of land beside one of a lake's, both as they are drawn, the best first by how good the land's cell is (none: not to be).
fn lake_sides(l: &Looks, how: impl Fn(usize) -> Option<f64>) -> Vec<(V3, V3)> {
    let m = &l.place.mapped;
    let n = m.map.size;
    let mut all: Vec<(f64, usize, usize)> = Vec::new();
    for lake in m.plan.water.lakes.iter().filter(|w| !w.flat && !w.closed && !w.frozen && !w.plain) {
        for c in lake.cells.iter().map(|c| *c as usize) {
            all.extend(next_to(c, n).into_iter().filter(|b| !lake.cells.contains(&(*b as u32))).filter_map(|b| Some((how(b)?, b, c))));
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mid = |k: usize| (k as f64 + 0.5) / n as f64;
    let drawn = |c: usize| l.place.globe.from_map(laid(face_way(c / n / n, mid(c % n), mid(c / n % n)), m.map.radius_km));
    all.into_iter().step_by(3).map(|(_, land, lake)| (drawn(land), drawn(lake))).collect()
}
/// The covers it has the most of, by its map.
fn mostly(on: &[Option<Q>]) -> String {
    let mut all: Vec<(usize, Q)> = Vec::new();
    for q in on.iter().flatten() {
        match all.iter_mut().find(|a| a.1 == *q) {
            Some(a) => a.0 += 1,
            None => all.push((1, *q)),
        }
    }
    all.sort_by_key(|a| core::cmp::Reverse(a.0));
    let whole = on.iter().flatten().count().max(1);
    let one = |(n, q): &(usize, Q)| format!("{} ({:.0} %)", world::tried::ground(Cover::Map(*q)), 100.0 * *n as f64 / whole as f64);
    all.iter().take(4).map(one).collect::<Vec<_>>().join(", ")
}

/// Round its volcanoes' fires: from their middles out, all round.
fn fires(l: &mut Looks, fits: &Fits, s: &Sought, met: &mut Met) {
    let radius = l.place.globe.radius;
    let mut all: Vec<(V3, f64)> = l.place.mapped.map.fires.iter().map(|f| (l.place.globe.from_map(f.at), f.wide * radius)).collect();
    if s.nearest {
        all.sort_by(|a, b| angle(a.0, l.from).total_cmp(&angle(b.0, l.from)));
    }
    for (at, wide) in all {
        for k in 1..60 {
            if met.has(s) || !l.goes_on(met.0.len() >= s.nth) {
                return;
            }
            let there = aside(l, at, over(k, 60, wide));
            if fits.at(l, there) == Some(true) {
                met.meets(l, fits, there);
            }
        }
    }
    // (Those no map tells of: any land.)
    let map = &l.place.mapped.map;
    if met.0.is_empty() && !map.fires.is_empty() {
        scan(l, fits, s, met, |k| (map.cells[4 * k] > 0.0).then(|| f64::from(map.cells[4 * k + 3])));
    }
}

/// From a cell of land to each of the sea's beside it: the shore between, then the places inland of it, each shown to `looks` till it has enough.
fn along_shores(l: &mut Looks, (d, k): (V3, usize), on: &[Option<Q>], mut looks: impl FnMut(&mut Looks, V3) -> bool) {
    let n = l.place.mapped.map.size;
    let mid = |k: usize| (k as f64 + 0.5) / n as f64;
    for b in next_to(k, n).into_iter().filter(|b| on[*b].is_none()) {
        let sea = l.place.globe.from_map(face_way(b / n / n, mid(b % n), mid(b / n % n)));
        if let Some((edge, inland)) = shore(l, d, sea, |h| h.sea && h.water > 0.0) {
            for off in INLAND {
                let there = super::from_there(l.place, edge, off, inland);
                if looks(l, there) {
                    return;
                }
            }
        }
    }
}
/// The shore between a dry place and one in the water, and which way inland is by the compass: by the map's heights first, then by the ground itself on both sides of
/// that, farther and farther out, then between them.
fn shore(l: &mut Looks, land: V3, sea: V3, wet: impl Fn(&Here) -> bool) -> Option<(V3, f64)> {
    let (radius, place) = (l.place.globe.radius, l.place);
    let between = |a: V3, b: V3, k: f64| unit(core::array::from_fn(|i| a[i] + (b[i] - a[i]) * k));
    let (mut a, mut b) = (0.0, 1.0);
    if place.high(land) > 0.0 && place.high(sea) <= 0.0 {
        for _ in 0..12 {
            let m = 0.5 * (a + b);
            *(if place.high(between(land, sea, m)) > 0.0 { &mut a } else { &mut b }) = m;
        }
    }
    let mut is = |k: f64| l.reads.here(place, between(land, sea, k)).map(|h| wet(&h));
    // (The two sides of it: a kilometre off, then two, four...)
    let (mid, step) = (0.5 * (a + b), 1_000.0 / (angle(land, sea) * radius).max(1.0));
    let first = is(mid)?;
    // (...then the end itself.)
    let (way, end) = if first { (-1.0, 0.0) } else { (1.0, 1.0) };
    let outs = (0..6).map(|k| mid + way * step * f64::from(1 << k)).take_while(|k| (0.0..=1.0).contains(k)).chain([end]);
    let other = outs.into_iter().find(|k| is(*k) == Some(!first))?;
    let (mut dry, mut under) = if first { (other, mid) } else { (mid, other) };
    while (under - dry).abs() * angle(land, sea) * radius > EDGE {
        let m = 0.5 * (dry + under);
        *(if is(m)? { &mut under } else { &mut dry }) = m;
    }
    let (edge, water) = (between(land, sea, dry), between(land, sea, under));
    Some((edge, super::to_there(l.place, water, edge).1))
}

/// A river near a place, if its ground knows of one: the middle of its water, a dry place on its bank, how wide it runs there, m. Of several the widest, or the nearest
/// to as wide as asked.
fn river(l: &mut Looks, d: V3, wide: Option<f64>) -> Option<(V3, V3, f64)> {
    // (Its ground tells how far off it is, some 2 km at the most: from the place that knows the best, down to it by smaller and smaller steps.)
    let half = 0.45 * across(l);
    let knows = |l: &mut Looks, there: V3| l.reads.here(l.place, there)?.river.map(|r| (there, r));
    let suits = |r: &River| wide.map_or(-f64::from(r.half), |w| (2.0 * f64::from(r.half) / w).ln().abs());
    let all: Vec<(V3, River)> = match knows(l, d) {
        Some(at) if at.1.off < 3.0 * at.1.half => vec![at],
        at => at.into_iter().chain((1..9).filter_map(|k| knows(l, aside(l, d, over(k, 9, half))))).collect(),
    };
    let (mut at, mut off) = all.into_iter().min_by(|a, b| suits(&a.1).total_cmp(&suits(&b.1))).map(|(at, r)| (at, f64::from(r.off)))?;
    let mut step = off.max(20.0);
    while step > 0.5 && off > 0.3 {
        let next = (0..8).filter_map(|k| {
            let (s, c) = (f64::from(k) * core::f64::consts::FRAC_PI_4).sin_cos();
            let there = aside(l, at, [step * c, step * s]);
            Some((there, f64::from(l.reads.here(l.place, there)?.river?.off)))
        });
        match next.min_by(|a, b| a.1.total_cmp(&b.1)).filter(|b| b.1 < off) {
            Some(better) => {
                (at, off) = better;
                step = step.min(off.max(1.0));
            }
            None => step *= 0.5,
        }
    }
    let h = l.reads.here(l.place, at)?;
    let wide = 2.0 * f64::from(h.river?.half);
    if h.water <= 0.0 || h.sea || off > 0.5 * wide {
        return None;
    }
    // (Its banks: the first dry place, all round.)
    let mut bank = None;
    'far: for r in 1..=40 {
        for k in 0..8 {
            let (s, c) = (f64::from(k) * core::f64::consts::FRAC_PI_4).sin_cos();
            let r = f64::from(r) * (0.1 * wide).max(0.5);
            let there = aside(l, at, [r * c, r * s]);
            if l.reads.here(l.place, there).is_some_and(|h| h.water < -0.05) {
                bank = Some(there);
                break 'far;
            }
        }
    }
    Some((at, bank?, wide))
}

/// A water: its shore, its bank, or far out over it.
pub(super) fn water(l: &mut Looks, w: Water, s: &Sought) -> Result<Found, String> {
    let (map, on) = (&l.place.mapped.map, covers_of(&l.place.mapped.map));
    if map.kit.no_water > 0.5 {
        return Err(format!("no \"{}\": this world has no water", s.name));
    }
    let n = map.size;
    let mut left = s.nth;
    let mut takes = || {
        left -= 1;
        left == 0
    };
    match w {
        Water::Sea => {
            for (d, _) in cells(l, s.nearest, |k| on[k].is_none().then(|| -f64::from(map.cells[4 * k]))) {
                if let Some(h) = l.reads.here(l.place, d).filter(|h| h.sea && h.water > 0.0)
                    && takes()
                {
                    let says = format!("the sea, {} deep, {}", size(h.water), told(l.place, d));
                    return Ok(Found { at: d, high: h.bed + h.water, size: 0.0, stand: Some(d), far: 0.0, up: 12.0, says });
                }
            }
        }
        Water::Shore => {
            for (d, k) in cells(l, s.nearest, |k| (on[k].is_some() && next_to(k, n).iter().any(|b| on[*b].is_none())).then_some(0.0)) {
                for b in next_to(k, n).into_iter().filter(|b| on[*b].is_none()) {
                    if !l.goes_on(false) {
                        return Err(none(s, s.nth - left.max(1)));
                    }
                    let mid = |k: usize| (k as f64 + 0.5) / n as f64;
                    let sea = l.place.globe.from_map(face_way(b / n / n, mid(b % n), mid(b / n % n)));
                    if let Some(f) = shore(l, d, sea, |h| h.sea && h.water > 0.0).map(|e| by_water(l, e, "the sea's shore"))
                        && takes()
                    {
                        return Ok(f);
                    }
                }
            }
        }
        Water::LakeShore => {
            let kinds = [Kind::Lake, Kind::SaltLake, Kind::FrozenLake];
            for p in hud_sights::found(l.place).into_iter().filter(|p| kinds.contains(&p.kind)) {
                // (Out from its middle by the way that leaves its water first.)
                let wide = 1000.0 * p.size;
                let out = (1..=30).flat_map(|r| (0..8).map(move |k| (0.05 * f64::from(r) * wide, 45.0 * f64::from(k))));
                let dry = out.map(|(far, way)| super::from_there(l.place, p.way, far, way)).collect::<Vec<_>>();
                let dry = dry.into_iter().find(|d| l.goes_on(false) && l.reads.here(l.place, *d).is_some_and(|h| h.water < 0.0));
                if let Some(f) = dry.and_then(|d| shore(l, d, p.way, |h| h.water > 0.0)).map(|e| by_water(l, e, "a lake's shore"))
                    && takes()
                {
                    return Ok(f);
                }
            }
        }
        Water::River => {
            // (The widest first, or those as wide as asked: by what flows through the map's cells.)
            let how = |k: usize| {
                let flow = f64::from(map.water[4 * k + 2]);
                let runs = (on[k].is_some() && flow > 0.0).then(|| world::map::valleys::width_of(flow))?;
                Some(s.wide.map_or(runs.min(400.0), |w| -10.0 * (runs / w).ln().abs()))
            };
            let mut best: Option<(f64, Found)> = None;
            // (The greatest as they are drawn, half their way up; then any.)
            let m = &l.place.mapped;
            let great = if s.wide.is_none() && !s.nearest { courses(&m.plan, &m.map, &m.planes) } else { Vec::new() };
            let great = great.into_iter().filter(|c| c.of == Of::River).map(|c| l.place.globe.from_map(c.along[c.along.len() / 2]));
            for d in great.collect::<Vec<_>>().into_iter().chain(cells(l, s.nearest, how).into_iter().map(|c| c.0)) {
                if !l.goes_on(best.is_some()) {
                    break;
                }
                let Some((mid, bank, wide)) = river(l, d, s.wide) else { continue };
                let Some(h) = l.reads.here(l.place, mid) else { continue };
                let off = s.wide.map_or(0.0, |w| (wide / w).ln().abs());
                let far = angle(mid, bank) * l.place.globe.radius + DRY;
                let way = super::to_there(l.place, mid, bank).1;
                let stand = super::from_there(l.place, mid, far, way);
                let says = format!("a river {wide:.0} m wide, {:.1} m deep, {}", h.water, told(l.place, stand));
                let f = Found { at: mid, high: h.bed + h.water, size: wide, stand: Some(stand), far, up: 0.0, says };
                // (Within a fifth of the width asked.)
                if off < 0.2 && takes() {
                    return Ok(f);
                }
                if off >= 0.2 && best.as_ref().is_none_or(|b| off < b.0) {
                    best = Some((off, f));
                }
            }
            if let Some((_, mut f)) = best {
                f.says = format!("none so wide found, the nearest to it: {}", f.says);
                return Ok(f);
            }
        }
    }
    Err(none(s, s.nth - left))
}
/// By a water's edge, a few steps from it, looking over it.
fn by_water(l: &mut Looks, (edge, inland): (V3, f64), what: &str) -> Found {
    let (at, stand) = (super::from_there(l.place, edge, 40.0, inland + 180.0), super::from_there(l.place, edge, DRY, inland));
    let h = l.reads.here(l.place, at);
    let cover = l.reads.here(l.place, stand).map_or(String::new(), |h| format!(", {}", world::tried::ground(h.cover)));
    Found { at, high: h.map_or(0.0, |h| h.bed + h.water.max(0.0)), size: 0.0, stand: Some(stand), far: 46.0, up: 0.0, says: format!("{what}{cover}, {}", told(l.place, stand)) }
}

/// A ground as boots meet it, now: snow, sand, mud.
pub(super) fn foot(l: &mut Looks, on: &[Foot], s: &Sought) -> Result<Found, String> {
    let map = &l.place.mapped.map;
    let fits = &Fits { is: &|h, l| on.contains(&crate::lay::underfoot(h, l.year, false)), lies: s.lies, wet: 0.4 };
    let mut met = Met(Vec::new());
    let (dry, mountains) = (map.kit.no_water > 0.5, s.lies == Some(Lies::Steep));
    scan(l, fits, s, &mut met, |k| {
        // (Snow where it is cold, by its year's warmth; what is steep in the mountains.)
        let cold = if on.contains(&Foot::Snow) { -0.1 * f64::from(map.cells[4 * k + 1]) } else { 0.0 };
        (dry || map.cells[4 * k] > 0.0).then(|| cold + if mountains { f64::from(map.cells[4 * k + 3]) } else { 0.0 })
    });
    met.told(l, s)
}
/// Places of the land to look at one after another, a few over each cell `may` has it in: the middles of all first.
pub(super) fn places(l: &Looks, nearest: bool, may: impl Fn(usize) -> Option<f64>) -> Vec<V3> {
    const EACH: usize = 4;
    let (all, half) = (cells(l, nearest, may), 0.45 * across(l));
    (0..EACH).flat_map(|k| all.iter().map(move |(d, _)| (*d, k))).map(|(d, k)| aside(l, d, over(k, EACH, half))).collect()
}
