//! A cover of the land sought (`finds`), or a ground as boots meet it: by the map's cells that may have it, then by the ground itself, read as it is drawn by.
use sound::foley::Ground as Foot;
use world::map::covers::QuickBiome as Q;
use world::map::ways::{angle, face_way, laid};
use world::numbers::covers::{Cover, beside, covers_of};
use world::worlds::Here;

use super::cells::{across, aside, cells, next_to, none, over, told};
use super::said::{LIES, Lies};
use super::waters::{river, shore};
use super::{Found, Looks, Sought, V3};

/// So few of the ground round a place the same, and a better one is looked for.
const SAME: f64 = 0.85;
/// Stood under no more water than this, m.
const STOOD: f64 = 0.02;
/// Two of a kind stand so far from one another at the least, m.
const APART: f64 = 3_000.0;
/// How far inland of a shore, or off a river's edge, what grows only there is looked for, m.
const INLAND: [f64; 16] = [0.0, 1.0, 2.0, 4.0, 7.0, 11.0, 17.0, 25.0, 40.0, 60.0, 90.0, 140.0, 220.0, 350.0, 600.0, 1000.0];
/// Of a ground that lies by water, so many places round one are read, so far at the most, m: its squares are in hand by then.
const CLOSE: (usize, f64) = (48, 900.0);

/// How a place is one of those sought: its cover or its ground, how it lies, under so little water, m; and the place itself, where one stands, under less.
struct Fits<'f> {
    is: &'f dyn Fn(&Here, &Looks) -> bool,
    lies: Option<Lies>,
    wet: f64,
    stood: f64,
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
        // (Under water itself: a dry one near it is better.)
        let dry = l.reads.here(l.place, d).is_some_and(|h| h.water < self.stood);
        same as f64 / if dry { 24.0 } else { 48.0 }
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
    /// It, the good ones first, in the order they were met, then the others from the best.
    fn told(mut self, l: &mut Looks, s: &Sought) -> Result<Found, String> {
        self.0.sort_by_key(|m| if m.0 < SAME { ((2.0 - m.0) * 100.0) as u32 } else { 0 });
        let Some((same, d)) = self.0.get(s.nth - 1).copied() else { return Err(none(s, self.0.len())) };
        let h = l.reads.here(l.place, d).ok_or("its ground could not be read")?;
        let round = if same >= SAME { "the same all round".to_string() } else { format!("{:.0} % of it so within 45 m", 100.0 * same) };
        let slope = f64::from(h.slope).atan().to_degrees();
        Ok(Found {
            at: d,
            high: h.bed,
            size: 0.0,
            stand: Some(d),
            far: 0.0,
            up: 0.0,
            back: (180.0, 0.0),
            says: format!("{}, {round}, slope {slope:.0}\u{b0}, {}", s.name, told(l.place, d)),
        })
    }
}

/// A cover.
pub(super) fn cover(l: &mut Looks, c: Cover, s: &Sought) -> Result<Found, String> {
    let tidal = matches!(c, Cover::Mangrove | Cover::SaltMarsh);
    let wet = if tidal || c == Cover::SwampForest {
        0.7
    } else if matches!(c, Cover::Marsh | Cover::Bog) {
        0.4
    } else {
        STOOD
    };
    let fits = &Fits { is: &|h, _| h.cover == c, lies: s.lies, wet: wet.max(0.4), stood: wet };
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

/// A ground as boots meet it, now: snow, sand, mud.
pub(super) fn foot(l: &mut Looks, on: &[Foot], s: &Sought) -> Result<Found, String> {
    let map = &l.place.mapped.map;
    let fits = &Fits { is: &|h, l| on.contains(&crate::lay::underfoot(h, l.year, false)), lies: s.lies, wet: 0.4, stood: STOOD };
    let mut met = Met(Vec::new());
    let (dry, mountains) = (map.kit.no_water > 0.5, s.lies == Some(Lies::Steep));
    scan(l, fits, s, &mut met, |k| {
        // (Snow where it is cold, by its year's warmth; what is steep in the mountains.)
        let cold = if on.contains(&Foot::Snow) { -0.1 * f64::from(map.cells[4 * k + 1]) } else { 0.0 };
        (dry || map.cells[4 * k] > 0.0).then(|| cold + if mountains { f64::from(map.cells[4 * k + 3]) } else { 0.0 })
    });
    met.told(l, s)
}
