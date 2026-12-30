use core::f64::consts::PI;

use base::sums::{self, smooth};

use super::climate::{bell, side};
use super::crew::Crew;
use super::ways::{RAD, beside, cell_of};
use super::year::Skies;

/// The wind's sweep: its steps, how far it looks, km.
pub const SWEEP_STEP: f64 = 150.0;
pub const SWEEP_FAR: f64 = 2400.0;
/// The subtropical highs, one over each ocean: how much they change its rain, so many degrees under its tropics' edge, as wide, nearer its pole in its summer;
/// an ocean's sides found within `ocean` km in steps of so many, a coast's sea within `coast`.
struct Highs {
    by: f64,
    /// On its west, the sea's air it brings onto a continent's east coast: so many times more.
    wet: f64,
    /// A land's flank under it beyond its coasts' reach, the dry side's -1.
    inland: f64,
    under: f64,
    wide: f64,
    follows: f64,
    ocean: f64,
    step: f64,
    coast: f64,
}
/// Its ocean's sides are read along so many latitudes round a place, so many quarters of a degree apart: along its own alone, a land's last cape or an island ended its rain
/// in a line along that latitude (the owner, 2026-12-29).
const ALONG: [i32; 9] = [-32, -24, -16, -8, 0, 8, 16, 24, 32];
const ALONG_WIDE: f64 = 16.0;
/// Its highs reach no nearer its equator than this, degrees: each half's leans its own way, and they met there in a line.
const HIGHS_FROM: f64 = 15.0;
const HIGHS: Highs = Highs { by: 0.85, wet: 2.5, inland: 0.9, under: 4.0, wide: 11.0, follows: 8.0, ocean: 6000.0, step: 300.0, coast: 1200.0 };
/// The storms that pass draw water from any sea near: so much of its rain on its coast, half of it lost in so many km.
const STORMS_SHARE: f64 = 0.7;
const STORMS_HALF: f64 = 500.0;
/// A cold current's coast lies within so far of its sea, km.
const UPWELLING_NEAR: f64 = 600.0;
/// A continent's west coast under its storm belts milder by so much, °C, within so many degrees of its jets.
const MILD_BY: f64 = 4.0;
const MILD_WIDE: f64 = 15.0;
/// The oceans' gyres, °C over their latitude's warmth: the subtropical's warm and cold sides, the subpolar's drift, where they lie (degrees past the tropics'
/// edge, past the last jet), how wide; how much of it the coasts take; an ocean's sides within so many km; its meanders.
struct Gyres {
    warm: f64,
    drift: f64,
    subtropics: f64,
    subpolar: f64,
    wide: f64,
    on: f64,
    coasts: f64,
    ocean: f64,
    meander: f64,
    meanders: f64,
    smooth: usize,
}
const GYRES: Gyres = Gyres { warm: 3.0, drift: 7.0, subtropics: 8.0, subpolar: 8.0, wide: 8.0, on: 14.0, coasts: 0.5, ocean: 10_000.0, meander: 8.0, meanders: 1500.0, smooth: 6 };

/// What a sweep of the wind found, back the way it comes from: how far its sea is (km; past its reach if none), how much what it crosses rises over the cell's
/// ground (m), how much its first step climbs (m), the sea's cell it met.
#[derive(Clone, Copy, Debug, Default)]
pub struct Swept {
    pub far: f64,
    pub rise: f64,
    pub climb: f64,
    pub hit: Option<u32>,
}
impl Skies<'_> {
    pub fn sweep(&self, c: usize, de: f64, dn: f64, reach: f64) -> Swept {
        let (f, d, e, n) = (self.f, self.f.grid.ways[c], self.east[c], self.north[c]);
        let l = super::ways::long([de, dn]);
        let h = f.high(c);
        let way: [f64; 3] = core::array::from_fn(|i| e[i] * de + n[i] * dn);
        let mut s = Swept { far: reach + SWEEP_STEP, ..Swept::default() };
        let mut km = SWEEP_STEP;
        while km <= reach {
            let r = km / f.radius_km / l;
            let there = cell_of([d[0] + way[0] * r, d[1] + way[1] * r, d[2] + way[2] * r], f.grid.size);
            let g = f.high(there);
            if km == SWEEP_STEP {
                s.climb = h - g;
            }
            if !f.land(there) {
                (s.far, s.hit) = (km, Some(there as u32));
                break;
            }
            s.rise = s.rise.max(g - h);
            km += SWEEP_STEP;
        }
        s
    }
    fn turns(&self) -> f64 {
        if self.f.retrograde { -1.0 } else { 1.0 }
    }
    fn in_band(&self, c: usize) -> bool {
        self.f.liquid && self.turning > 0.0 && self.lat(c).abs() <= self.f.tropics + 3.0 * HIGHS.wide
    }
}

/// A cell of land by its seas: how much the storms that pass draw from them, how mild its west coast is under its storm belts, how much of its rain is those
/// storms'; its sea to its west and to its east (the ocean's, so its east's and its west's on a backwards spinner).
#[derive(Clone, Copy, Debug, Default)]
pub struct Coast {
    pub storms: f32,
    pub mild: f32,
    pub stormy: f32,
    west: Swept,
    east: Swept,
}
pub struct Coasts {
    pub of: Vec<Coast>,
}
fn near(km: f64) -> f64 {
    1.0 - smooth(SWEEP_STEP, HIGHS.coast, km)
}
impl Coasts {
    pub fn new(s: &Skies<'_>, crew: Crew<'_>) -> Coasts {
        Coasts { of: crew.fill(s.f.grid.len(), |c| if s.f.land(c) { Coast::of(s, c) } else { Coast::default() }) }
    }
}
impl Coast {
    fn of(s: &Skies<'_>, c: usize) -> Coast {
        let four = [(-1.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].map(|(de, dn)| s.sweep(c, de, dn, HIGHS.coast));
        let drawn = |w: &Swept| {
            let there = STORMS_SHARE * sums::pow(0.5, w.far / STORMS_HALF) * (1.0 - smooth(0.75 * HIGHS.coast, HIGHS.coast, w.far));
            (there / (1.0 + w.rise.max(0.0) / 1200.0)) as f32
        };
        let (west, east) = if s.f.retrograde { (four[1], four[0]) } else { (four[0], four[1]) };
        let a = s.lat(c).abs();
        let by = near(west.far);
        let jets = s.bands.peaks.iter().fold(0.0f64, |m, j| m.max(bell(a - j, MILD_WIDE)));
        Coast {
            storms: four.iter().map(drawn).fold(0.0, f32::max),
            mild: (MILD_BY * by * jets) as f32,
            stormy: if s.winds.jets > 0 { (by * smooth(s.f.tropics - 8.0, s.f.tropics + 2.0, a)) as f32 } else { 0.0 },
            west,
            east,
        }
    }
}

/// How far land lies, east and west, from each place every some `HIGHS.step` km round a latitude, along it: not a great circle, which would drift towards the
/// equator. km, infinite if none.
#[derive(Clone)]
struct Ring {
    east: Vec<f32>,
    west: Vec<f32>,
}
impl Ring {
    /// By its row, a quarter of a degree each from the south pole.
    fn new(s: &Skies<'_>, row: usize) -> Ring {
        let lat = (row as f64 / 4.0 - 90.0) * RAD;
        let (y, cos) = (sums::sin(lat), sums::cos(lat).max(0.05));
        let round = 2.0 * PI * s.f.radius_km * cos;
        let n = ((round / HIGHS.step) as usize).max(8);
        let step = round / n as f64;
        let land: Vec<bool> = (0..n)
            .map(|i| {
                let a = (i as f64 * 2.0 * PI) / n as f64;
                s.f.land(cell_of([cos * sums::sin(a), y, cos * sums::cos(a)], s.f.grid.size))
            })
            .collect();
        // (Round it twice, so that what is past its seam counts.)
        let far = |from: &mut dyn Iterator<Item = usize>, take: &dyn Fn(usize) -> bool| {
            let (mut out, mut last) = (vec![f32::INFINITY; n], None);
            for k in from {
                if take(k) {
                    out[k % n] = last.map_or(f32::INFINITY, |l: usize| (l.abs_diff(k) as f64 * step) as f32);
                }
                if land[k % n] {
                    last = Some(k);
                }
            }
            out
        };
        Ring { east: far(&mut (0..2 * n).rev(), &|k| k < n), west: far(&mut (0..2 * n), &|k| k >= n) }
    }
}

/// How much a cold current's fog lies on a coast, how much a warm one's warmth.
#[derive(Clone, Copy, Debug, Default)]
pub struct Beside {
    pub fog: f32,
    pub warm: f32,
}
/// Each cell's currents: how much warmer or colder its sea is than its latitude, °C, and the coasts beside a share; how far across its ocean it lies, -1 its
/// high's dry east, 1 its wet west; what a coast takes of them.
pub struct Seas {
    pub gyres: Vec<f32>,
    flank: Vec<f32>,
    pub beside: Vec<Beside>,
}
impl Seas {
    pub fn new(s: &Skies<'_>, coasts: &Coasts, crew: Crew<'_>) -> Seas {
        let f = s.f;
        let n = f.grid.len();
        let rings: Vec<Option<Ring>> = crew.fill(721, |row| Some(Ring::new(s, row)));
        let sides = crew.fill(n, |c| across(s, &rings, c));
        let across = smoothed(s, sides.iter().map(|v| v[0]).collect(), crew);
        let mut gyres = crew.fill(n, |c| gyre(s, c, f64::from(across[c])));
        let flank = smoothed(s, sides.iter().map(|v| v[1]).collect(), crew);
        // (A continent's east coast takes a share of its ocean's west beside it. Its west coasts have the westerlies' mildness already.)
        if f.liquid && s.turning > 0.0 {
            let of = |c: usize| {
                let east = &coasts.of[c].east;
                let met = east.hit.map(|h| h as usize).filter(|h| f.land(c) && across[*h] != 0.0);
                met.map(|h| (GYRES.coasts * near(east.far) * f64::from(gyres[h])) as f32)
            };
            let shares = crew.fill(n, of);
            gyres.iter_mut().zip(shares).for_each(|(g, share)| *g = share.unwrap_or(*g));
        }
        let on_coasts = crew.fill(n, |c| if f.land(c) && s.in_band(c) { Some(coast(s, &coasts.of[c], &flank, s.lat(c).abs())) } else { None });
        let beside = on_coasts.iter().map(|v| v.map_or(Beside::default(), |v| v.2)).collect();
        // (Inland beyond its coasts' reach, the high's air comes down on it dry: docs/terrain/4.10, fix 3.)
        let inland = -HIGHS.inland as f32;
        let flank = on_coasts.iter().zip(&flank).map(|(v, sea)| match v { Some((side, near, _)) => side + inland * (1.0 - near), None => *sea }).collect();
        Seas { gyres, flank, beside }
    }
    /// How much its ocean's high makes a place's rain at a moment more or less, the high nearer its pole in its summer.
    pub fn highs(&self, s: &Skies<'_>, c: usize, lean: f64) -> f64 {
        let lat = f64::from(s.bent[c]);
        let centre = s.f.tropics - HIGHS.under + HIGHS.follows * (s.f.tilt / 23.44).min(1.0) * lean * side(lat);
        let flank = f64::from(self.flank[c]);
        let by = if flank > 0.0 { HIGHS.wet } else { HIGHS.by };
        (1.0 + by * s.turning * flank * bell(lat.abs() - centre, HIGHS.wide) * smooth(0.0, HIGHS_FROM, lat.abs())).max(0.02)
    }
}
/// Where a sea's cell lies across its ocean, 1 its west, -1 its east, 0 with no land round it along its latitude: for its gyres, for its high.
fn across(s: &Skies<'_>, rings: &[Option<Ring>], c: usize) -> [f32; 2] {
    let f = s.f;
    // (Near a pole its way round is too short to tell one side from the other: less and less of it.)
    let told = 1.0 - smooth(70.0, 82.0, s.lat(c).abs());
    if f.land(c) || !f.liquid || s.turning <= 0.0 || told <= 0.0 {
        return [0.0; 2];
    }
    let d = f.grid.ways[c];
    let row = sums::round((sums::asin(d[1].min(1.0).max(-1.0)) / RAD + 90.0) * 4.0) as i32;
    let way = sums::atan2(d[0], d[2]);
    let (mut sum, mut all) = ([0.0; 2], 0.0);
    for off in ALONG {
        let Some(Some(ring)) = usize::try_from(row + off).ok().and_then(|r| rings.get(r)) else { continue };
        let n = ring.east.len() as i64;
        let i = (sums::round(way / ((2.0 * PI) / n as f64)) as i64).rem_euclid(n) as usize;
        let (ahead, back) = if s.turns() > 0.0 { (ring.east[i], ring.west[i]) } else { (ring.west[i], ring.east[i]) };
        let within = |reach: f64| {
            let to = |km: f32| if f64::from(km) <= reach { f64::from(km) } else { reach + HIGHS.step };
            let (west, east) = (to(back), to(ahead));
            if west <= reach || east <= reach { 1.0 - 2.0 * smooth(0.2, 0.8, west / (west + east)) } else { 0.0 }
        };
        let w = bell(f64::from(off), ALONG_WIDE);
        sum = [sum[0] + w * within(GYRES.ocean), sum[1] + w * within(HIGHS.ocean)];
        all += w;
    }
    [(told * sum[0] / all) as f32, if s.in_band(c) { (told * sum[1] / all) as f32 } else { 0.0 }]
}
/// Its sides found in steps left stripes, and a thin chain of islands is no shore to its currents.
fn smoothed(s: &Skies<'_>, mut across: Vec<f32>, crew: Crew<'_>) -> Vec<f32> {
    for _ in 0..GYRES.smooth {
        across = crew.fill(across.len(), |c| {
            if s.f.land(c) {
                return across[c];
            }
            let (mut sum, mut count) = (f64::from(across[c]), 1.0);
            for o in beside(&s.f.grid.neighbours, c).filter(|o| !s.f.land(*o)) {
                sum += f64::from(across[o]);
                count += 1.0;
            }
            (sum / count) as f32
        });
    }
    across
}
fn gyre(s: &Skies<'_>, c: usize, across: f64) -> f32 {
    let f = s.f;
    if f.land(c) || !f.liquid {
        return 0.0;
    }
    let a = s.lat(c).abs();
    let subpolar = s.bands.peaks.last().copied().unwrap_or(f.tropics) + GYRES.subpolar;
    let drift = GYRES.drift * bell(a - subpolar, if a > subpolar { GYRES.on } else { GYRES.wide });
    let g = (s.turning * across * (GYRES.warm * bell(a - (f.tropics + GYRES.subtropics), GYRES.wide) - drift)) as f32;
    // (Its meanders: away from the equator, where its currents and fronts swirl.)
    let swirls = if f.sunward.is_some() { 1.0 } else { smooth(15.0, 35.0, a) };
    (f64::from(g) + 2.0 * GYRES.meander * f.wander(f.grid.ways[c], GYRES.meanders, 0.0) * swirls) as f32
}
/// A coast, the side of the ocean its sea is, and how near that is, 0 to 1 (its side by as much); its cold current's fog, its warm one's warmth.
fn coast(s: &Skies<'_>, c: &Coast, flank: &[f32], a: f64) -> (f32, f32, Beside) {
    let t = s.f.tropics;
    let (w, e) = (near(c.west.far), near(c.east.far));
    let at = |hit: Option<u32>| hit.map_or(0.0, |h| f64::from(flank[h as usize]));
    let side = ((w * at(c.west.hit) + e * at(c.east.hit)) / (w + e).max(1.0)) as f32;
    let cold = smooth(t - 15.0, t - 8.0, a) * (1.0 - smooth(t, t + 6.0, a));
    let by = |far: f64| s.turning * (1.0 - far / UPWELLING_NEAR).max(0.0);
    (side, (w + e).min(1.0) as f32, Beside { fog: (by(c.west.far) * cold) as f32, warm: (by(c.east.far) * (1.0 - smooth(t, t + 8.0, a))) as f32 })
}
